//! [`WithContent`] on the components whose base chain reaches `MetadataWithContent`.

use busbar_sf_types::component::{MetadataType, WithContent};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::CustomObject;
use busbar_sf_types::Flow;
use busbar_sf_types::{ApexClass, ApexEmailNotifications, ApexTrigger};
use busbar_sf_types::{PermissionSet, Profile};
use serde_json::json;
use static_assertions::assert_impl_all;

assert_impl_all!(ApexTrigger: Described, MetadataType, WithContent);
assert_impl_all!(ApexClass: Described, MetadataType, WithContent);
assert_impl_all!(ApexEmailNotifications: Described, MetadataType);
assert_impl_all!(CustomObject: Described, MetadataType);
assert_impl_all!(Flow: Described, MetadataType);
assert_impl_all!(PermissionSet: Described, MetadataType);
assert_impl_all!(Profile: Described, MetadataType);

#[test]
fn content_is_the_documents_content() {
    let trigger: ApexTrigger = serde_json::from_value(json!({
        "fullName": "OrderTrigger",
        "content": "dHJpZ2dlciBPcmRlclRyaWdnZXIgb24gT3JkZXIgKGJlZm9yZSBpbnNlcnQpIHt9",
        "apiVersion": "62.0",
        "status": "Active"
    }))
    .expect("the document deserializes");
    assert_eq!(
        trigger.content(),
        Some("dHJpZ2dlciBPcmRlclRyaWdnZXIgb24gT3JkZXIgKGJlZm9yZSBpbnNlcnQpIHt9")
    );
}

#[test]
fn content_is_none_when_the_document_has_none() {
    assert_eq!(ApexTrigger::default().content(), None);
}

#[test]
fn metadata_type_name_is_the_salesforce_name() {
    assert_eq!(ApexTrigger::METADATA_TYPE_NAME, "ApexTrigger");
    assert_eq!(
        Some(ApexTrigger::METADATA_TYPE_NAME),
        ApexTrigger::DESCRIPTOR.salesforce_name()
    );
}
