//! [`SObjectGeneration`] on the synthetic describes: the emitted Rust, built in a copy of
//! `busbar-sf-types`.

use super::describes::{
    filtered, org_data_in, raw_organization, raw_user, with, write_describe_dir,
};
use super::record_crate::{files_under, secret_rule_module, RecordCrate};
use quote::ToTokens;
use serde_json::json;
use sf_typegen::sobjects::{
    DescribeSObject, SObjectApi, SObjectGeneration, SObjectGenerationError, SObjectName,
    SObjectTarget,
};
use std::collections::BTreeMap;

const REST: SObjectApi = SObjectApi::Rest;

fn organization() -> DescribeSObject {
    filtered(&raw_organization(), REST).describe
}

fn user() -> DescribeSObject {
    filtered(&raw_user(), REST).describe
}

fn generate() -> RecordCrate {
    RecordCrate::generate(&[(REST, &organization()), (REST, &user())])
}

/// A type with every path shortened to its last segment: `Option<crate::record_id::RecordId>`
/// is `Option<RecordId>`.
fn shape(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(path) => {
            let Some(last) = path.path.segments.last() else {
                return String::new();
            };
            match &last.arguments {
                syn::PathArguments::AngleBracketed(arguments) => {
                    let inner: Vec<String> = arguments
                        .args
                        .iter()
                        .filter_map(|a| match a {
                            syn::GenericArgument::Type(t) => Some(shape(t)),
                            _ => None,
                        })
                        .collect();
                    format!("{}<{}>", last.ident, inner.join(","))
                }
                _ => last.ident.to_string(),
            }
        }
        other => other.to_token_stream().to_string().replace(' ', ""),
    }
}

/// The serde name of a field or variant, from its `#[serde(rename = "…")]`.
fn serde_rename(attrs: &[syn::Attribute]) -> Option<String> {
    let mut name = None;
    for attr in attrs.iter().filter(|a| a.path().is_ident("serde")) {
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value: syn::LitStr = meta.value()?.parse()?;
                name = Some(value.value());
            } else if meta.input.peek(syn::Token![=]) {
                let _: syn::Expr = meta.value()?.parse()?;
            } else if meta.input.peek(syn::token::Paren) {
                let _ = meta.parse_nested_meta(|_| Ok(()));
            }
            Ok(())
        });
    }
    name
}

/// Whether the attributes have `#[serde(untagged)]`.
fn is_untagged(attrs: &[syn::Attribute]) -> bool {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("serde"))
        .any(|attr| attr.to_token_stream().to_string().contains("untagged"))
}

fn parse(path: &std::path::Path) -> syn::File {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    syn::parse_file(&text).unwrap_or_else(|e| panic!("{path:?} is not Rust: {e}"))
}

fn struct_named<'f>(file: &'f syn::File, name: &str) -> &'f syn::ItemStruct {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == name => Some(s),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no struct {name}"))
}

fn enum_named<'f>(file: &'f syn::File, name: &str) -> Option<&'f syn::ItemEnum> {
    file.items.iter().find_map(|item| match item {
        syn::Item::Enum(e) if e.ident == name => Some(e),
        _ => None,
    })
}

/// Each field of the struct `name` by its serde name, with its type's [`shape`].
fn field_shapes(file: &syn::File, name: &str) -> BTreeMap<String, String> {
    struct_named(file, name)
        .fields
        .iter()
        .map(|f| {
            let api = serde_rename(&f.attrs)
                .unwrap_or_else(|| panic!("{name}.{:?} has no serde name", f.ident));
            (api, shape(&f.ty))
        })
        .collect()
}

/// The traits the struct `name` derives, by last segment, `cfg_attr` derives included.
fn derives(file: &syn::File, name: &str) -> Vec<String> {
    let text: String = struct_named(file, name)
        .attrs
        .iter()
        .map(|a| a.to_token_stream().to_string())
        .collect();
    [
        "Serialize",
        "Deserialize",
        "JsonSchema",
        "Debug",
        "Clone",
        "Default",
    ]
    .iter()
    .filter(|t| text.split(|c: char| !c.is_alphanumeric()).any(|w| w == **t))
    .map(|t| (*t).to_owned())
    .collect()
}

