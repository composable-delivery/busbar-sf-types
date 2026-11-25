//! The JSON Schema of `CustomObject` lists each enum-typed field's declared values and accepts
//! any other string, as the enum reads one.

use busbar_sf_types::metadata::objects::SharingModel;
use busbar_sf_types::open_enum::OpenEnum;
use busbar_sf_types::schema_registry::schema_for_type;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// Follows a local `$ref` (`#/$defs/Name` or `#/definitions/Name`) to its definition.
fn dereference<'s>(root: &'s Value, schema: &'s Value) -> &'s Value {
    match schema["$ref"].as_str() {
        Some(reference) => {
            let pointer = reference.strip_prefix('#').expect("a local reference");
            dereference(
                root,
                root.pointer(pointer)
                    .unwrap_or_else(|| panic!("{reference} resolves")),
            )
        }
        None => schema,
    }
}

/// What a schema says of strings: the values it lists, and whether it also accepts any string.
#[derive(Debug, Default, PartialEq, Eq)]
struct Strings {
    listed: BTreeSet<String>,
    any: bool,
}

/// The strings `schema` lists and whether it accepts any string.
///
/// `null` branches of an `anyOf`/`oneOf` (an `Option`) are ignored.
fn strings(root: &Value, schema: &Value) -> Strings {
    let schema = dereference(root, schema);
    if let Some(values) = schema["enum"].as_array() {
        return Strings {
            listed: values
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            any: false,
        };
    }
    if let Some(value) = schema["const"].as_str() {
        return Strings {
            listed: BTreeSet::from([value.to_owned()]),
            any: false,
        };
    }
    let Some(branches) = schema["anyOf"]
        .as_array()
        .or_else(|| schema["oneOf"].as_array())
    else {
        return Strings {
            listed: BTreeSet::new(),
            any: schema["type"] == "string",
        };
    };
    let mut found = Strings::default();
    for branch in branches {
        if dereference(root, branch)["type"] == "null" {
            continue;
        }
        let branch = strings(root, branch);
        found.listed.extend(branch.listed);
        found.any |= branch.any;
    }
    found
}

fn custom_object_schema() -> Value {
    schema_for_type("CustomObject").expect("CustomObject has a schema")
}

#[test]
fn custom_field_type_schema_lists_field_type_values_and_accepts_any_string() {
    let root = custom_object_schema();
    let field = dereference(&root, &root["properties"]["fields"]["items"]);
    let found = strings(&root, &field["properties"]["type"]);
    assert!(
        ["Picklist", "Text", "MasterDetail"]
            .iter()
            .all(|v| found.listed.contains(*v)),
        "{found:?}"
    );
    assert!(found.any, "{found:?}");
}

#[test]
fn custom_object_sharing_model_schema_lists_exactly_the_declared_values_and_accepts_any_string() {
    let root = custom_object_schema();
    let found = strings(&root, &root["properties"]["sharingModel"]);
    let declared: BTreeSet<String> = SharingModel::DECLARED
        .iter()
        .map(|v| (*v).to_owned())
        .collect();
    assert!(declared.contains("ControlledByParent"), "{declared:?}");
    assert_eq!(
        found,
        Strings {
            listed: declared,
            any: true
        }
    );
}

/// The schema of one enum is `anyOf` the declared values and any string, in that order.
#[test]
fn an_enum_schema_is_any_of_its_declared_values_and_a_string() {
    let schema = serde_json::to_value(schemars::schema_for!(SharingModel)).expect("serializes");
    assert_eq!(
        schema["anyOf"],
        json!([
            { "type": "string", "enum": SharingModel::DECLARED },
            { "type": "string", "pattern": "\\S" },
        ]),
        "{schema}"
    );
}
