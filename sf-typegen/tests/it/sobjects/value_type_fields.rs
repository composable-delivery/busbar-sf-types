//! [`VALUE_TYPE_FIELDS`]: each entry names a committed field, cites its rule, and puts its
//! `values` type on the side its [`ValueTypeScope`] states.

use super::committed_generation::Committed;
use super::describes::{committed_inputs, field, filtered, raw_user, with};
use super::real_inputs::struct_fields;
use super::record_crate::{workspace, RecordCrate};
use crate::generated::parse_modules;
use serde_json::{json, Value};
use sf_typegen::sobjects::{
    DescribeFieldType, RuleSource, SObjectApi, ValueType, ValueTypeScope, VALUE_TYPE_FIELDS,
};
use toml_edit::DocumentMut;

/// The type's name as a shape shows it: the last segment of its path.
fn short(value_type: ValueType) -> &'static str {
    value_type
        .rust_path()
        .rsplit("::")
        .next()
        .unwrap_or_default()
}

#[test]
fn each_value_type_names_its_values_path_and_the_feature_it_needs() {
    for (value_type, path, feature) in [
        (
            ValueType::Username,
            "::busbar_sf_types::values::Username",
            Some("text-pattern"),
        ),
        (
            ValueType::OrgName,
            "::busbar_sf_types::values::OrgName",
            Some("text-pattern"),
        ),
        (
            ValueType::DurationDays,
            "::busbar_sf_types::values::DurationDays",
            None,
        ),
        (
            ValueType::Features,
            "::busbar_sf_types::values::Features",
            None,
        ),
        (
            ValueType::Origin,
            "::busbar_sf_types::values::Origin",
            Some("origin"),
        ),
    ] {
        assert_eq!(value_type.rust_path(), path);
        assert_eq!(value_type.feature(), feature, "{value_type:?}");
    }
    let manifest: DocumentMut =
        std::fs::read_to_string(workspace().join("crates/sf-types/Cargo.toml"))
            .expect("the manifest")
            .parse()
            .expect("a valid manifest");
    let features = |name: &str| -> Vec<String> {
        manifest["features"]
            .get(name)
            .and_then(|i| i.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_else(|| panic!("no feature {name}"))
    };
    assert_eq!(features("text-pattern"), ["dep:regex"]);
    assert_eq!(features("origin"), ["text-pattern", "dep:url", "dep:http"]);
}

#[test]
fn every_entry_names_a_field_of_a_committed_describe_once() {
    let inputs = committed_inputs();
    let mut seen = std::collections::BTreeSet::new();
    for entry in VALUE_TYPE_FIELDS {
        let path = format!("{}.{}", entry.object, entry.field);
        assert!(seen.insert(path.clone()), "{path} is listed twice");
        let (_, describe) = inputs
            .iter()
            .find(|(_, d)| d.name == entry.object)
            .unwrap_or_else(|| panic!("{path}: no committed describe of {}", entry.object));
        let field = describe
            .fields
            .iter()
            .find(|f| f.name == entry.field)
            .unwrap_or_else(|| panic!("{path}: not in the committed describe"));
        // A checked type replaces text or a whole number, never a picklist or a secret.
        assert!(
            matches!(
                field.field_type,
                DescribeFieldType::String
                    | DescribeFieldType::Email
                    | DescribeFieldType::Url
                    | DescribeFieldType::TextArea
                    | DescribeFieldType::Int
                    | DescribeFieldType::Double
            ),
            "{path}: {:?}",
            field.field_type
        );
        if entry.scope == ValueTypeScope::RecordOnly {
            assert!(
                !field.createable,
                "{path}: RecordOnly is for a field the server sets"
            );
        }
    }
}

#[test]
fn every_entry_cites_a_documented_sentence_or_is_marked_to_be_confirmed() {
    for entry in VALUE_TYPE_FIELDS {
        let path = format!("{}.{}", entry.object, entry.field);
        match entry.source {
            RuleSource::Documented { url, sentence } => {
                assert!(url.starts_with("https://"), "{path}: {url}");
                assert!(
                    sentence.split_whitespace().count() >= 4,
                    "{path}: {sentence:?} is not a sentence"
                );
            }
            RuleSource::ToBeConfirmed { page, belief } => {
                assert!(!page.trim().is_empty(), "{path}: no page to read");
                assert!(!belief.trim().is_empty(), "{path}: no belief");
            }
        }
        // A rule that may be stricter than the platform's is never put on the record.
        if matches!(entry.source, RuleSource::ToBeConfirmed { .. })
            && matches!(entry.value_type, ValueType::Username | ValueType::OrgName)
        {
            assert_eq!(entry.scope, ValueTypeScope::NewOnly, "{path}");
        }
    }
}

#[test]
fn each_entry_holds_its_type_on_its_stated_side_and_its_object_turns_on_the_types_feature() {
    let committed = Committed::generate();
    let manifest: DocumentMut = std::fs::read_to_string(&committed.krate.manifest)
        .expect("the generated manifest")
        .parse()
        .expect("a valid manifest");
    for entry in VALUE_TYPE_FIELDS {
        let path = format!("{}.{}", entry.object, entry.field);
        let checked = short(entry.value_type);
        let describe = committed
            .generated_objects()
            .find(|d| d.name == entry.object)
            .unwrap_or_else(|| panic!("{path}: not generated"));
        let createable = describe
            .fields
            .iter()
            .any(|f| f.name == entry.field && f.createable);
        let record = committed
            .fields(entry.object, entry.object)
            .expect("the record");
        let on_record = record.get(entry.field).map(String::as_str);
        let wanted = format!("Option<{checked}>");
        match entry.scope {
            ValueTypeScope::RecordAndNew | ValueTypeScope::RecordOnly => {
                assert_eq!(on_record, Some(wanted.as_str()), "{path} on the record");
            }
            ValueTypeScope::NewOnly => {
                assert!(
                    on_record.is_some() && on_record != Some(wanted.as_str()),
                    "{path}: the record keeps the describe's type, not {on_record:?}"
                );
            }
        }
        if let Some(new) = committed.fields(entry.object, &format!("New{}", entry.object)) {
            let on_new = new.get(entry.field).map(String::as_str);
            match (entry.scope, createable) {
                (ValueTypeScope::RecordAndNew | ValueTypeScope::NewOnly, true) => assert!(
                    on_new == Some(checked) || on_new == Some(wanted.as_str()),
                    "{path}: New{} holds {on_new:?}, not {checked}",
                    entry.object
                ),
                _ => assert!(
                    on_new.is_none_or(|s| !s.contains(checked)),
                    "{path}: New{} holds {on_new:?}",
                    entry.object
                ),
            }
        }
        if let Some(needed) = entry.value_type.feature() {
            let feature = &committed.krate.object(entry.object).feature;
            let enabled: Vec<&str> = manifest["features"][feature.as_str()]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
                .unwrap_or_default();
            assert!(
                enabled.contains(&needed),
                "{path}: {feature} = {enabled:?} does not turn on {needed}"
            );
        }
    }
}

#[test]
fn a_url_field_not_listed_stays_text_on_both_sides() {
    // Committed: every `url` field that is not an entry.
    let committed = Committed::generate();
    for describe in committed.generated_objects() {
        let record = committed
            .fields(&describe.name, &describe.name)
            .expect("the record");
        for f in describe.fields.iter().filter(|f| {
            f.field_type == DescribeFieldType::Url
                && !VALUE_TYPE_FIELDS
                    .iter()
                    .any(|e| e.object == describe.name && e.field == f.name)
        }) {
            assert_eq!(
                record.get(&f.name).map(String::as_str),
                Some("Option<String>"),
                "{}.{}",
                describe.name,
                f.name
            );
        }
    }
    // Synthetic: a `User` with a `LoginUrl` (an entry only on `ScratchOrgInfo`) and another
    // `url` field, both createable.
    let mut raw: Value = raw_user();
    let fields = raw["fields"].as_array_mut().expect("fields");
    for name in ["LoginUrl", "WebsiteUrl"] {
        fields.push(with(
            field(name, "url"),
            json!({"createable": true, "nillable": true}),
        ));
    }
    let user = filtered(&raw, SObjectApi::Rest).describe;
    let krate = RecordCrate::generate(&[(SObjectApi::Rest, &user)]);
    let modules = parse_modules(&krate.src);
    let module = format!("crate::{}", krate.object("User").module);
    for name in ["User", "NewUser"] {
        let shapes = struct_fields(&modules, &module, name).unwrap_or_else(|| panic!("{name}"));
        for url in ["LoginUrl", "WebsiteUrl"] {
            assert_eq!(
                shapes.get(url).map(String::as_str),
                Some("Option<String>"),
                "{name}.{url}"
            );
        }
    }
}
