//! Gates on the committed records of `busbar-sf-types` and their committed describe input.

use crate::generated::parse_modules;
use crate::sobjects::describes::{org_data_in, strings};
use convert_case::{Case, Casing};
use sf_typegen::categories::SOBJECTS;
use sf_typegen::sobjects::{filter, DescribeSObject, SObjectApi, SObjectTarget};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    crate::sobjects::record_crate::workspace()
}

fn committed_src() -> PathBuf {
    workspace().join("crates/sf-types/src")
}

/// The committed manifest's feature names.
fn committed_features() -> BTreeSet<String> {
    let text = std::fs::read_to_string(workspace().join("crates/sf-types/Cargo.toml"))
        .expect("the committed manifest");
    let document: toml_edit::DocumentMut = text.parse().expect("a valid manifest");
    document["features"]
        .as_table()
        .expect("[features]")
        .iter()
        .map(|(name, _)| name.to_owned())
        .collect()
}

#[test]
fn sobjects_lists_the_10_listed_objects() {
    let listed: Vec<(SObjectApi, &str)> = SOBJECTS.iter().map(|l| (l.api, l.api_name)).collect();
    assert_eq!(
        listed,
        [
            (SObjectApi::Rest, "ActiveScratchOrg"),
            (SObjectApi::Rest, "Organization"),
            (SObjectApi::Rest, "PermissionSet"),
            (SObjectApi::Rest, "PermissionSetAssignment"),
            (SObjectApi::Rest, "ScratchOrgInfo"),
            (SObjectApi::Rest, "User"),
            (SObjectApi::Tooling, "ApexClass"),
            (SObjectApi::Tooling, "ApexTrigger"),
            (SObjectApi::Tooling, "PackageInstallRequest"),
            (SObjectApi::Tooling, "SubscriberPackageVersion"),
        ]
    );
}

#[test]
fn every_sobjects_entry_states_its_need_and_its_feature_by_the_naming_rule() {
    let mut sorted: Vec<(SObjectApi, &str)> =
        SOBJECTS.iter().map(|l| (l.api, l.api_name)).collect();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        sorted,
        SOBJECTS
            .iter()
            .map(|l| (l.api, l.api_name))
            .collect::<Vec<_>>(),
        "ordered by API, then API name, without a repeat"
    );
    for listed in SOBJECTS {
        assert!(
            listed.reason.split_whitespace().count() >= 3,
            "{}: the reason states no need: {:?}",
            listed.api_name,
            listed.reason
        );
        assert_eq!(
            listed.feature,
            format!("sobject-{}", listed.api_name.to_case(Case::Kebab)),
            "{}",
            listed.api_name
        );
        assert!(!listed.api_name.contains("__"));
        assert_eq!(
            sf_typegen::sobjects::SObjectName::check(listed.api_name),
            Ok(())
        );
    }
}

#[test]
fn each_listed_object_states_what_it_is_in_salesforce() {
    let needs: Vec<(&str, &str)> = SOBJECTS.iter().map(|l| (l.api_name, l.reason)).collect();
    assert_eq!(
        needs,
        [
            (
                "ActiveScratchOrg",
                "the Dev Hub record of a live scratch org; deleting it deletes the scratch org"
            ),
            (
                "Organization",
                "the org's own facts: its ID, edition, instance and whether it is a sandbox or \
                 a scratch org"
            ),
            (
                "PermissionSet",
                "a named bundle of permissions that can be assigned to users; its ID is what an \
                 assignment refers to"
            ),
            (
                "PermissionSetAssignment",
                "the record that grants a permission set to a user; deleting it revokes the \
                 grant"
            ),
            (
                "ScratchOrgInfo",
                "the record a Dev Hub creates a scratch org from, and that reports the \
                 creation's status"
            ),
            (
                "User",
                "a person or integration that can log in to the org: its ID, user name and \
                 profile"
            ),
            (
                "ApexClass",
                "an Apex class in the org: its ID, name, body, API version and status"
            ),
            (
                "ApexTrigger",
                "an Apex trigger in the org: its ID, name, body, object and status"
            ),
            (
                "PackageInstallRequest",
                "the request that installs a package version into an org, and reports the \
                 install's status"
            ),
            (
                "SubscriberPackageVersion",
                "a package version as seen from a subscriber org: its ID, key protection and \
                 dependencies"
            ),
        ]
    );
}

