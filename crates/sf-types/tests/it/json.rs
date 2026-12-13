//! Harness: JSON round trips through a generated type.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

/// `value` with every member whose value is an empty array removed, recursively.
///
/// A generated struct serializes a required list it was not given as `[]`; the documents never
/// contain an empty list, so removing them is the only difference a faithful round trip makes.
pub fn without_empty_lists(value: Value) -> Value {
    match value {
        Value::Object(members) => Value::Object(
            members
                .into_iter()
                .filter(|(_, v)| v.as_array().is_none_or(|a| !a.is_empty()))
                .map(|(k, v)| (k, without_empty_lists(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(without_empty_lists).collect()),
        other => other,
    }
}

/// Deserializes `document` into `T`, asserts it serializes back to `document`, and returns it.
pub fn round_trip<T: Serialize + DeserializeOwned>(document: &Value) -> T {
    let typed: T = serde_json::from_value(document.clone())
        .unwrap_or_else(|e| panic!("deserializing {document}: {e}"));
    let back = serde_json::to_value(&typed).expect("a generated type serializes");
    assert_eq!(without_empty_lists(back), *document);
    typed
}
