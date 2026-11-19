use crate::documents;
use crate::json::round_trip;
use busbar_sf_types::{CustomField, CustomObject};
use busbar_sf_types::{DeploymentStatus, FieldType};
use busbar_sf_types::{ProfileSearchLayouts, SharingModel};

#[test]
fn custom_object_round_trips_with_typed_enums_layouts_and_field_type() {
    let object: CustomObject = round_trip(&documents::custom_object());
    let full_name: Option<String> = object.full_name.clone();
    let sharing: Option<SharingModel> = object.sharing_model.clone();
    let status: Option<DeploymentStatus> = object.deployment_status.clone();
    let layouts: &[ProfileSearchLayouts] = &object.profile_search_layouts;
    let field: &CustomField = &object.fields[0];
    let kind: Option<FieldType> = field.r#type.clone();
    assert_eq!(full_name.as_deref(), Some("Order__c"));
    assert_eq!(sharing, Some(SharingModel::ReadWrite));
    assert_eq!(status, Some(DeploymentStatus::Deployed));
    assert_eq!(layouts[0].profile_name.as_deref(), Some("Admin"));
    assert_eq!(kind, Some(FieldType::Picklist));
}
