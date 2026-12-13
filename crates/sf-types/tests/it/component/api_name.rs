//! [`MetadataType::api_name`] of a metadata component is the full name of its document.

use crate::documents;
use busbar_sf_types::component::MetadataType;
use busbar_sf_types::CustomObject;
use busbar_sf_types::Flow;
use busbar_sf_types::{ApexClass, ApexTrigger};
use busbar_sf_types::{PermissionSet, Profile};
use serde_json::{json, Value};

fn assert_api_name_is_full_name<T: MetadataType>(document: &Value) {
    let typed: T = serde_json::from_value(document.clone()).expect("the document deserializes");
    assert_eq!(typed.api_name(), Some(documents::full_name(document)));
}

#[test]
fn api_name_of_a_component_with_a_full_name_is_some_full_name() {
    let trigger: ApexTrigger = serde_json::from_value(json!({
        "fullName": "OrderTrigger",
        "apiVersion": "62.0",
        "status": "Active"
    }))
    .expect("the document deserializes");
    assert_eq!(trigger.api_name(), Some("OrderTrigger"));
}

#[test]
fn api_name_of_a_component_without_a_full_name_is_none() {
    assert_eq!(ApexTrigger::default().api_name(), None);
}

#[test]
fn custom_object_api_name_is_its_full_name() {
    assert_api_name_is_full_name::<CustomObject>(&documents::custom_object());
}

#[test]
fn permission_set_api_name_is_its_full_name() {
    assert_api_name_is_full_name::<PermissionSet>(&documents::permission_set());
}

#[test]
fn flow_api_name_is_its_full_name() {
    assert_api_name_is_full_name::<Flow>(&documents::flow());
}

#[test]
fn profile_api_name_is_its_full_name() {
    assert_api_name_is_full_name::<Profile>(&documents::profile());
}

#[test]
fn apex_class_api_name_is_its_full_name() {
    assert_api_name_is_full_name::<ApexClass>(&documents::apex_class());
}