#[test]
fn every_field_holds_its_one_documented_rust_type() {
    let krate = generate();
    let file = parse(&krate.module_file(krate.object("Organization")));
    let expected: BTreeMap<String, String> = [
        ("Id", "RecordId"),
        ("OwnerId", "RecordId"),
        ("ParentId", "RecordId"),
        ("IsActive", "bool"),
        ("Name", "String"),
        ("Notes", "String"),
        // The record side: listed or unlisted text, never refused on read.
        ("Status", "Picklist<OrganizationStatusValue>"),
        ("Kind", "String"),
        ("Tags", "Vec<String>"),
        ("Choice", "String"),
        ("Count", "i32"),
        ("Total", "i64"),
        ("Ratio", "f64"),
        ("Amount", "Decimal"),
        ("Share", "f64"),
        ("StartDate", "Date"),
        ("CreatedDate", "DateTime"),
        ("StartTime", "TimeOfDay"),
        ("Website", "String"),
        ("Email", "String"),
        ("Phone", "String"),
        ("Token", "SecretString"),
        ("Body", "String"),
        ("Address", "Address"),
        ("Location", "Location"),
        ("AnyValue", "Value"),
        ("Settings", "Value"),
        ("Payload", "Value"),
    ]
    .into_iter()
    .map(|(api, ty)| (api.to_owned(), format!("Option<{ty}>")))
    .collect();
    assert_eq!(field_shapes(&file, "Organization"), expected);
}

#[test]
fn the_new_type_holds_the_createable_fields_with_the_required_ones_as_plain_values() {
    let krate = generate();
    let file = parse(&krate.module_file(krate.object("Organization")));
    let shapes = field_shapes(&file, "NewOrganization");
    let describe = organization();
    for f in &describe.fields {
        // The one secret, `Token`, is supplied at send and never held by `New…`.
        let secret = f.name == "Token";
        let required = f.createable && !f.nillable && !f.defaulted_on_create;
        match shapes.get(&f.name) {
            None => assert!(
                !f.createable || secret,
                "{} is createable and not in NewOrganization",
                f.name
            ),
            Some(shape) => {
                assert!(f.createable && !secret, "{} is in NewOrganization", f.name);
                assert!(!shape.contains("SecretString"), "{}: {shape}", f.name);
                assert_eq!(
                    shape.starts_with("Option<"),
                    !required,
                    "{}: {shape}",
                    f.name
                );
            }
        }
    }
    assert_eq!(shapes.get("Name").map(String::as_str), Some("String"));
    assert_eq!(
        shapes.get("Status").map(String::as_str),
        Some("OrganizationStatusValue")
    );
    assert!(!shapes.contains_key("Token"));
    // Every `New…` type is a full serde value, secret or not.
    let new = derives(&file, "NewOrganization");
    for derived in ["Serialize", "Deserialize", "JsonSchema", "Debug"] {
        assert!(new.contains(&derived.to_owned()), "{derived}: {new:?}");
    }
    // The read side still holds the secret, as a `SecretString`.
    assert_eq!(
        field_shapes(&file, "Organization")["Token"],
        "Option<SecretString>"
    );
}

#[test]
fn a_record_with_a_secret_derives_neither_serialize_nor_json_schema_and_has_a_full_twin() {
    let krate = generate();
    let file = parse(&krate.module_file(krate.object("Organization")));
    let record = derives(&file, "Organization");
    assert!(record.contains(&"Deserialize".to_owned()), "{record:?}");
    assert!(!record.contains(&"Serialize".to_owned()), "{record:?}");
    assert!(!record.contains(&"JsonSchema".to_owned()), "{record:?}");
    // Its `Debug` is checked by running it, in the compiled crate: a derived one is redacted
    // too when the secret's own `Debug` is.
    let twin = derives(&file, "OrganizationWithoutSecrets");
    for derived in ["Serialize", "Deserialize", "JsonSchema"] {
        assert!(twin.contains(&derived.to_owned()), "{derived}: {twin:?}");
    }
    let mut record_fields = field_shapes(&file, "Organization");
    record_fields.remove("Token");
    assert_eq!(
        field_shapes(&file, "OrganizationWithoutSecrets"),
        record_fields
    );
    // A record with no secret has no twin and derives Serialize.
    let user = parse(&krate.module_file(krate.object("User")));
    assert!(derives(&user, "User").contains(&"Serialize".to_owned()));
    assert!(!user.items.iter().any(|item| matches!(
        item, syn::Item::Struct(s) if s.ident == "UserWithoutSecrets"
    )));
}

