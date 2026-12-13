//! The `const` builders of [`SObjectDescriptor`], [`SObjectFieldDescriptor`] and
//! [`ChildRelationship`]: `new` takes the facts every item has, every other fact starts
//! empty, and each has one `with_<fact>`.

use busbar_sf_types::record_id::KeyPrefix;
use busbar_sf_types::sobjects::{
    ChildRelationship, FieldType, SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use serde_json::{json, Map, Value};

/// The members of `value`'s JSON form that are not empty (`false`, `0`, `null`, `[]`).
fn set_members(value: &impl serde::Serialize) -> Map<String, Value> {
    let Value::Object(members) = serde_json::to_value(value).expect("serializes") else {
        panic!("not an object");
    };
    members
        .into_iter()
        .filter(|(_, v)| {
            !matches!(v, Value::Null | Value::Bool(false)) && *v != json!(0) && *v != json!([])
        })
        .collect()
}

const NAME: SObjectFieldDescriptor =
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string");

#[test]
fn new_sets_only_its_arguments_and_every_other_fact_starts_empty() {
    // The four arguments are the only facts set.
    assert_eq!(set_members(&NAME).len(), 4, "{:?}", set_members(&NAME));
    assert_eq!(
        (
            NAME.api_name,
            NAME.rust_name,
            NAME.field_type,
            NAME.soap_type
        ),
        ("Name", "name", FieldType::String, "xsd:string")
    );
    const CHILD: ChildRelationship =
        ChildRelationship::new("Assignments", "PermissionSetAssignment", "AssigneeId");
    assert_eq!(set_members(&CHILD).len(), 3, "{:?}", set_members(&CHILD));
    let child = std::hint::black_box(CHILD);
    assert!(!child.cascade_delete && !child.restricted_delete);
    const OBJECT: SObjectDescriptor = SObjectDescriptor::new(
        "Widget",
        "Widget",
        "sobjects::widget",
        "sobject-widget",
        SObjectApi::Rest,
    );
    assert_eq!(set_members(&OBJECT).len(), 5, "{:?}", set_members(&OBJECT));
    assert!(OBJECT.fields.is_empty() && OBJECT.child_relationships.is_empty());
    assert_eq!(OBJECT.key_prefix, None);
}

#[test]
fn each_with_sets_its_one_fact() {
    const TARGETS: &[&str] = &["User", "Group"];
    const VALUES: &[&str] = &["New", "Active"];
    let field = NAME
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_unique(true)
        .with_external_id(true)
        .with_id_lookup(true)
        .with_calculated(true)
        .with_encrypted(true)
        .with_length(80)
        .with_byte_length(240)
        .with_precision(18)
        .with_scale(2)
        .with_digits(9)
        .with_reference_to(TARGETS)
        .with_relationship_name("Owner")
        .with_polymorphic_foreign_key(true)
        .with_cascade_delete(true)
        .with_restricted_delete(true)
        .with_compound_field_name("Address")
        .with_restricted_picklist(true)
        .with_picklist_values(VALUES);
    assert_eq!(field.extra_type_info, Some("plaintextarea"));
    assert!(field.nillable && field.updateable && field.defaulted_on_create);
    assert!(field.filterable && field.sortable && field.groupable && field.unique);
    assert!(field.external_id && field.id_lookup && field.calculated && field.encrypted);
    assert_eq!(
        (
            field.length,
            field.byte_length,
            field.precision,
            field.scale,
            field.digits
        ),
        (80, 240, 18, 2, 9)
    );
    assert_eq!(field.reference_to, TARGETS);
    assert_eq!(field.relationship_name, Some("Owner"));
    assert!(field.polymorphic_foreign_key && field.cascade_delete && field.restricted_delete);
    assert_eq!(field.compound_field_name, Some("Address"));
    assert!(field.restricted_picklist);
    assert_eq!(field.picklist_values, VALUES);
    assert!(!field.createable && !field.secret && !field.supplied_at_send);

    const FIELDS: &[SObjectFieldDescriptor] = &[NAME];
    const CHILDREN: &[ChildRelationship] = &[ChildRelationship::new("Users", "User", "OrgId")
        .with_cascade_delete(true)
        .with_restricted_delete(true)];
    let object = SObjectDescriptor::new(
        "Widget",
        "Widget",
        "sobjects::widget",
        "sobject-widget",
        SObjectApi::Tooling,
    )
    .with_key_prefix(KeyPrefix::from_static("a00"))
    .with_createable(true)
    .with_updateable(true)
    .with_deletable(true)
    .with_queryable(true)
    .with_retrieveable(true)
    .with_searchable(true)
    .with_triggerable(true)
    .with_undeletable(true)
    .with_replicateable(true)
    .with_associate_entity_type("History")
    .with_associate_parent_entity("Thing")
    .with_fields(FIELDS)
    .with_child_relationships(CHILDREN);
    assert_eq!(object.api, SObjectApi::Tooling);
    assert_eq!(object.key_prefix, Some(KeyPrefix::from_static("a00")));
    assert!(object.createable && object.updateable && object.deletable && object.queryable);
    assert!(object.retrieveable && object.searchable && object.triggerable);
    assert!(object.undeletable && object.replicateable);
    assert_eq!(object.associate_entity_type, Some("History"));
    assert_eq!(object.associate_parent_entity, Some("Thing"));
    assert_eq!(object.fields, FIELDS);
    assert!(CHILDREN[0].cascade_delete && CHILDREN[0].restricted_delete);
    assert_eq!(object.child_relationships, CHILDREN);
}

#[test]
fn supplied_at_send_is_secret_and_createable_whichever_is_set_last() {
    for secret in [false, true] {
        for createable in [false, true] {
            let expected = secret && createable;
            let secret_last = NAME.with_createable(createable).with_secret(secret);
            let createable_last = NAME.with_secret(secret).with_createable(createable);
            for field in [secret_last, createable_last] {
                assert_eq!(field.secret, secret);
                assert_eq!(field.createable, createable);
                assert_eq!(field.supplied_at_send, expected, "{field:?}");
            }
        }
    }
    // Setting one back clears it.
    let field = NAME
        .with_secret(true)
        .with_createable(true)
        .with_secret(false);
    assert!(!field.supplied_at_send);
    let field = NAME
        .with_secret(true)
        .with_createable(true)
        .with_createable(false);
    assert!(!field.supplied_at_send);
}

#[test]
fn the_builders_are_const() {
    static FIELDS: [SObjectFieldDescriptor; 1] = [SObjectFieldDescriptor::new(
        "Password",
        "password",
        FieldType::EncryptedString,
        "xsd:string",
    )
    .with_secret(true)
    .with_createable(true)];
    static OBJECT: SObjectDescriptor = SObjectDescriptor::new(
        "Widget",
        "Widget",
        "sobjects::widget",
        "sobject-widget",
        SObjectApi::Rest,
    )
    .with_fields(&FIELDS);
    assert!(OBJECT.fields[0].supplied_at_send);
}
