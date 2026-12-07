//! `CustomMetadataValue.value`, declared `any`, is written as `XsiValue` and read through
//! `crate::xsi_value_reader::some`; the document types that reach it set `XSI_NAMESPACES`;
//! no other field changes.

use crate::generated::{generate, Shape};
use sf_typegen::categories::find_category;
use sf_typegen::declarations::{
    FieldTarget, Multiplicity, Presence, ScalarKind, UnresolvedReason, XSI_VALUE_FIELDS,
};

#[test]
fn the_table_names_the_custom_metadata_value_field() {
    assert_eq!(XSI_VALUE_FIELDS, [("CustomMetadataValue", "value")]);
}

/// The generated crate compiles `xsi_value` with the `custommetadata` feature, so each owner
/// in the table is in that category.
#[test]
fn every_owner_in_the_table_is_in_the_category_that_gates_the_module() {
    for (owner, _) in XSI_VALUE_FIELDS {
        let category = find_category(owner).unwrap_or_else(|| panic!("{owner} has no category"));
        assert_eq!(category.feature, "custommetadata", "{owner}");
    }
}

#[test]
fn a_field_in_the_table_declared_any_is_an_xsi_value() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated.shape("CustomMetadataValue", "value"),
        Shape::Option(Box::new(Shape::XsiValue))
    );
    let field = generated
        .descriptor("CustomMetadataValue")
        .fields
        .iter()
        .find(|f| f.wire_name == "value")
        .expect("the value field");
    assert_eq!(field.presence, Presence::Optional);
    assert_eq!(field.multiplicity, Multiplicity::One);
    assert_eq!(field.target, FieldTarget::Scalar(ScalarKind::XsiValue));
}

#[test]
fn the_field_is_read_so_that_xsi_nil_is_not_none() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated
            .deserialize_with("CustomMetadataValue", "value")
            .as_deref(),
        Some("crate::xsi_value_reader::some")
    );
}

#[test]
fn the_field_is_not_reported_as_untyped() {
    let generated = generate("xsi_values");
    assert!(!generated
        .generation
        .unresolved
        .iter()
        .any(|f| f.owner == "CustomMetadataValue" && f.field == "value"));
}

#[test]
fn another_field_declared_any_of_the_same_type_stays_untyped() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated.shape("CustomMetadataValue", "note"),
        Shape::Option(Box::new(Shape::Value))
    );
    assert!(generated.generation.unresolved.iter().any(|f| {
        f.owner == "CustomMetadataValue" && f.field == "note" && f.reason == UnresolvedReason::Any
    }));
}

#[test]
fn a_field_of_another_type_declared_any_stays_untyped() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated.shape("CustomMetadataLabel", "payload"),
        Shape::Option(Box::new(Shape::Value))
    );
}

#[test]
fn a_field_in_the_table_that_is_not_declared_any_is_not_changed() {
    let generated = generate("xsi_value_not_any");
    assert_eq!(
        generated.shape("CustomMetadataValue", "value"),
        Shape::Option(Box::new(crate::generated::string()))
    );
    assert_eq!(generated.xsi_namespaces("CustomMetadata"), None);
}

#[test]
fn a_document_type_that_holds_a_value_of_the_table_declares_both_namespaces_when_used() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated.xsi_namespaces("CustomMetadata").as_deref(),
        Some("BothWhenUsed")
    );
}

#[test]
fn a_document_type_that_reaches_a_value_through_another_type_declares_both_namespaces_when_used() {
    let generated = generate("xsi_values");
    assert_eq!(
        generated.xsi_namespaces("CustomMetadataBundle").as_deref(),
        Some("BothWhenUsed")
    );
}

#[test]
fn a_document_type_that_cannot_hold_a_value_does_not_declare_them() {
    let generated = generate("xsi_values");
    assert_eq!(generated.xsi_namespaces("CustomMetadataLabel"), None);
}