#[test]
fn restricted_picklists_become_enums_unless_org_valued() {
    let krate = generate();
    let organization = parse(&krate.module_file(krate.object("Organization")));
    let status = enum_named(&organization, "OrganizationStatusValue").expect("the Status enum");
    let variants: Vec<(String, Option<String>)> = status
        .variants
        .iter()
        .map(|v| (v.ident.to_string(), serde_rename(&v.attrs)))
        .collect();
    // Closed: exactly the listed values, each a unit variant, no catch-all.
    assert_eq!(
        variants,
        [
            ("New".to_owned(), Some("New".to_owned())),
            ("Active".to_owned(), Some("Active".to_owned()))
        ]
    );
    assert!(status
        .variants
        .iter()
        .all(|v| matches!(v.fields, syn::Fields::Unit) && !is_untagged(&v.attrs)));
    // The directions: `New…` holds the closed enum, the record `Picklist<…>`.
    assert_eq!(
        field_shapes(&organization, "NewOrganization")["Status"],
        "OrganizationStatusValue"
    );
    assert_eq!(
        field_shapes(&organization, "Organization")["Status"],
        "Option<Picklist<OrganizationStatusValue>>"
    );
    assert!(enum_named(&organization, "OrganizationKindValue").is_none());
    assert!(enum_named(&organization, "OrganizationTagsValue").is_none());

    let user = parse(&krate.module_file(krate.object("User")));
    assert!(enum_named(&user, "UserCurrencyIsoCodeValue").is_none());
    let zone = enum_named(&user, "UserTimeZoneSidKeyValue").expect("the time zone enum");
    assert!(zone.variants.iter().all(|v| v.ident != "Unrecognized"));
    let shapes = field_shapes(&user, "User");
    assert_eq!(shapes["CurrencyIsoCode"], "Option<String>");
    assert_eq!(
        shapes["TimeZoneSidKey"],
        "Option<Picklist<UserTimeZoneSidKeyValue>>"
    );
    if let Some(new) = user
        .items
        .iter()
        .any(|i| matches!(i, syn::Item::Struct(s) if s.ident == "NewUser"))
        .then(|| field_shapes(&user, "NewUser"))
    {
        if let Some(shape) = new.get("TimeZoneSidKey") {
            assert!(
                shape == "UserTimeZoneSidKeyValue" || shape == "Option<UserTimeZoneSidKeyValue>",
                "NewUser.TimeZoneSidKey: {shape}"
            );
        }
        if let Some(shape) = new.get("CurrencyIsoCode") {
            assert!(shape.contains("String"), "NewUser.CurrencyIsoCode: {shape}");
        }
    }
}

#[test]
fn the_generated_objects_report_their_module_feature_and_counts() {
    let krate = generate();
    let organization = krate.object("Organization");
    assert_eq!(organization.api, REST);
    assert_eq!(organization.module, "sobjects::organization");
    assert_eq!(organization.feature, "sobject-organization");
    assert_eq!(organization.fields, organization_field_count());
    assert_eq!(organization.picklist_enums, 1);
    assert_eq!(organization.secret_fields, 1);
    let user = krate.object("User");
    assert_eq!(user.feature, "sobject-user");
    assert_eq!(user.picklist_enums, 1);
    assert_eq!(user.secret_fields, 0);
    let order: Vec<&str> = krate.written.iter().map(|o| o.api_name.as_str()).collect();
    assert_eq!(order, ["Organization", "User"]);
}

fn organization_field_count() -> usize {
    organization().fields.len()
}

#[test]
fn the_manifest_gains_one_feature_per_object_and_keeps_every_other_entry() {
    let before: toml_edit::DocumentMut = std::fs::read_to_string(
        super::record_crate::workspace().join("crates/sf-types/Cargo.toml"),
    )
    .expect("the committed manifest")
    .parse()
    .expect("valid");
    let krate = generate();
    let after: toml_edit::DocumentMut = std::fs::read_to_string(&krate.manifest)
        .expect("the manifest")
        .parse()
        .expect("valid");
    let features = after["features"].as_table().expect("[features]");
    for feature in ["sobject-organization", "sobject-user"] {
        assert!(features.contains_key(feature), "{feature}");
    }
    for (name, value) in before["features"].as_table().expect("[features]") {
        if name.starts_with("sobject-") || name == "all-sobjects" {
            continue;
        }
        assert_eq!(
            features.get(name).map(|v| v.to_string()),
            Some(value.to_string()),
            "{name} changed"
        );
    }
    let all: Vec<&str> = features["all-sobjects"]
        .as_array()
        .expect("all-sobjects")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert_eq!(all, ["sobject-organization", "sobject-user"]);
}

