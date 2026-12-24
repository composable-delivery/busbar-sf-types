//! The JSON Schema of a type agrees with the reader of its JSON: what the reader accepts, from
//! the retrieved documents, validates, and a value of the wrong kind or a missing required key
//! is refused by both.
//!
//! They do not agree on an undeclared key: the reader refuses it and the schema, which states
//! no `additionalProperties`, admits it. The documentation of `schema_registry` says so, and
//! one ignored test states the agreement that would remove the difference.

#![cfg(all(
    feature = "schemars",
    feature = "apex",
    feature = "custommetadata",
    feature = "flows",
    feature = "layouts",
    feature = "objects",
    feature = "permissions",
    feature = "settings",
    feature = "sobject-permission-set-assignment"
))]

use busbar_sf_types::schema_registry::schema_for_type;
use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
use busbar_sf_types::traits::XmlSerializable;
use jsonschema::Validator;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

mod fixture_files;

use fixture_files::fixture_path;

/// The most documents of one type that are read.
const SAMPLE: usize = 25;

fn validator(type_name: &str) -> Validator {
    // The schema registry lists the metadata, settings and packaging types, not the records.
    let schema = if type_name == "PermissionSetAssignment" {
        serde_json::to_value(schemars::schema_for!(PermissionSetAssignment)).expect("serializes")
    } else {
        schema_for_type(type_name).unwrap_or_else(|| panic!("no schema of {type_name}"))
    };
    jsonschema::validator_for(&schema).unwrap_or_else(|error| panic!("{type_name}: {error}"))
}

/// The first [`SAMPLE`] files, by name, of the retrieved 68.0 directory `directory` whose names
/// end in `suffix`.
fn retrieved(directory: &str, suffix: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> =
        fs::read_dir(fixture_path(&format!("retrieved/68.0/{directory}")))
            .expect(directory)
            .map(|entry| entry.expect(directory).path())
            .filter(|path| path.to_string_lossy().ends_with(suffix))
            .collect();
    files.sort();
    files.truncate(SAMPLE);
    assert!(!files.is_empty(), "no {suffix} in {directory}");
    files
}

/// The JSON of each retrieved document of the type `T`.
fn documents<T: XmlSerializable + Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(
    directory: &str,
    suffix: &str,
) -> Vec<Value> {
    retrieved(directory, suffix)
        .into_iter()
        .map(|path| {
            let what = path.display().to_string();
            let xml = fs::read_to_string(&path).expect(&what);
            let read = T::from_metadata_xml(&xml).unwrap_or_else(|e| panic!("{what}: {e}"));
            let value = serde_json::to_value(&read).expect(&what);
            let again: T = serde_json::from_value(value.clone()).expect(&what);
            assert_eq!(again, read, "{what}");
            value
        })
        .collect()
}

/// Adds the key `notAField` to the first object found by descending from `value`: the root when
/// `nested` is false, else the first object below it. Returns whether one was found.
fn add_undeclared_key(value: &mut Value, nested: bool) -> bool {
    match value {
        Value::Object(map) if !nested => {
            map.insert("notAField".to_owned(), json!("x"));
            true
        }
        Value::Object(map) => map.values_mut().any(|child| match child {
            Value::Object(_) => add_undeclared_key(child, false),
            Value::Array(_) => add_undeclared_key(child, true),
            _ => false,
        }),
        Value::Array(items) => items.iter_mut().any(|item| match item {
            Value::Object(_) => add_undeclared_key(item, false),
            _ => false,
        }),
        _ => false,
    }
}

/// Gives the first string below `value` the wrong kind. Returns whether one was found.
fn break_a_value(value: &mut Value) -> bool {
    match value {
        Value::String(_) | Value::Bool(_) => {
            *value = json!({ "not": "a scalar" });
            true
        }
        Value::Object(map) => map.values_mut().any(break_a_value),
        Value::Array(items) => items.iter_mut().any(break_a_value),
        _ => false,
    }
}

struct Sample {
    type_name: &'static str,
    documents: Vec<Value>,
    error: fn(&Value) -> Option<String>,
}

/// Why the reader of `T` refuses `value`, or `None` when it reads it.
fn refusal<T: DeserializeOwned>(value: &Value) -> Option<String> {
    serde_json::from_value::<T>(value.clone())
        .err()
        .map(|error| error.to_string())
}

