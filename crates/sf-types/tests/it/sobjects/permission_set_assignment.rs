//! The generated record `sobjects::permission_set_assignment`, behind
//! `sobject-permission-set-assignment`: the shape every generated record module has.

use busbar_sf_types::record_id::RecordId;
use busbar_sf_types::sobjects::permission_set_assignment::{
    NewPermissionSetAssignment, PermissionSetAssignment, PermissionSetAssignmentField,
};
use busbar_sf_types::sobjects::{
    FieldType, NewRecord, Record, RecordField, SObjectDescriptor, SObjectFieldDescriptor,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

type Field = PermissionSetAssignmentField;

/// The record's descriptor, read through [`Record`] so the static's name does not matter.
const PERMISSION_SET_ASSIGNMENT_DESCRIPTOR: &SObjectDescriptor =
    <PermissionSetAssignment as Record>::DESCRIPTOR;

/// A synthetic value of a field of type `field_type`, as a REST reply writes it.
fn sample(field: &SObjectFieldDescriptor) -> Value {
    match &field.field_type {
        FieldType::Id | FieldType::Reference => json!("000000000000001"),
        FieldType::DateTime => json!("2024-05-01T12:34:56.000+0000"),
        FieldType::Boolean => json!(true),
        other => panic!("{}: no sample of {other:?}", field.api_name),
    }
}

/// A reply that holds every field of the object.
fn full_reply() -> Value {
    let mut reply = Map::new();
    reply.insert(
        "attributes".to_owned(),
        json!({"type": "PermissionSetAssignment"}),
    );
    for field in PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields {
        reply.insert(field.api_name.to_owned(), sample(field));
    }
    Value::Object(reply)
}

fn api_names() -> BTreeSet<&'static str> {
    Field::ALL.iter().map(|field| field.api_name()).collect()
}

fn keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .map(|object| object.keys().cloned().collect())
        .unwrap_or_default()
}

#[test]
fn the_field_enum_lists_the_descriptor_fields_in_order_and_each_names_its_own_facts() {
    assert_eq!(
        Field::ALL.len(),
        PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields.len()
    );
    for (field, descriptor) in Field::ALL
        .iter()
        .zip(PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields)
    {
        assert!(std::ptr::eq(field.descriptor(), descriptor), "{field:?}");
        assert_eq!(field.api_name(), descriptor.api_name);
        assert_eq!(
            serde_json::to_value(field).expect("serializes"),
            json!(descriptor.api_name)
        );
        let read: Field = serde_json::from_value(json!(descriptor.api_name)).expect("reads");
        assert_eq!(read, *field);
    }
    assert_eq!(PermissionSetAssignment::FIELDS, Field::ALL);
    assert!(std::ptr::eq(
        PermissionSetAssignment::DESCRIPTOR,
        <NewPermissionSetAssignment as NewRecord>::Record::DESCRIPTOR
    ));
}

#[test]
fn every_field_is_a_struct_field_named_by_its_api_name_and_no_other_is() {
    let record: PermissionSetAssignment =
        serde_json::from_value(full_reply()).expect("a full reply reads");
    let written = serde_json::to_value(&record).expect("writes");
    let expected: BTreeSet<String> = api_names().into_iter().map(str::to_owned).collect();
    assert_eq!(keys(&written), expected);
    assert_eq!(
        serde_json::to_value(PermissionSetAssignment::default()).expect("writes"),
        json!({})
    );
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_has_one_optional_property_per_field_and_no_other() {
    let schema =
        serde_json::to_value(schemars::schema_for!(PermissionSetAssignment)).expect("serializes");
    let properties = keys(&schema["properties"]);
    let expected: BTreeSet<String> = api_names().into_iter().map(str::to_owned).collect();
    assert_eq!(properties, expected);
    assert!(
        schema["required"].as_array().is_none_or(Vec::is_empty),
        "{schema}"
    );
    for field in PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields {
        if field.field_type == FieldType::DateTime {
            // The property, or a definition it refers to, is a string with the pattern of
            // `DateTime`.
            let property = &schema["properties"][field.api_name];
            let mut pending = vec![property];
            let mut found = false;
            while let Some(next) = pending.pop() {
                found |= next["pattern"] == busbar_sf_types::sobjects::DATE_TIME_PATTERN;
                if let Some(reference) = next["$ref"].as_str() {
                    let pointer = reference.trim_start_matches('#');
                    pending.extend(schema.pointer(pointer));
                }
                for branch in ["anyOf", "oneOf", "allOf"] {
                    pending.extend(next[branch].as_array().into_iter().flatten());
                }
            }
            assert!(found, "{}: {property}", field.api_name);
        }
    }
}

#[test]
fn every_id_and_reference_field_holds_a_record_id() {
    for field in PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields {
        if !matches!(field.field_type, FieldType::Id | FieldType::Reference) {
            continue;
        }
        let mut reply = full_reply();
        reply[field.api_name] = json!("not an id");
        assert!(
            serde_json::from_value::<PermissionSetAssignment>(reply).is_err(),
            "{} read text that is not a record ID",
            field.api_name
        );
        let mut reply = full_reply();
        reply[field.api_name] = json!("000000000000001");
        let record: PermissionSetAssignment = serde_json::from_value(reply).expect("reads");
        let written = serde_json::to_value(&record).expect("writes");
        assert_eq!(
            written[field.api_name], "000000000000001AAA",
            "{}",
            field.api_name
        );
    }
}

#[test]
fn a_reply_with_unknown_members_or_only_some_fields_reads() {
    let mut reply = full_reply();
    reply["SomeFieldOfANewerRelease"] = json!({"nested": [1, 2]});
    reply["Assignee"] = json!({"attributes": {"type": "User"}, "Id": "005000000000001AAA"});
    assert!(serde_json::from_value::<PermissionSetAssignment>(reply).is_ok());
    let partial: PermissionSetAssignment =
        serde_json::from_value(json!({"IsActive": true})).expect("reads");
    assert_eq!(partial.is_active, Some(true));
    assert_eq!(partial.id, None);
    let nulls: PermissionSetAssignment =
        serde_json::from_value(json!({"ExpirationDate": null, "PermissionSetGroupId": null}))
            .expect("a null reads as None");
    assert_eq!(nulls, PermissionSetAssignment::default());
}

#[test]
fn the_documented_facts_of_permission_set_assignment_hold() {
    let d = PERMISSION_SET_ASSIGNMENT_DESCRIPTOR;
    assert_eq!(d.api_name, "PermissionSetAssignment");
    assert_eq!(d.rust_name, "PermissionSetAssignment");
    assert_eq!(d.module, "sobjects::permission_set_assignment");
    assert_eq!(d.feature, "sobject-permission-set-assignment");
    assert_eq!(d.key_prefix.map(|p| p.to_string()).as_deref(), Some("0Pa"));
    let expiration = Field::ExpirationDate.descriptor();
    assert_eq!(expiration.field_type, FieldType::DateTime);
    assert!(expiration.nillable && expiration.createable && expiration.updateable);
    assert!(!expiration.secret);
    let assignee = Field::AssigneeId.descriptor();
    assert_eq!(assignee.reference_to, ["User"]);
    assert_eq!(assignee.relationship_name, Some("Assignee"));
    assert!(!assignee.nillable && assignee.createable && !assignee.defaulted_on_create);
    for field in d.fields {
        assert!(
            !field.secret,
            "{}: PermissionSetAssignment has no secret field",
            field.api_name
        );
        assert_eq!(
            field.reference_to.is_empty(),
            field.field_type != FieldType::Reference,
            "{}",
            field.api_name
        );
    }
}

/// The fields a create must give: createable, not nillable and not defaulted on create.
fn required_on_create() -> BTreeSet<&'static str> {
    PERMISSION_SET_ASSIGNMENT_DESCRIPTOR
        .fields
        .iter()
        .filter(|f| f.createable && !f.nillable && !f.defaulted_on_create)
        .map(|f| f.api_name)
        .collect()
}