#[test]
fn each_declared_type_resolves_to_a_committed_struct_whose_feature_the_record_feature_enables() {
    let declared: Vec<(&str, (&str, &str))> = SOBJECTS
        .iter()
        .filter_map(|l| l.declared_type.map(|d| (l.api_name, d)))
        .collect();
    assert_eq!(
        declared,
        [
            (
                "PackageInstallRequest",
                ("packaging::packages::PackageInstallRequest", "packaging")
            ),
            (
                "SubscriberPackageVersion",
                ("packaging::packages::SubscriberPackageVersion", "packaging")
            ),
        ]
    );
    let modules = parse_modules(&committed_src());
    let manifest: toml_edit::DocumentMut =
        std::fs::read_to_string(workspace().join("crates/sf-types/Cargo.toml"))
            .expect("the manifest")
            .parse()
            .expect("a manifest");
    for listed in SOBJECTS {
        let Some((path, feature)) = listed.declared_type else {
            continue;
        };
        let (module, name) = path.rsplit_once("::").expect("a path");
        let file = &modules[&format!("crate::{module}")];
        assert!(
            file.items
                .iter()
                .any(|item| matches!(item, syn::Item::Struct(s) if s.ident == name)),
            "{path} is not a committed struct"
        );
        assert_eq!(name, listed.api_name);
        let features = |name: &str| -> Option<Vec<&str>> {
            manifest["features"]
                .get(name)?
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        };
        let enabled = features(listed.feature)
            .unwrap_or_else(|| panic!("the manifest has no feature {}", listed.feature));
        assert!(
            enabled.contains(&feature),
            "{} does not enable {feature}: {enabled:?}",
            listed.feature
        );
        // A secret is a `SecretString` under every feature: the declared feature pulls
        // `secrecy` itself.
        let declared =
            features(feature).unwrap_or_else(|| panic!("the manifest has no feature {feature}"));
        assert!(declared.contains(&"dep:secrecy"), "{feature}: {declared:?}");
    }
}

#[test]
fn account_is_not_listed_and_no_org_valued_picklist_names_an_unlisted_object() {
    assert!(SOBJECTS.iter().all(|l| l.api_name != "Account"));
    assert!(!SOBJECTS.iter().any(|l| l.feature == "sobject-account"));
    for picklist in sf_typegen::sobjects::ORG_VALUED_PICKLISTS {
        assert!(
            SOBJECTS.iter().any(|l| l.api_name == picklist.object),
            "{}.{} names an object SOBJECTS does not list",
            picklist.object,
            picklist.field
        );
    }
}

/// The value of the member `name` of a struct expression, as a string literal.
fn string_member(value: &syn::ExprStruct, name: &str) -> Option<String> {
    value
        .fields
        .iter()
        .find_map(|field| match (&field.member, &field.expr) {
            (syn::Member::Named(ident), syn::Expr::Lit(lit)) if ident == name => match &lit.lit {
                syn::Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        })
}

/// The `api_name` and `feature` of a descriptor expression: a struct literal, or the
/// builder `SObjectDescriptor::new(api_name, rust_name, module, feature, api).with_…(…)`.
fn descriptor_names(expr: &syn::Expr) -> Option<(String, String)> {
    let literal = |expr: &syn::Expr| match expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    };
    match expr {
        syn::Expr::Struct(value) => Some((
            string_member(value, "api_name")?,
            string_member(value, "feature")?,
        )),
        syn::Expr::MethodCall(call) => descriptor_names(&call.receiver),
        syn::Expr::Call(call) => {
            let syn::Expr::Path(function) = &*call.func else {
                return None;
            };
            let segments: Vec<String> = function
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if !segments.ends_with(&["SObjectDescriptor".to_owned(), "new".to_owned()]) {
                return None;
            }
            let args: Vec<&syn::Expr> = call.args.iter().collect();
            Some((literal(args.first()?)?, literal(args.get(3)?)?))
        }
        _ => None,
    }
}

/// Every `SObjectDescriptor` static of the committed crate, by its `api_name`, with its
/// `feature`.
fn committed_descriptors(modules: &BTreeMap<String, syn::File>) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for file in modules.values() {
        for item in &file.items {
            let syn::Item::Static(item) = item else {
                continue;
            };
            let syn::Type::Path(ty) = &*item.ty else {
                continue;
            };
            let is_descriptor = ty
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "SObjectDescriptor");
            if !is_descriptor {
                continue;
            }
            if let Some((api_name, feature)) = descriptor_names(&item.expr) {
                found.insert(api_name, feature);
            }
        }
    }
    found
}

