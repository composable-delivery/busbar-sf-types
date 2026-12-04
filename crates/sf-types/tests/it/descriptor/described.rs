//! [`Described::DESCRIPTOR`] of a generated type describes that type: its names, and fields
//! whose wire names, presence, multiplicity and targets agree with what serde writes.

use super::path_of;
use crate::documents;
use busbar_sf_types::descriptor::{
    catalog, Described, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
};
use busbar_sf_types::Flow;
use busbar_sf_types::{ApexClass, ApexTrigger};
use busbar_sf_types::{CustomField, CustomObject};
use busbar_sf_types::{PermissionSet, Profile};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// The object `T` serializes `document` back to, after reading it.
fn written<T: Serialize + DeserializeOwned>(document: &Value) -> Map<String, Value> {
    let typed: T = serde_json::from_value(document.clone()).expect("the document deserializes");
    match serde_json::to_value(&typed).expect("the value serializes") {
        Value::Object(object) => object,
        other => panic!("{other} is not an object"),
    }
}

/// Asserts that every key serde writes for `T` is a field's wire name, that every required
/// field is written, and that each written value has the field's multiplicity and target.
fn assert_fields_agree_with_serde<T: Described + Serialize + DeserializeOwned>(document: &Value) {
    let descriptor = T::DESCRIPTOR;
    let object = written::<T>(document);
    let wire_names: BTreeSet<&str> = descriptor.fields().iter().map(|f| f.wire_name()).collect();
    let keys: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    assert!(
        keys.is_subset(&wire_names),
        "{} writes {:?}, not fields",
        path_of(descriptor),
        keys.difference(&wire_names).collect::<Vec<_>>()
    );
    for field in descriptor.fields() {
        let at = format!("{}.{}", path_of(descriptor), field.wire_name());
        let Some(value) = object.get(field.wire_name()) else {
            assert_eq!(
                field.presence(),
                Presence::Optional,
                "{at} is required but not written"
            );
            continue;
        };
        let items: Vec<&Value> = match field.multiplicity() {
            Multiplicity::One => vec![value],
            Multiplicity::List => value
                .as_array()
                .unwrap_or_else(|| panic!("{at}: {value}"))
                .iter()
                .collect(),
            Multiplicity::Map => value
                .as_object()
                .unwrap_or_else(|| panic!("{at}: {value}"))
                .values()
                .collect(),
        };
        for item in items {
            let agrees = match field.target() {
                FieldTarget::Scalar(
                    ScalarKind::String | ScalarKind::DateOrTimestamp | ScalarKind::Decimal,
                ) => item.is_string(),
                FieldTarget::Scalar(ScalarKind::Boolean) => item.is_boolean(),
                FieldTarget::Scalar(ScalarKind::Number | ScalarKind::Int | ScalarKind::Long) => {
                    item.is_number()
                }
                FieldTarget::Scalar(other) => {
                    panic!("{at}: the scalar kind {other:?} is new and needs a case here")
                }
                FieldTarget::Type(target) => {
                    // A type with fields is written as an object; one without (an enum) is not.
                    let has_fields = !target.get().fields().is_empty();
                    if has_fields {
                        item.is_object()
                    } else {
                        !item.is_object()
                    }
                }
                FieldTarget::Untyped => true,
            };
            assert!(agrees, "{at}: {item} is not a {:?}", field.target());
        }
    }
}

/// Asserts that a `T::default()` writes exactly its required fields.
fn assert_default_writes_the_required_fields<T: Described + Serialize + Default>() {
    let descriptor = T::DESCRIPTOR;
    let Value::Object(object) = serde_json::to_value(T::default()).expect("serializes") else {
        panic!("{} is not written as an object", path_of(descriptor));
    };
    let keys: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let required: BTreeSet<&str> = descriptor
        .fields()
        .iter()
        .filter(|f| f.presence() == Presence::Required)
        .map(|f| f.wire_name())
        .collect();
    assert_eq!(keys, required, "{}", path_of(descriptor));
}

/// Asserts that `T::DESCRIPTOR` names `T` and is the catalog's entry for it.
fn assert_describes_itself<T: Described>(rust_name: &str, module: &str) {
    let descriptor: &'static TypeDescriptor = T::DESCRIPTOR;
    assert_eq!(descriptor.rust_name(), rust_name);
    assert_eq!(descriptor.salesforce_name(), Some(rust_name));
    assert_eq!(descriptor.module(), module);
    assert!(
        catalog()
            .types()
            .iter()
            .any(|t| std::ptr::eq(*t, descriptor)),
        "{rust_name}'s descriptor is not the catalog's"
    );
}

#[test]
fn descriptor_of_each_type_names_itself() {
    assert_describes_itself::<ApexTrigger>("ApexTrigger", "metadata::apex");
    assert_describes_itself::<ApexClass>("ApexClass", "metadata::apex");
    assert_describes_itself::<CustomObject>("CustomObject", "metadata::objects");
    assert_describes_itself::<CustomField>("CustomField", "metadata::objects");
    assert_describes_itself::<Flow>("Flow", "metadata::flows");
    assert_describes_itself::<PermissionSet>("PermissionSet", "metadata::permissions");
    assert_describes_itself::<Profile>("Profile", "metadata::permissions");
}

#[test]
fn wire_names_presence_and_multiplicity_agree_with_what_serde_writes() {
    assert_fields_agree_with_serde::<CustomObject>(&documents::custom_object());
    assert_fields_agree_with_serde::<PermissionSet>(&documents::permission_set());
    assert_fields_agree_with_serde::<Flow>(&documents::flow());
    assert_fields_agree_with_serde::<Profile>(&documents::profile());
    assert_fields_agree_with_serde::<ApexClass>(&documents::apex_class());
}

#[test]
fn default_value_writes_exactly_the_required_fields() {
    assert_default_writes_the_required_fields::<ApexTrigger>();
    assert_default_writes_the_required_fields::<ApexClass>();
    assert_default_writes_the_required_fields::<CustomObject>();
    assert_default_writes_the_required_fields::<Flow>();
}

#[test]
fn field_type_ref_resolves_to_the_descriptor_of_the_fields_type() {
    let fields = CustomObject::DESCRIPTOR
        .field("fields")
        .expect("CustomObject.fields");
    assert_eq!(fields.multiplicity(), Multiplicity::List);
    assert!(std::ptr::eq(
        fields.target_type().expect("a generated type"),
        CustomField::DESCRIPTOR
    ));
    let status = ApexTrigger::DESCRIPTOR
        .field("status")
        .expect("ApexTrigger.status");
    let status_type = status.target_type().expect("a generated type");
    assert!(std::ptr::eq(
        status_type,
        super::named("ApexCodeUnitStatus")
    ));
    assert_eq!(status_type.rust_name(), "ApexCodeUnitStatus");
}

#[test]
fn component_with_content_extends_metadata_with_content() {
    let with_content = super::named("MetadataWithContent");
    assert!(ApexTrigger::DESCRIPTOR.extends(with_content));
    assert!(ApexClass::DESCRIPTOR.extends(with_content));
    assert!(!CustomObject::DESCRIPTOR.extends(with_content));
    assert!(CustomObject::DESCRIPTOR.extends(super::named("Metadata")));
}
