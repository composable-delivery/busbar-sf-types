//! The 8 listed objects from real describe files, read at run time from the uncommitted
//! `investigation-2026-11-16/describe-dump`, and skipped visibly when it is absent.
//!
//! No value of these files is copied into a test: the tests assert only properties.

use super::describes::{org_data_in, real_inputs, strings};
use super::record_crate::{files_under, secret_rule_module, struct_module, RecordCrate};
use crate::generated::parse_modules;
use convert_case::{Case, Casing};
use sf_typegen::sobjects::{
    filter, ConflictKind, DescribeFieldType, DescribeSObject, SObjectApi, SObjectGeneration,
    SObjectTarget, ORG_VALUED_PICKLISTS, SECRET_FIELDS,
};
use std::collections::BTreeMap;

/// The filtered describe of each real input, or `None` when the dump is absent.
fn filtered_inputs(test: &str) -> Option<Vec<(SObjectApi, DescribeSObject)>> {
    Some(
        real_inputs(test)?
            .into_iter()
            .map(|(api, name, raw)| {
                let kept = filter(&raw, api, SObjectTarget::BusbarSfTypes)
                    .unwrap_or_else(|e| panic!("the filter refused {name}: {e}"));
                assert_eq!(kept.describe.name, name);
                (api, kept.describe)
            })
            .collect(),
    )
}

fn generate(test: &str) -> Option<(Vec<(SObjectApi, DescribeSObject)>, RecordCrate)> {
    let inputs = filtered_inputs(test)?;
    let refs: Vec<(SObjectApi, &DescribeSObject)> = inputs.iter().map(|(a, d)| (*a, d)).collect();
    let krate = RecordCrate::generate(&refs);
    Some((inputs, krate))
}

/// The shape of a type with paths shortened to their last segment, as `Option<RecordId>`.
pub(crate) fn shape(ty: &syn::Type) -> String {
    use quote::ToTokens;
    let text = ty.to_token_stream().to_string().replace(' ', "");
    // `Option<crate::record_id::RecordId>` -> `Option<RecordId>`.
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' || c == ':' {
            word.push(c);
        } else {
            out.push_str(word.rsplit("::").next().unwrap_or_default());
            word.clear();
            out.push(c);
        }
    }
    out.push_str(word.rsplit("::").next().unwrap_or_default());
    out
}

/// The serde name of each field of `object`'s struct, with its shape, read from the module
/// that declares it ([`struct_module`]); a metadata type that only shares the name, such as
/// `PermissionSet`, lives elsewhere and is not read.
pub(crate) fn record_fields(
    modules: &BTreeMap<String, syn::File>,
    object: &sf_typegen::sobjects::GeneratedObject,
) -> BTreeMap<String, String> {
    struct_fields(
        modules,
        &format!("crate::{}", struct_module(object)),
        &object.api_name,
    )
    .unwrap_or_else(|| panic!("{}: no struct", object.api_name))
}

/// The serde name and shape of each field of the struct `name` in `module`, or `None` when
/// the module declares no such struct.
pub(crate) fn struct_fields(
    modules: &BTreeMap<String, syn::File>,
    module: &str,
    name: &str,
) -> Option<BTreeMap<String, String>> {
    let file = modules
        .get(module)
        .unwrap_or_else(|| panic!("{name}: no module {module}"));
    let found: Vec<&syn::ItemStruct> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(s) if s.ident == name => Some(s),
            _ => None,
        })
        .collect();
    assert!(
        found.len() <= 1,
        "{} structs named {name} in {module}",
        found.len()
    );
    let found = found.first()?;
    found
        .fields
        .iter()
        .filter_map(|f| {
            let mut api = None;
            for attr in f.attrs.iter().filter(|a| a.path().is_ident("serde")) {
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        let value: syn::LitStr = meta.value()?.parse()?;
                        api = Some(value.value());
                    } else if meta.input.peek(syn::Token![=]) {
                        let _: syn::Expr = meta.value()?.parse()?;
                    }
                    Ok(())
                });
            }
            api.map(|api| (api, shape(&f.ty)))
        })
        .collect::<BTreeMap<String, String>>()
        .into()
}

pub(crate) fn count_items(
    modules: &BTreeMap<String, syn::File>,
    matches: impl Fn(&syn::Item) -> bool,
) -> usize {
    modules
        .values()
        .flat_map(|file| &file.items)
        .filter(|item| matches(item))
        .count()
}