#[test]
fn the_new_type_holds_exactly_the_createable_fields_and_requires_the_required_ones() {
    let assignee: RecordId = "005000000000001".parse().expect("an ID");
    let minimal = serde_json::to_value(NewPermissionSetAssignment::new(assignee)).expect("writes");
    let required: BTreeSet<String> = required_on_create()
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(keys(&minimal), required);

    let mut full = NewPermissionSetAssignment::new(assignee);
    full.permission_set_id = Some("0PS000000000001".parse().expect("an ID"));
    full.permission_set_group_id = Some("0PG000000000001".parse().expect("an ID"));
    full.expiration_date = Some("2024-05-01T12:34:56Z".parse().expect("an instant"));
    let written = serde_json::to_value(&full).expect("writes");
    let createable: BTreeSet<String> = PERMISSION_SET_ASSIGNMENT_DESCRIPTOR
        .fields
        .iter()
        .filter(|f| f.createable)
        .map(|f| f.api_name.to_owned())
        .collect();
    assert_eq!(keys(&written), createable);

    // The create body reads back as the record, field for field.
    let record: <NewPermissionSetAssignment as NewRecord>::Record =
        serde_json::from_value(written.clone()).expect("the body reads as a record");
    assert_eq!(serde_json::to_value(&record).expect("writes"), written);
}

#[cfg(feature = "schemars")]
#[test]
fn the_new_type_schema_requires_exactly_the_required_fields() {
    let schema = serde_json::to_value(schemars::schema_for!(NewPermissionSetAssignment))
        .expect("serializes");
    let required: BTreeSet<String> = schema["required"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let expected: BTreeSet<String> = required_on_create()
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(required, expected);
}

static_assertions::assert_impl_all!(
    NewPermissionSetAssignment: serde::Serialize,
    serde::de::DeserializeOwned,
    std::fmt::Debug,
    Clone
);
#[cfg(feature = "schemars")]
static_assertions::assert_impl_all!(NewPermissionSetAssignment: schemars::JsonSchema);

#[test]
fn nothing_is_supplied_at_send_because_the_object_has_no_secret() {
    assert!(<NewPermissionSetAssignment as NewRecord>::SUPPLIED_AT_SEND.is_empty());
    for field in PERMISSION_SET_ASSIGNMENT_DESCRIPTOR.fields {
        assert!(!field.supplied_at_send, "{}", field.api_name);
    }
}

#[test]
fn the_new_type_is_a_full_serde_value() {
    let mut new = NewPermissionSetAssignment::new("005000000000001".parse().expect("an ID"));
    new.expiration_date = Some("2024-05-01T12:34:56.5Z".parse().expect("an instant"));
    let written = serde_json::to_value(&new).expect("writes");
    assert_eq!(written["ExpirationDate"], "2024-05-01T12:34:56.500Z");
    let read: NewPermissionSetAssignment = serde_json::from_value(written).expect("reads");
    assert_eq!(read, new);
}
