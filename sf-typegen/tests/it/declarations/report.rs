//! [`UnresolvedField`]: every field generated as `serde_json::Value` is reported, with its
//! [`UnresolvedReason`]; a field that gets a Rust type is not.

use crate::generated::{generate, generate_error, opt, rust_field_name, ty, Generated, Shape};
use sf_typegen::declarations::{GenerationError, TypeKind, UnresolvedField, UnresolvedReason};
use std::collections::BTreeSet;

/// The report rows for `owner.field`.
fn reported(generated: &Generated, owner: &str, field: &str) -> Vec<UnresolvedField> {
    generated
        .generation
        .unresolved
        .iter()
        .filter(|u| u.owner == owner && u.field == field)
        .cloned()
        .collect()
}

/// Asserts that `FlowHolder.{field}` of fixture `case` is `serde_json::Value` and is reported
/// once, with `type_name` and `reason`.
fn assert_value_and_reported(case: &str, field: &str, type_name: &str, reason: UnresolvedReason) {
    let generated = generate(case);
    assert_eq!(generated.shape("FlowHolder", field), Shape::Value);
    assert_eq!(
        reported(&generated, "FlowHolder", field),
        [UnresolvedField {
            owner: "FlowHolder".to_owned(),
            field: field.to_owned(),
            type_name: type_name.to_owned(),
            reason,
        }]
    );
}

/// Whether a shape is or wraps `serde_json::Value`.
fn contains_value(shape: &Shape) -> bool {
    match shape {
        Shape::Value => true,
        Shape::Option(i) | Shape::Vec(i) | Shape::Map(i) | Shape::Boxed(i) => contains_value(i),
        _ => false,
    }
}

/// The (owner, Rust field) pairs of every generated field that is or wraps `Value`.
fn value_fields(generated: &Generated) -> BTreeSet<(String, String)> {
    generated
        .all_fields()
        .into_iter()
        .filter(|(_, _, _, shape)| contains_value(shape))
        .map(|(_, owner, field, _)| (owner, field))
        .collect()
}

#[test]
fn undeclared_type_stays_value_and_is_reported_as_not_declared() {
    assert_value_and_reported(
        "undeclared_reference",
        "ghost",
        "FlowGhost",
        UnresolvedReason::NotDeclared,
    );
}

#[test]
fn type_imported_from_a_package_outside_the_sources_is_reported_as_not_declared() {
    assert_value_and_reported(
        "undeclared_reference",
        "connection",
        "Connection",
        UnresolvedReason::NotDeclared,
    );
}

#[test]
fn any_stays_value_and_is_reported_as_any() {
    assert_value_and_reported("untyped_members", "payload", "any", UnresolvedReason::Any);
}

#[test]
fn unknown_stays_value_and_is_reported_as_unknown() {
    assert_value_and_reported(
        "untyped_members",
        "detail",
        "unknown",
        UnresolvedReason::Unknown,
    );
}

#[test]
fn object_stays_value_and_is_reported_as_object() {
    assert_value_and_reported("untyped_members", "bag", "object", UnresolvedReason::Object);
}

#[test]
fn union_of_a_string_and_a_number_stays_value_and_is_reported_as_union() {
    assert_value_and_reported(
        "untyped_members",
        "either",
        "string | number",
        UnresolvedReason::Union,
    );
}

#[test]
fn tuple_stays_value_and_is_reported_as_tuple() {
    assert_value_and_reported(
        "untyped_members",
        "pair",
        "[string, number]",
        UnresolvedReason::Tuple,
    );
}

#[test]
fn partial_stays_value_and_is_reported_as_generic() {
    assert_value_and_reported(
        "untyped_members",
        "partial",
        "Partial<FlowHolder>",
        UnresolvedReason::Generic,
    );
}

#[test]
fn function_type_stays_value_and_is_reported_as_function() {
    assert_value_and_reported(
        "untyped_members",
        "callback",
        "() => void",
        UnresolvedReason::Function,
    );
}

#[test]
fn number_literal_stays_value_and_is_reported_as_other_expression() {
    assert_value_and_reported(
        "untyped_members",
        "literal",
        "42",
        UnresolvedReason::OtherExpression,
    );
}

#[test]
fn every_value_field_is_in_the_report_and_every_reported_field_is_value() {
    for case in ["undeclared_reference", "untyped_members", "listed_files"] {
        let generated = generate(case);
        let reported: BTreeSet<(String, String)> = generated
            .generation
            .unresolved
            .iter()
            .map(|u| (u.owner.clone(), rust_field_name(&u.field)))
            .collect();
        assert_eq!(value_fields(&generated), reported, "fixture {case}");
    }
}

#[test]
fn report_is_ordered_by_owner_and_field() {
    let generated = generate("untyped_members");
    let rows = &generated.generation.unresolved;
    let mut sorted = rows.clone();
    sorted.sort_by(|a, b| (&a.owner, &a.field).cmp(&(&b.owner, &b.field)));
    assert_eq!(rows, &sorted);
}

#[test]
fn date_field_is_a_date_or_timestamp() {
    let generated = generate("dates");
    assert_eq!(
        generated.shape("FlowSchedule", "end_date"),
        Shape::DateOrTimestamp
    );
    assert_eq!(
        generated.shape("FlowSchedule", "start_date"),
        opt(Shape::DateOrTimestamp)
    );
}

#[test]
fn date_field_is_not_reported() {
    let generated = generate("dates");
    assert_eq!(generated.generation.unresolved, []);
    assert!(value_fields(&generated).is_empty());
}

#[test]
fn inline_object_type_generates_a_struct_named_for_its_owner_and_field() {
    let generated = generate("inline_object");
    assert_eq!(
        generated.shape("FlowHolder", "settings"),
        ty("crate::metadata::flows::FlowHolderSettings")
    );
    assert_eq!(generated.field_names("FlowHolderSettings"), ["enabled"]);
    assert_eq!(
        generated.shape("FlowHolderSettings", "enabled"),
        Shape::Primitive("bool".to_owned())
    );
}

#[test]
fn inline_object_struct_is_in_its_owners_module() {
    let generated = generate("inline_object");
    assert_eq!(
        generated.struct_named("FlowHolderSettings").0,
        generated.struct_named("FlowHolder").0
    );
}

#[test]
fn inline_object_type_is_not_reported() {
    let generated = generate("inline_object");
    assert_eq!(generated.generation.unresolved, []);
}

#[test]
fn inline_object_struct_is_a_nested_value_without_a_salesforce_name() {
    let generated = generate("inline_object");
    let descriptor = generated.descriptor("FlowHolderSettings");
    assert_eq!(descriptor.salesforce_name, None);
    assert_eq!(descriptor.kind, TypeKind::NestedValue);
    assert_eq!(descriptor.module, "metadata::flows");
}

#[test]
fn inline_object_whose_struct_name_is_declared_is_an_inline_object_name_taken_error() {
    let error = generate_error("inline_object_name_taken");
    assert!(
        matches!(
            &error,
            GenerationError::InlineObjectNameTaken { owner, field, name }
                if owner == "FlowHolder" && field == "settings" && name == "FlowHolderSettings"
        ),
        "got {error}"
    );
}