fn implements_record(item: &syn::Item, name: &str) -> bool {
    matches!(item, syn::Item::Impl(i)
        if i.trait_.as_ref().is_some_and(|(path, _)| path.segments.last().is_some_and(|s| s.ident == "Record"))
        && matches!(&*i.self_ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == name)))
}

#[test]
fn every_real_describe_filters_to_standard_schema_with_no_org_data_and_idempotently() {
    let Some(inputs) = filtered_inputs("every_real_describe_filters") else {
        return;
    };
    for (api, describe) in &inputs {
        let value = serde_json::to_value(describe).expect("serializes");
        let mut found = Vec::new();
        strings(&value, "$", &mut found);
        let org_data: Vec<(String, Vec<String>)> = found
            .into_iter()
            .map(|(path, text)| (path, org_data_in(&text)))
            .filter(|(_, words)| !words.is_empty())
            .collect();
        assert!(org_data.is_empty(), "{}: {org_data:?}", describe.name);
        let again = filter(&value.to_string(), *api, SObjectTarget::BusbarSfTypes)
            .unwrap_or_else(|e| panic!("{}: {e}", describe.name));
        assert_eq!(&again.describe, describe, "{}", describe.name);
        for field in &describe.fields {
            assert!(DescribeFieldType::ALL.contains(&field.field_type));
        }
    }
}

#[test]
fn every_listed_object_generates_and_checks_with_each_feature_alone() {
    let Some((inputs, krate)) = generate("every_listed_object_generates") else {
        return;
    };
    let written: Vec<(SObjectApi, &str)> = krate
        .written
        .iter()
        .map(|o| (o.api, o.api_name.as_str()))
        .collect();
    let mut expected: Vec<(SObjectApi, &str)> =
        inputs.iter().map(|(a, d)| (*a, d.name.as_str())).collect();
    expected.sort();
    assert_eq!(written, expected);
    for object in &krate.written {
        assert_eq!(
            object.feature,
            format!("sobject-{}", object.api_name.to_case(Case::Kebab))
        );
    }
    krate.check_each_feature_alone();
    for object in krate.written.iter().filter(|o| o.secret_fields > 0) {
        let createable = inputs
            .iter()
            .any(|(a, d)| *a == object.api && d.name == object.api_name && d.createable);
        krate.append_to_lib(&secret_rule_module(object, createable));
    }
    // An object of `declared_type` has one type: the record module's is the declared one.
    for listed in sf_typegen::categories::SOBJECTS {
        let Some((path, _)) = listed.declared_type else {
            continue;
        };
        let record = &krate.object(listed.api_name).module;
        let name = listed.api_name;
        krate.append_to_lib(&format!(
            "#[cfg(test)]\n#[allow(dead_code)]\nfn same_{}(record: crate::{record}::{name}) -> crate::{path} {{ record }}\n",
            name.to_case(Case::Snake)
        ));
    }
    let mut features: Vec<&str> = krate.written.iter().map(|o| o.feature.as_str()).collect();
    features.push("schemars");
    krate.cargo(&["test", "--lib"], &features);
}

#[test]
fn every_secret_field_is_a_secret_string_and_counted() {
    let Some((inputs, krate)) = generate("every_secret_field_is_a_secret_string") else {
        return;
    };
    let modules = parse_modules(&krate.src);
    for (_, describe) in &inputs {
        let shapes = record_fields(&modules, krate.object(&describe.name));
        let secrets: Vec<&str> = describe
            .fields
            .iter()
            .filter(|f| {
                f.field_type == DescribeFieldType::EncryptedString
                    || SECRET_FIELDS
                        .iter()
                        .any(|s| s.object == describe.name && s.field == f.name)
            })
            .map(|f| f.name.as_str())
            .collect();
        for secret in &secrets {
            assert_eq!(
                shapes.get(*secret).map(String::as_str),
                Some("Option<SecretString>"),
                "{}.{secret}",
                describe.name
            );
        }
        assert_eq!(
            krate.object(&describe.name).secret_fields,
            secrets.len(),
            "{}",
            describe.name
        );
    }
    for secret in SECRET_FIELDS {
        assert!(
            inputs
                .iter()
                .any(|(_, d)| d.name == secret.object
                    && d.fields.iter().any(|f| f.name == secret.field)),
            "{}.{} is not in the describes",
            secret.object,
            secret.field
        );
    }
}

