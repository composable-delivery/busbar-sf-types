//! The generated `Deserialize` implementation of a struct reads JSON as it reads XML: a key
//! that no field declares is refused, a field that is not a list and comes up twice is
//! refused, and the items of a list are those of every occurrence of its key, in order.

use busbar_sf_types::metadata::permissions::PermissionSet;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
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
fn a_key_that_no_field_declares_is_refused() {
    let error = serde_json::from_value::<PermissionSet>(json!({
        "label": "L",
        "noSuchField": {"nested": [1, 2, {"deeper": null}]},
    }))
    .expect_err("an undeclared key");
    assert!(
        error.to_string().contains("unknown field `noSuchField`"),
        "{error}"
    );
}

/// `PermissionSetFieldPermissions` has no list or map field.
#[test]
fn a_key_that_no_field_declares_is_refused_in_a_struct_without_a_list() {
    let error = serde_json::from_value::<PermissionSet>(json!({
        "label": "L",
        "fieldPermissions": [{"field": "Account.A", "noSuchField": true}],
    }))
    .expect_err("an undeclared key in an item");
    assert!(
        error.to_string().contains("unknown field `noSuchField`"),
        "{error}"
    );
}

#[test]
fn an_attribute_that_no_field_declares_is_refused() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<PermissionSet xmlns="http://soap.sforce.com/2006/04/metadata">
    <fieldPermissions noSuchAttribute="1">
        <editable>false</editable>
        <field>Account.A</field>
        <readable>true</readable>
    </fieldPermissions>
    <label>L</label>
</PermissionSet>"#;
    let error = PermissionSet::from_metadata_xml(xml).expect_err("an undeclared attribute");
    let XmlError::Undeclared(found) = &error else {
        panic!("{error:?}");
    };
    let paths: Vec<&str> = found.iter().map(|attribute| attribute.path()).collect();
    assert_eq!(paths, ["PermissionSet/fieldPermissions/@noSuchAttribute"]);
}

/// An element that holds a scalar declares no attribute.
#[test]
fn an_attribute_of_an_element_that_holds_text_is_refused() {
    let xml = r#"<PermissionSet xmlns="http://soap.sforce.com/2006/04/metadata">
    <label lang="en">L</label>
</PermissionSet>"#;
    let error = PermissionSet::from_metadata_xml(xml).expect_err("an undeclared attribute");
    let XmlError::Undeclared(found) = &error else {
        panic!("{error:?}");
    };
    let paths: Vec<&str> = found.iter().map(|attribute| attribute.path()).collect();
    assert_eq!(paths, ["PermissionSet/label/@lang"]);
}

/// Text between the child elements of a struct is no field of it.
#[test]
fn text_between_the_elements_of_a_struct_is_refused() {
    let xml = r#"<PermissionSet xmlns="http://soap.sforce.com/2006/04/metadata">
    stray text
    <label>L</label>
</PermissionSet>"#;
    let error = PermissionSet::from_metadata_xml(xml).expect_err("text that no field holds");
    assert!(matches!(error, XmlError::Deserialize(_)), "{error:?}");
}

/// The key the XML reader gives for `xsi:nil` is accepted only in a read of a checked XML
/// document: in JSON it is a key that no field declares.
#[test]
fn the_key_of_an_xml_markup_attribute_is_refused_in_json() {
    for key in ["@nil", "@type", "@xmlns", "@xmlns:xsi"] {
        let error = serde_json::from_value::<PermissionSet>(json!({"label": "L", key: "true"}))
            .expect_err("an undeclared key");
        assert!(
            error
                .to_string()
                .contains(&format!("unknown field `{key}`")),
            "{error}"
        );
    }
}

/// A namespace declaration and an attribute of the XML Schema instance namespace are markup
/// of the document, which a struct that does not declare them reads past.
#[test]
fn a_namespace_declaration_and_an_xsi_attribute_are_read_past() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<PermissionSet xmlns="http://soap.sforce.com/2006/04/metadata" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://soap.sforce.com/2006/04/metadata metadata.xsd">
    <fieldPermissions xmlns:other="urn:other">
        <editable>false</editable>
        <field>Account.A</field>
        <readable>true</readable>
    </fieldPermissions>
    <label>L</label>
</PermissionSet>"#;
    let set = PermissionSet::from_metadata_xml(xml).expect("markup attributes are no data");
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