macro_rules! sample {
    ($type:ty, $name:literal, $directory:literal, $suffix:literal) => {
        Sample {
            type_name: $name,
            documents: documents::<$type>($directory, $suffix),
            error: refusal::<$type>,
        }
    };
}

/// Types of several shapes: flat, list-heavy, deeply nested, a parent of child components,
/// with `xsi:type` values, settings, and a record of the REST API.
fn samples() -> Vec<Sample> {
    use busbar_sf_types::metadata::apex::ApexClass;
    use busbar_sf_types::metadata::custommetadata::CustomMetadata;
    use busbar_sf_types::metadata::flows::Flow;
    use busbar_sf_types::metadata::layouts::Layout;
    use busbar_sf_types::metadata::objects::CustomObject;
    use busbar_sf_types::metadata::permissions::PermissionSet;
    use busbar_sf_types::settings::org_settings::AccountSettings;

    vec![
        sample!(ApexClass, "ApexClass", "classes", ".cls-meta.xml"),
        sample!(
            PermissionSet,
            "PermissionSet",
            "permissionsets",
            ".permissionset"
        ),
        sample!(Flow, "Flow", "flows", ".flow"),
        sample!(Layout, "Layout", "layouts", ".layout"),
        sample!(CustomObject, "CustomObject", "objects", ".object"),
        sample!(CustomMetadata, "CustomMetadata", "customMetadata", ".md"),
        sample!(
            AccountSettings,
            "AccountSettings",
            "settings",
            "Account.settings"
        ),
        Sample {
            type_name: "PermissionSetAssignment",
            // The response of the REST API for one record, with its `attributes`.
            documents: vec![json!({
                "attributes": {
                    "type": "PermissionSetAssignment",
                    "url": "/services/data/v68.0/sobjects/PermissionSetAssignment/0Pa000000000001"
                },
                "Id": "0Pa000000000001",
                "PermissionSetId": "0PS000000000001",
                "AssigneeId": "005000000000001"
            })],
            error: refusal::<PermissionSetAssignment>,
        },
    ]
}

#[test]
fn what_the_reader_accepts_validates() {
    for sample in samples() {
        let validator = validator(sample.type_name);
        for document in &sample.documents {
            if let Some(error) = (sample.error)(document) {
                panic!("{}: {error}: {document}", sample.type_name);
            }
            let errors: Vec<String> = validator
                .iter_errors(document)
                .map(|e| format!("{} at {}", e, e.instance_path()))
                .take(3)
                .collect();
            assert!(errors.is_empty(), "{}: {errors:?}", sample.type_name);
        }
    }
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_by_both() {
    for sample in samples() {
        let validator = validator(sample.type_name);
        let mut broken = sample.documents[0].clone();
        assert!(break_a_value(&mut broken), "{}", sample.type_name);
        assert!(
            (sample.error)(&broken).is_some(),
            "reader, {}: {broken}",
            sample.type_name
        );
        assert!(
            !validator.is_valid(&broken),
            "schema, {}: {broken}",
            sample.type_name
        );
    }
}

/// What the reader refuses is the same for every type here; the schema's side of it is the
/// ignored test below.
#[test]
fn an_undeclared_key_is_refused_by_the_reader() {
    let mut nested_cases = 0;
    for sample in samples() {
        // A record reads the response of the REST API, whose other keys it may hold.
        if sample.type_name == "PermissionSetAssignment" {
            continue;
        }
        for nested in [false, true] {
            let mut changed = sample.documents[0].clone();
            if add_undeclared_key(&mut changed, nested) {
                nested_cases += usize::from(nested);
                assert!(
                    (sample.error)(&changed).is_some(),
                    "{}: {changed}",
                    sample.type_name
                );
            }
        }
    }
    assert!(nested_cases > 2, "{nested_cases}");
}

#[test]
#[ignore = "documented difference: the schemas state no additionalProperties, so admit keys the reader refuses"]
fn an_undeclared_key_is_refused_by_the_schema() {
    for sample in samples() {
        let mut changed = sample.documents[0].clone();
        assert!(add_undeclared_key(&mut changed, false));
        if (sample.error)(&changed).is_some() {
            assert!(
                !validator(sample.type_name).is_valid(&changed),
                "{}",
                sample.type_name
            );
        }
    }
}