#[test]
fn restricted_picklists_are_enums_unless_org_valued_and_references_are_record_ids() {
    let Some((inputs, krate)) = generate("restricted_picklists_are_enums") else {
        return;
    };
    let modules = parse_modules(&krate.src);
    let enums_named = |name: &str| {
        count_items(
            &modules,
            |item| matches!(item, syn::Item::Enum(e) if e.ident == name),
        )
    };
    for (_, describe) in &inputs {
        let object = krate.object(&describe.name);
        let declared = sf_typegen::categories::SOBJECTS
            .iter()
            .any(|l| l.api_name == describe.name && l.declared_type.is_some());
        let shapes = record_fields(&modules, object);
        for f in &describe.fields {
            let path = format!("{}.{}", describe.name, f.name);
            let shape = shapes
                .get(&f.name)
                .unwrap_or_else(|| panic!("{path} has no field"));
            let secret = SECRET_FIELDS
                .iter()
                .any(|s| s.object == describe.name && s.field == f.name);
            if secret {
                continue;
            }
            match f.field_type {
                DescribeFieldType::Id | DescribeFieldType::Reference => {
                    assert_eq!(shape, "Option<RecordId>", "{path}");
                }
                DescribeFieldType::Picklist => {
                    let org_valued = ORG_VALUED_PICKLISTS
                        .iter()
                        .any(|p| p.object == describe.name && p.field == f.name);
                    let generated = format!("{}{}Value", describe.name, f.name);
                    if !f.restricted_picklist || org_valued {
                        assert_eq!(shape, "Option<String>", "{path}");
                    } else if declared && shape != &format!("Option<Picklist<{generated}>>") {
                        // The declared enum, when its values are the describe's: then no
                        // generated enum sits beside it.
                        assert_ne!(shape, "Option<String>", "{path}: a picklist as text");
                        assert_eq!(enums_named(&generated), 0, "{path}: a second enum");
                    } else {
                        assert_eq!(
                            shape,
                            &format!("Option<Picklist<{generated}>>"),
                            "{path}: the record holds Picklist<{generated}>"
                        );
                        assert_eq!(enums_named(&generated), 1, "{path}");
                    }
                }
                _ => {}
            }
        }
    }
}

#[test]
fn the_two_tooling_records_gain_facts_on_the_declared_types_and_no_second_type_exists() {
    let Some((inputs, krate)) = generate("the_two_tooling_records") else {
        return;
    };
    let committed = parse_modules(&super::record_crate::workspace().join("crates/sf-types/src"));
    let generated = parse_modules(&krate.src);
    let declared = |name: &str| {
        sf_typegen::categories::SOBJECTS
            .iter()
            .any(|l| l.api_name == name && l.declared_type.is_some())
    };
    for (_, describe) in inputs
        .iter()
        .filter(|(api, d)| *api == SObjectApi::Tooling && declared(&d.name))
    {
        let name = describe.name.as_str();
        let structs = |modules: &BTreeMap<String, syn::File>| {
            count_items(
                modules,
                |item| matches!(item, syn::Item::Struct(s) if s.ident == name),
            )
        };
        assert_eq!(structs(&committed), 1, "{name} is declared once");
        assert_eq!(
            structs(&generated),
            1,
            "{name}: a second type was generated"
        );
        assert_eq!(
            count_items(&generated, |item| implements_record(item, name)),
            1,
            "{name} implements Record once"
        );
        let descriptor = format!("{}_SOBJECT_DESCRIPTOR", name.to_case(Case::Constant));
        assert_eq!(
            count_items(
                &generated,
                |item| matches!(item, syn::Item::Static(s) if s.ident == descriptor)
            ),
            1,
            "{descriptor}"
        );
    }
}

