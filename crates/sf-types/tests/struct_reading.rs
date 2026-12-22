//! The generated `Deserialize` implementation of a struct reads JSON as it reads XML: a key
//! that no field declares is dropped, a field that is not a list and comes up twice is refused,
//! and the items of a list are those of every occurrence of its key, in order.

use busbar_sf_types::metadata::permissions::PermissionSet;
use serde_json::json;

fn fields(set: &PermissionSet) -> Vec<&str> {
    set.field_permissions
        .iter()
        .map(|permission| permission.field.as_str())
        .collect()
}

#[test]
fn a_list_is_a_json_array() {
    let set: PermissionSet = serde_json::from_value(json!({
        "label": "L",
        "fieldPermissions": [{"field": "Account.A"}, {"field": "Account.B"}],
    }))
    .expect("a valid object");
    assert_eq!(set.label, "L");
    assert_eq!(fields(&set), ["Account.A", "Account.B"]);
}

#[test]
fn a_list_key_that_comes_up_twice_appends_in_order() {
    let text = r#"{
        "fieldPermissions": [{"field": "Account.A"}],
        "label": "L",
        "fieldPermissions": [{"field": "Account.B"}, {"field": "Account.C"}]
    }"#;
    let set: PermissionSet = serde_json::from_str(text).expect("a valid object");
    assert_eq!(fields(&set), ["Account.A", "Account.B", "Account.C"]);
}

#[test]
fn a_key_that_no_field_declares_is_dropped() {
    let set: PermissionSet = serde_json::from_value(json!({
        "label": "L",
        "noSuchField": {"nested": [1, 2, {"deeper": null}]},
        "fieldPermissions": [{"field": "Account.A", "noSuchField": true}],
    }))
    .expect("undeclared keys are not an error");
    assert_eq!(set.label, "L");
    assert_eq!(fields(&set), ["Account.A"]);
}

#[test]
fn a_field_that_is_not_a_list_and_comes_up_twice_is_refused() {
    let error = serde_json::from_str::<PermissionSet>(r#"{"label": "One", "label": "Two"}"#)
        .expect_err("a repeated label");
    assert!(
        error.to_string().contains("duplicate field `label`"),
        "{error}"
    );
}

#[test]
fn a_struct_is_not_read_from_a_sequence() {
    let error = serde_json::from_value::<PermissionSet>(json!(["L"]))
        .expect_err("a sequence is not a struct");
    assert!(
        error.to_string().contains("struct PermissionSet"),
        "{error}"
    );
}