/// The self type of every `impl Record for …` of the committed crate, by last segment.
fn committed_records(modules: &BTreeMap<String, syn::File>) -> BTreeSet<String> {
    modules
        .values()
        .flat_map(|file| &file.items)
        .filter_map(|item| match item {
            syn::Item::Impl(i)
                if i.trait_.as_ref().is_some_and(|(path, _)| {
                    path.segments.last().is_some_and(|s| s.ident == "Record")
                }) =>
            {
                match &*i.self_ty {
                    syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_sobjects_entry_has_a_feature_a_descriptor_and_a_record_in_the_committed_crate() {
    let features = committed_features();
    let modules = parse_modules(&committed_src());
    let descriptors = committed_descriptors(&modules);
    let records = committed_records(&modules);
    let mut missing = Vec::new();
    for listed in SOBJECTS {
        if !features.contains(listed.feature) {
            missing.push(format!(
                "{}: no feature {}",
                listed.api_name, listed.feature
            ));
        }
        match descriptors.get(listed.api_name) {
            None => missing.push(format!("{}: no descriptor", listed.api_name)),
            Some(feature) if feature != listed.feature => {
                missing.push(format!(
                    "{}: its descriptor names {feature}",
                    listed.api_name
                ));
            }
            Some(_) => {}
        }
        if !records.contains(listed.api_name) {
            missing.push(format!("{}: no `impl Record`", listed.api_name));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn every_committed_sobject_feature_is_a_listed_object() {
    let listed: BTreeSet<&str> = SOBJECTS.iter().map(|l| l.feature).collect();
    let unlisted: Vec<String> = committed_features()
        .into_iter()
        .filter(|f| f.starts_with("sobject-") && !listed.contains(f.as_str()))
        .collect();
    assert!(
        unlisted.is_empty(),
        "features of no listed object (the exemplar's goes once records are generated): \
         {unlisted:?}"
    );
}

/// The committed describe input.
fn describe_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("describe")
}

#[test]
fn the_committed_describe_input_is_exactly_the_listed_objects_filtered() {
    let dir = describe_dir();
    let version = std::fs::read_to_string(dir.join("api-version.txt"))
        .unwrap_or_else(|e| panic!("{:?}: {e}", dir.join("api-version.txt")));
    assert_eq!(version.trim(), "68.0");
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    for folder in ["rest", "tooling"] {
        if let Ok(entries) = std::fs::read_dir(dir.join(folder)) {
            for entry in entries {
                let path = entry.expect("an entry").path();
                files.insert(path.strip_prefix(&dir).expect("under dir").to_path_buf());
            }
        }
    }
    let expected: BTreeSet<PathBuf> = SOBJECTS
        .iter()
        .map(|l| {
            let folder = match l.api {
                SObjectApi::Rest => "rest",
                SObjectApi::Tooling => "tooling",
            };
            PathBuf::from(folder).join(format!("{}.json", l.api_name))
        })
        .collect();
    assert_eq!(files, expected);
    for listed in SOBJECTS {
        let folder = match listed.api {
            SObjectApi::Rest => "rest",
            SObjectApi::Tooling => "tooling",
        };
        let path = dir.join(folder).join(format!("{}.json", listed.api_name));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        let committed: DescribeSObject =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        let again = filter(&text, listed.api, SObjectTarget::BusbarSfTypes)
            .unwrap_or_else(|e| panic!("{path:?}: {e}"));
        assert_eq!(
            again.describe, committed,
            "{path:?} is not as the filter writes it"
        );
        let mut found = Vec::new();
        strings(
            &serde_json::to_value(&committed).expect("serializes"),
            "$",
            &mut found,
        );
        let org_data: Vec<(String, Vec<String>)> = found
            .into_iter()
            .map(|(member, text)| (member, org_data_in(&text)))
            .filter(|(_, words)| !words.is_empty())
            .collect();
        assert!(org_data.is_empty(), "{path:?}: {org_data:?}");
    }
}

/// Whether the attributes gate an item on a Cargo feature.
fn gated_on_a_feature(attrs: &[syn::Attribute]) -> bool {
    use quote::ToTokens;
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .any(|a| a.to_token_stream().to_string().contains("feature"))
}

/// The files of the crate compiled with no feature on: from `lib.rs`, every `mod x;` not
/// gated on a feature, followed into `x.rs` or `x/mod.rs`.
fn always_compiled_files(src: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![(src.join("lib.rs"), src.to_path_buf())];
    while let Some((file, children_dir)) = pending.pop() {
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        let parsed = syn::parse_file(&text).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        files.push(file);
        for item in &parsed.items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            if module.content.is_some() || gated_on_a_feature(&module.attrs) {
                continue;
            }
            let name = module.ident.to_string();
            let flat = children_dir.join(format!("{name}.rs"));
            if flat.is_file() {
                pending.push((flat, children_dir.join(&name)));
            } else {
                let nested = children_dir.join(&name).join("mod.rs");
                pending.push((nested, children_dir.join(&name)));
            }
        }
    }
    files.sort();
    files
}

/// The ceiling on the lines compiled with no feature on.
///
/// The write-up measured 14,288 always-compiled hand-written lines with the `sobjects`
/// vocabulary and `record_id`. This gate counts every line of every file reached from
/// `lib.rs` through modules not gated on a feature, the generated `lib.rs`, `prelude.rs`,
/// `descriptor_table.rs` and module roots included, and measured
/// [`MEASURED_NO_FEATURE_LINES`], with the exemplar; the ceiling is that measure
/// and 10 percent (30,448), room for the generated `sobjects/mod.rs` and `object_table.rs`
/// of 10 objects and no more.
const NO_FEATURE_LINE_CEILING: usize = MEASURED_NO_FEATURE_LINES * 11 / 10;

/// The lines this gate counts with no feature on: 27,680, of which the generated `lib.rs`
/// (a re-export for each type), `descriptor_table.rs` (a catalog entry for each type and a
/// descriptor for each module and feature), `prelude.rs` and the module roots such as
/// `metadata/mod.rs` (a `mod` declaration for each module) are the part that grows with the
/// number of types, modules and features.
const MEASURED_NO_FEATURE_LINES: usize = 27_680;

#[test]
fn with_no_feature_on_the_crate_stays_under_its_line_ceiling() {
    let files = always_compiled_files(&committed_src());
    let lines: usize = files
        .iter()
        .map(|f| {
            std::fs::read_to_string(f)
                .map(|t| t.lines().count())
                .unwrap_or_default()
        })
        .sum();
    let list: Vec<String> = files
        .iter()
        .map(|f| {
            f.strip_prefix(committed_src())
                .unwrap_or(f)
                .display()
                .to_string()
        })
        .collect();
    assert!(
        lines <= NO_FEATURE_LINE_CEILING,
        "{lines} lines compile with no feature on (ceiling {NO_FEATURE_LINE_CEILING}): {list:?}"
    );
}

#[test]
fn no_committed_record_keeps_an_unrecognized_variant_or_the_replaced_picklist_value() {
    let modules = parse_modules(&committed_src());
    let mut found = Vec::new();
    for (path, file) in modules
        .iter()
        .filter(|(p, _)| p.starts_with("crate::sobjects"))
    {
        for item in &file.items {
            if let syn::Item::Enum(e) = item {
                if e.variants.iter().any(|v| v.ident == "Unrecognized") && e.ident != "Picklist" {
                    found.push(format!("{path}::{}", e.ident));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "enums with an Unrecognized variant: {found:?}"
    );
    assert!(
        !committed_src().join("sobjects/picklist_value.rs").exists(),
        "sobjects::PicklistValue is replaced and is deleted at regeneration"
    );
}

/// The names of the normal dependencies of `busbar-sf-types` with `features` alone, as
/// `cargo tree` resolves them for that package only.
fn dependency_names(features: &[&str]) -> BTreeSet<String> {
    let mut cargo = std::process::Command::new(env!("CARGO"));
    cargo
        .args([
            "tree",
            "--offline",
            "-p",
            "busbar-sf-types",
            "--no-default-features",
        ])
        .args(["-e", "normal", "--prefix", "none", "--format", "{p}"])
        .current_dir(workspace());
    if !features.is_empty() {
        cargo.args(["--features", &features.join(",")]);
    }
    let output = cargo.output().expect("running cargo tree");
    assert!(
        output.status.success(),
        "cargo tree failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

#[test]
fn with_no_feature_on_no_regex_url_or_http_is_a_dependency() {
    let none = dependency_names(&[]);
    for crate_name in ["regex", "url", "http"] {
        assert!(
            !none.contains(crate_name),
            "{crate_name} with no feature: {none:?}"
        );
    }
    // The query sees them where the features pull them in.
    let text_pattern = dependency_names(&["text-pattern"]);
    assert!(text_pattern.contains("regex"));
    assert!(!text_pattern.contains("url") && !text_pattern.contains("http"));
    let origin = dependency_names(&["origin"]);
    for crate_name in ["regex", "url", "http"] {
        assert!(
            origin.contains(crate_name),
            "{crate_name} with origin: {origin:?}"
        );
    }
}

#[test]
fn every_value_type_field_names_a_listed_object() {
    for entry in sf_typegen::sobjects::VALUE_TYPE_FIELDS {
        assert!(
            SOBJECTS.iter().any(|l| l.api_name == entry.object),
            "{}.{}: not a listed object",
            entry.object,
            entry.field
        );
    }
}