#[test]
fn the_tooling_conflicts_are_the_documented_ones() {
    let Some(inputs) = filtered_inputs("the_tooling_conflicts") else {
        return;
    };
    let dir = tempfile::tempdir().expect("a directory");
    let refs: Vec<(SObjectApi, &DescribeSObject)> = inputs.iter().map(|(a, d)| (*a, d)).collect();
    super::describes::write_describe_dir(dir.path(), &refs);
    let names: Vec<(SObjectApi, sf_typegen::sobjects::SObjectName)> =
        sf_typegen::categories::SOBJECTS
            .iter()
            .filter(|l| {
                inputs
                    .iter()
                    .any(|(a, d)| *a == l.api && d.name == l.api_name)
            })
            .map(|l| {
                (
                    l.api,
                    sf_typegen::sobjects::SObjectName::from_static(l.api_name),
                )
            })
            .collect();
    let generation =
        SObjectGeneration::read(dir.path(), names, SObjectTarget::BusbarSfTypes).expect("reads");
    let conflicts = generation.tooling_conflicts();
    assert!(conflicts.iter().any(|c| c.object == "PackageInstallRequest"
        && c.field == "attributes"
        && c.kind == ConflictKind::OnlyInDeclaration));
    assert!(
        !conflicts
            .iter()
            .any(|c| c.kind == ConflictKind::OnlyInDescribe),
        "the documentation states none at API 68.0: {conflicts:?}"
    );
    for conflict in &conflicts {
        assert!(
            conflict.object == "PackageInstallRequest"
                || conflict.object == "SubscriberPackageVersion",
            "{conflict:?}"
        );
    }
}

#[test]
fn a_real_generation_is_deterministic_and_holds_no_org_data() {
    let Some((inputs, first)) = generate("a_real_generation_is_deterministic") else {
        return;
    };
    let refs: Vec<(SObjectApi, &DescribeSObject)> = inputs.iter().map(|(a, d)| (*a, d)).collect();
    let second = RecordCrate::generate(&refs);
    assert_eq!(files_under(&first.src), files_under(&second.src));
    assert_eq!(
        std::fs::read(&first.manifest).expect("a manifest"),
        std::fs::read(&second.manifest).expect("a manifest")
    );
    // A Tooling object's facts join its declared type's module, which the declarations
    // generator writes, so only the modules the records generation owns are scanned.
    let mut files: Vec<std::path::PathBuf> = first
        .written
        .iter()
        .filter(|o| o.api == SObjectApi::Rest)
        .map(|o| first.module_file(o))
        .collect();
    files.push(first.src.join("sobjects/mod.rs"));
    files.push(first.src.join("sobjects/object_table.rs"));
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        let found = org_data_in(&text);
        assert!(found.is_empty(), "{file:?}: {found:?}");
    }
}

/// Whether `field` of `object` is a secret: `encryptedstring` or a [`SECRET_FIELDS`] entry.
fn is_secret(object: &str, field: &sf_typegen::sobjects::DescribeField) -> bool {
    field.field_type == DescribeFieldType::EncryptedString
        || SECRET_FIELDS
            .iter()
            .any(|s| s.object == object && s.field == field.name)
}

#[test]
fn a_new_type_exists_exactly_for_a_createable_object_and_holds_its_createable_non_secrets() {
    let Some((inputs, krate)) = generate("a_new_type_exists_exactly_for_a_createable_object")
    else {
        return;
    };
    let modules = parse_modules(&krate.src);
    for (_, describe) in &inputs {
        let name = describe.name.as_str();
        let object = krate.object(name);
        let new = struct_fields(
            &modules,
            &format!("crate::{}", object.module),
            &format!("New{name}"),
        );
        if ["Organization", "SubscriberPackageVersion"].contains(&name) {
            assert!(!describe.createable, "{name}: the snapshot says createable");
        }
        if !describe.createable {
            assert_eq!(new, None, "{name} is not createable and has a New type");
            continue;
        }
        let new = new.unwrap_or_else(|| panic!("New{name} is missing"));
        let expected: std::collections::BTreeSet<&str> = describe
            .fields
            .iter()
            .filter(|f| f.createable && !is_secret(name, f))
            .map(|f| f.name.as_str())
            .collect();
        let found: std::collections::BTreeSet<&str> = new.keys().map(String::as_str).collect();
        assert_eq!(found, expected, "New{name}");
        assert!(
            new.values().all(|shape| !shape.contains("SecretString")),
            "New{name}: {new:?}"
        );
    }
}