#[test]
fn rust_decimal_stays_the_unconditional_dependency_of_the_manifest_and_no_feature_enables_it() {
    let committed: toml_edit::DocumentMut = std::fs::read_to_string(
        super::record_crate::workspace().join("crates/sf-types/Cargo.toml"),
    )
    .expect("the committed manifest")
    .parse()
    .expect("valid");
    let committed = &committed["dependencies"]["rust_decimal"];
    assert!(
        committed.get("optional").is_none(),
        "the committed manifest depends on rust_decimal unconditionally"
    );
    let krate = generate();
    // `Amount` is a currency field, so the objects need `rust_decimal`.
    let _ = krate.object("Organization");
    let after: toml_edit::DocumentMut = std::fs::read_to_string(&krate.manifest)
        .expect("the manifest")
        .parse()
        .expect("valid");
    assert_eq!(
        after["dependencies"]["rust_decimal"].to_string(),
        committed.to_string(),
        "the dependency is kept as the manifest has it"
    );
    for (name, enabled) in after["features"].as_table().expect("[features]") {
        let enabled = enabled.to_string();
        assert!(
            !enabled.contains("dep:rust_decimal"),
            "{name} enables rust_decimal: {enabled}"
        );
    }
}

#[test]
fn the_records_check_with_each_feature_alone_and_the_secret_rule_holds_by_type() {
    let krate = generate();
    krate.check_each_feature_alone();
    // The synthetic describe says the object is createable, so it has a `New…` type.
    krate.append_to_lib(&secret_rule_module(krate.object("Organization"), true));
    krate.append_to_lib(
        r#"
#[cfg(test)]
mod generated_facts {
    use crate::sobjects::{ListedValue, Picklist, Record, RecordField};
    use crate::sobjects::organization::{Organization, OrganizationStatusValue};
    use crate::sobjects::user::UserTimeZoneSidKeyValue;

    const ORGANIZATION_DESCRIPTOR: &crate::sobjects::SObjectDescriptor =
        <Organization as Record>::DESCRIPTOR;

    #[test]
    fn references_state_their_targets_and_picklists_their_values() {
        let field = |name: &str| ORGANIZATION_DESCRIPTOR
            .fields
            .iter()
            .find(|f| f.api_name == name)
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(field("OwnerId").reference_to, ["User", "Group"]);
        assert!(field("OwnerId").polymorphic_foreign_key);
        assert_eq!(field("ParentId").reference_to, ["Organization"]);
        assert!(field("Token").secret);
        assert!(field("Token").supplied_at_send);
        assert!(ORGANIZATION_DESCRIPTOR.fields.iter().all(|f| f.supplied_at_send == (f.secret && f.createable)));
        assert_eq!(field("Status").picklist_values, ["New", "Active"]);
        fn texts<V: ListedValue>() -> Vec<&'static str> {
            V::LISTED.iter().map(|v| v.as_str()).collect()
        }
        assert_eq!(texts::<OrganizationStatusValue>(), ["New", "Active"]);
        assert_eq!(texts::<UserTimeZoneSidKeyValue>(), ["Europe/Paris", "GMT"]);
        assert_eq!(<Organization as Record>::FIELDS.len(), ORGANIZATION_DESCRIPTOR.fields.len());
        for (field, descriptor) in <Organization as Record>::FIELDS.iter().zip(ORGANIZATION_DESCRIPTOR.fields) {
            assert!(std::ptr::eq(field.descriptor(), descriptor));
        }
        assert!(crate::sobjects::catalog()
            .objects()
            .iter()
            .any(|o| std::ptr::eq(*o, ORGANIZATION_DESCRIPTOR)));
    }

    #[test]
    fn a_reply_reads_with_unknown_members_and_an_unknown_picklist_value() {
        let record: Organization = serde_json::from_value(serde_json::json!({
            "attributes": {"type": "Organization"},
            "Id": "00D000000000001",
            "Status": "Suspended",
            "CreatedDate": "2024-05-01T12:34:56.000+0000",
            "StartTime": "08:30:00.000Z",
            "SomeNewerField": [1, 2]
        }))
        .expect("reads");
        // The record reads an unlisted value and keeps its text.
        assert_eq!(record.status.as_ref().map(Picklist::as_str), Some("Suspended"));
        assert_eq!(record.status.as_ref().and_then(Picklist::listed), None);
        let listed: Organization =
            serde_json::from_value(serde_json::json!({"Status": "Active"})).expect("reads");
        assert_eq!(listed.status, Some(Picklist::Listed(OrganizationStatusValue::Active)));
        // The `New…` side's closed enum refuses it.
        assert!(serde_json::from_value::<OrganizationStatusValue>(serde_json::json!("Suspended")).is_err());
    }
}
"#,
    );
    let mut features: Vec<&str> = krate.written.iter().map(|o| o.feature.as_str()).collect();
    features.push("schemars");
    krate.cargo(&["test", "--lib"], &features);
}

