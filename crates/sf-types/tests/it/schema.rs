//! The JSON Schema of `CustomObject` constrains enum-typed fields to the enum's values.

use busbar_sf_types::schema_registry::schema_for_type;
use serde_json::Value;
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

/// The strings `schema` accepts, or `None` when it accepts any string (or anything at all).
///
/// `null` branches of an `anyOf`/`oneOf` (an `Option`) are ignored.
fn accepted_strings(root: &Value, schema: &Value) -> Option<BTreeSet<String>> {
    let schema = dereference(root, schema);
    if let Some(values) = schema["enum"].as_array() {
        return Some(
            values
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
        );
    }
    if let Some(value) = schema["const"].as_str() {
        return Some(BTreeSet::from([value.to_owned()]));
    }
    let branches = schema["anyOf"]
        .as_array()
        .or_else(|| schema["oneOf"].as_array())?;
    let mut accepted = BTreeSet::new();
    for branch in branches {
        if dereference(root, branch)["type"] == "null" {
            continue;
        }
        accepted.extend(accepted_strings(root, branch)?);
    }
    Some(accepted)
}

fn custom_object_schema() -> Value {
    schema_for_type("CustomObject").expect("CustomObject has a schema")
}

#[test]
fn custom_field_type_schema_accepts_only_field_type_values() {
    let root = custom_object_schema();
    let field = dereference(&root, &root["properties"]["fields"]["items"]);
    let accepted = accepted_strings(&root, &field["properties"]["type"]);
    let accepted = accepted.unwrap_or_else(|| {
        panic!(
            "CustomField.type accepts anything: {}",
            field["properties"]["type"]
        )
    });
    assert!(
        ["Picklist", "Text", "MasterDetail"]
            .iter()
            .all(|v| accepted.contains(*v)),
        "{accepted:?}"
    );
}

#[test]
fn custom_object_sharing_model_schema_accepts_only_sharing_model_values() {
    let root = custom_object_schema();
    let accepted = accepted_strings(&root, &root["properties"]["sharingModel"]);
    let accepted = accepted.unwrap_or_else(|| {
        panic!(
            "CustomObject.sharingModel accepts anything: {}",
            root["properties"]["sharingModel"]
        )
    });
    assert!(
        ["Private", "ReadWrite", "ControlledByParent"]
            .iter()
            .all(|v| accepted.contains(*v)),
        "{accepted:?}"
    );
}