#[test]
fn a_secret_of_a_declared_type_is_a_secret_string_with_only_the_declared_feature_on() {
    let Some((inputs, krate)) = generate("a_secret_of_a_declared_type") else {
        return;
    };
    let modules = parse_modules(&krate.src);
    let mut checks = String::from("#[cfg(test)]\n#[allow(dead_code)]\nmod declared_secrets {\n");
    let mut features = Vec::new();
    for listed in sf_typegen::categories::SOBJECTS {
        let Some((path, feature)) = listed.declared_type else {
            continue;
        };
        let Some((_, describe)) = inputs.iter().find(|(_, d)| d.name == listed.api_name) else {
            continue;
        };
        let module = format!("crate::{}", path.rsplit_once("::").map_or(path, |(m, _)| m));
        let file = &modules[&module];
        let declared = file
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Struct(s) if s.ident == listed.api_name => Some(s),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{path} is not declared"));
        for field in describe
            .fields
            .iter()
            .filter(|f| is_secret(listed.api_name, f))
        {
            let rust = field.name.to_case(Case::Snake);
            let member = declared
                .fields
                .iter()
                .find(|f| f.ident.as_ref().is_some_and(|i| *i == rust))
                .unwrap_or_else(|| panic!("{path}.{rust} is missing"));
            assert!(
                !member.attrs.iter().any(|a| a.path().is_ident("cfg")
                    || a.path().is_ident("cfg_attr")
                        && quote::ToTokens::to_token_stream(a)
                            .to_string()
                            .contains("serde")),
                "{path}.{rust}: its type depends on a feature"
            );
            checks.push_str(&format!(
                "    fn {}_{rust}(value: &crate::{path}) -> &Option<secrecy::SecretString> {{ &value.{rust} }}\n",
                listed.api_name.to_case(Case::Snake)
            ));
        }
        features.push(feature);
    }
    checks.push_str("}\n");
    krate.append_to_lib(&checks);
    features.sort_unstable();
    features.dedup();
    for feature in features {
        krate.cargo(&["test", "--lib", "--no-run"], &[feature]);
    }
}

#[test]
fn the_apex_class_and_trigger_are_records_of_their_own_beside_the_metadata_components() {
    let Some((_, krate)) = generate("the_apex_class_and_trigger") else {
        return;
    };
    let modules = parse_modules(&krate.src);
    for (name, module, component) in [
        ("ApexClass", "sobjects::apex_class", "crate::metadata::apex"),
        (
            "ApexTrigger",
            "sobjects::apex_trigger",
            "crate::metadata::apex",
        ),
    ] {
        let listed = sf_typegen::categories::SOBJECTS
            .iter()
            .find(|l| l.api_name == name)
            .unwrap_or_else(|| panic!("{name} is not listed"));
        assert_eq!(listed.api, SObjectApi::Tooling, "{name}");
        assert_eq!(listed.declared_type, None, "{name}");
        let object = krate.object(name);
        assert_eq!(object.module, module, "{name}");
        // The record is a struct of its own module, not a `pub use` of the component.
        let record = struct_fields(&modules, &format!("crate::{module}"), name)
            .unwrap_or_else(|| panic!("{module} declares no {name}"));
        assert!(
            !modules[&format!("crate::{module}")].items.iter().any(|item| matches!(item,
                syn::Item::Use(u) if quote::ToTokens::to_token_stream(u).to_string().contains("metadata"))),
            "{module} re-exports a metadata type"
        );
        assert_eq!(
            count_items(&modules, |item| implements_record(item, name)),
            1,
            "{name} implements Record once"
        );
        // The component stays the metadata type; the record's `Metadata` field holds it as
        // JSON, since the generator does not look a `soapType` up.
        assert!(
            struct_fields(&modules, component, name).is_some(),
            "{component}::{name} is still the component"
        );
        assert_eq!(
            record.get("Metadata").map(String::as_str),
            Some("Option<Value>"),
            "{name}.Metadata"
        );
    }
    // `ApexTrigger.TableEnumOrId` names the org's objects: text on both sides, no enum.
    assert!(ORG_VALUED_PICKLISTS
        .iter()
        .any(|p| (p.object, p.field) == ("ApexTrigger", "TableEnumOrId")));
    let module = "crate::sobjects::apex_trigger";
    for type_name in ["ApexTrigger", "NewApexTrigger"] {
        let shapes = struct_fields(&modules, module, type_name)
            .unwrap_or_else(|| panic!("{module} declares no {type_name}"));
        let shape = shapes.get("TableEnumOrId").map(String::as_str);
        assert!(
            shape == Some("Option<String>") || shape == Some("String"),
            "{type_name}.TableEnumOrId is {shape:?}"
        );
    }
    assert_eq!(
        count_items(&modules, |item| matches!(item,
            syn::Item::Enum(e) if e.ident == "ApexTriggerTableEnumOrIdValue")),
        0
    );
}