#[test]
fn a_generation_is_deterministic() {
    let first = generate();
    let second = generate();
    assert_eq!(
        files_under(&first.src.join("sobjects")),
        files_under(&second.src.join("sobjects"))
    );
    assert_eq!(
        std::fs::read(&first.manifest).expect("a manifest"),
        std::fs::read(&second.manifest).expect("a manifest")
    );
}

#[test]
fn the_generated_text_holds_no_host_no_record_id_and_no_double_underscore() {
    let krate = generate();
    let mut files: Vec<std::path::PathBuf> =
        krate.written.iter().map(|o| krate.module_file(o)).collect();
    files.push(krate.src.join("sobjects/mod.rs"));
    files.push(krate.src.join("sobjects/object_table.rs"));
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        let found = org_data_in(&text);
        assert!(found.is_empty(), "{file:?}: {found:?}");
    }
}

#[test]
fn read_refuses_a_missing_describe_an_unfiltered_one_and_a_missing_api_version() {
    let dir = tempfile::tempdir().expect("a directory");
    write_describe_dir(dir.path(), &[(REST, &user())]);
    let missing = SObjectGeneration::read(
        dir.path(),
        [(REST, "User"), (REST, "Organization")].map(|(a, n)| (a, SObjectName::from_static(n))),
        SObjectTarget::BusbarSfTypes,
    );
    assert!(matches!(
        missing,
        Err(SObjectGenerationError::MissingDescribe { api: SObjectApi::Rest, ref api_name, .. })
            if api_name == "Organization"
    ));

    // A describe committed without the filter: it still has a custom field.
    let unfiltered: DescribeSObject =
        serde_json::from_value(raw_organization()).expect("a raw describe reads");
    write_describe_dir(dir.path(), &[(REST, &unfiltered)]);
    assert!(matches!(
        SObjectGeneration::read(
            dir.path(),
            [(REST, SObjectName::from_static("Organization"))],
            SObjectTarget::BusbarSfTypes
        ),
        Err(SObjectGenerationError::Filter { .. })
    ));

    // A committed describe edited by hand to hold a host.
    let edited: DescribeSObject = serde_json::from_value(with(
        serde_json::to_value(organization()).expect("serializes"),
        json!({"associateParentEntity": "acme.my.salesforce.com"}),
    ))
    .expect("reads");
    write_describe_dir(dir.path(), &[(REST, &edited)]);
    assert!(matches!(
        SObjectGeneration::read(
            dir.path(),
            [(REST, SObjectName::from_static("Organization"))],
            SObjectTarget::BusbarSfTypes
        ),
        Err(SObjectGenerationError::Filter { .. })
    ));

    write_describe_dir(dir.path(), &[(REST, &user())]);
    std::fs::remove_file(dir.path().join("api-version.txt")).expect("removed");
    assert!(matches!(
        SObjectGeneration::read(
            dir.path(),
            [(REST, SObjectName::from_static("User"))],
            SObjectTarget::BusbarSfTypes
        ),
        Err(SObjectGenerationError::Io { .. })
    ));
}

#[test]
fn read_reports_the_api_version_and_orders_objects_by_api_then_name() {
    let dir = tempfile::tempdir().expect("a directory");
    write_describe_dir(dir.path(), &[(REST, &user()), (REST, &organization())]);
    let generation = SObjectGeneration::read(
        dir.path(),
        [(REST, "User"), (REST, "Organization")].map(|(a, n)| (a, SObjectName::from_static(n))),
        SObjectTarget::BusbarSfTypes,
    )
    .expect("reads");
    assert_eq!(generation.api_version(), "68.0");
    let order: Vec<&str> = generation
        .objects()
        .iter()
        .map(|(_, d)| d.name.as_str())
        .collect();
    assert_eq!(order, ["Organization", "User"]);
    assert!(
        generation.tooling_conflicts().is_empty(),
        "no Tooling object was read"
    );
}

#[test]
fn an_object_the_snapshot_says_is_not_createable_has_no_new_type_and_keeps_every_field() {
    let mut describe = organization();
    describe.createable = false;
    let krate = RecordCrate::generate(&[(REST, &describe)]);
    let file = parse(&krate.module_file(krate.object("Organization")));
    let items: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(s) => Some(s.ident.to_string()),
            syn::Item::Impl(i) => i
                .trait_
                .as_ref()
                .and_then(|(path, _)| path.segments.last())
                .map(|s| s.ident.to_string()),
            _ => None,
        })
        .collect();
    assert!(!items.iter().any(|i| i == "NewOrganization"), "{items:?}");
    assert!(!items.iter().any(|i| i == "NewRecord"), "{items:?}");
    assert_eq!(
        field_shapes(&file, "Organization").len(),
        describe.fields.len()
    );
}

#[test]
fn two_items_of_one_module_never_share_a_name_and_a_clash_is_a_name_collision() {
    // Two restricted picklists whose names differ only by `_`: their value enums would be
    // named alike.
    let mut raw = raw_organization();
    let fields = raw["fields"].as_array_mut().expect("fields");
    for name in ["BigKind", "Big_Kind"] {
        fields.push(with(
            super::describes::field(name, "picklist"),
            json!({"restrictedPicklist": true,
                   "picklistValues": super::describes::entries(&["Small", "Large"])}),
        ));
    }
    let describe = filtered(&raw, REST).describe;
    let dir = tempfile::tempdir().expect("a directory");
    let describe_dir = dir.path().join("describe");
    write_describe_dir(&describe_dir, &[(REST, &describe)]);
    let generation = SObjectGeneration::read(
        &describe_dir,
        [(REST, SObjectName::from_static("Organization"))],
        SObjectTarget::BusbarSfTypes,
    )
    .expect("reads");
    let module_dir = dir.path().join("sobjects");
    match generation.write(&sf_typegen::sobjects::SObjectOutput {
        module_dir: module_dir.clone(),
        manifest: None,
    }) {
        Err(SObjectGenerationError::NameCollision { module, name }) => {
            assert!(module.contains("organization"), "{module}");
            assert!(!name.is_empty());
        }
        Err(other) => panic!("refused as {other}"),
        Ok(written) => {
            let file = parse(&module_dir.join(format!(
                "{}.rs",
                written[0].module.rsplit("::").next().unwrap_or_default()
            )));
            let mut seen = std::collections::BTreeSet::new();
            for item in &file.items {
                let name = match item {
                    syn::Item::Struct(s) => s.ident.to_string(),
                    syn::Item::Enum(e) => e.ident.to_string(),
                    syn::Item::Static(s) => s.ident.to_string(),
                    syn::Item::Const(c) => c.ident.to_string(),
                    _ => continue,
                };
                assert!(seen.insert(name.clone()), "two items are named {name}");
            }
        }
    }
}

#[test]
fn the_descriptor_static_of_a_record_is_its_sobject_descriptor() {
    let krate = generate();
    let file = parse(&krate.module_file(krate.object("Organization")));
    let statics: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Static(s) if s.ident.to_string().ends_with("_DESCRIPTOR") => {
                Some(s.ident.to_string())
            }
            _ => None,
        })
        .collect();
    assert_eq!(statics, ["ORGANIZATION_SOBJECT_DESCRIPTOR"]);
    // Built with the descriptor builders, never a struct literal.
    struct Literals(Vec<String>);
    impl<'ast> syn::visit::Visit<'ast> for Literals {
        fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
            if let Some(last) = e.path.segments.last() {
                let name = last.ident.to_string();
                if [
                    "SObjectDescriptor",
                    "SObjectFieldDescriptor",
                    "ChildRelationship",
                ]
                .contains(&name.as_str())
                {
                    self.0.push(name);
                }
            }
            syn::visit::visit_expr_struct(self, e);
        }
    }
    let mut literals = Literals(Vec::new());
    syn::visit::Visit::visit_file(&mut literals, &file);
    assert!(literals.0.is_empty(), "struct literals: {:?}", literals.0);
}
