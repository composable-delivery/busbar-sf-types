//! The custom object `Built_Record__c` and the custom metadata type `Built_Value__mdt`.

use busbar_sf_types::common::{ActionOverride, ActionOverrideType, FormFactor};
use busbar_sf_types::metadata::objects::{
    CustomField, CustomObject, DeploymentStatus, FieldType, SharingModel,
};

/// The member name of the custom object.
pub const RECORD_OBJECT_MEMBER: &str = "Built_Record__c";

/// The member name of the custom metadata type.
pub const VALUE_TYPE_MEMBER: &str = "Built_Value__mdt";

/// Returns a field of `field_type` with the API name `full_name` and the label `label`.
fn field(full_name: &str, label: &str, field_type: FieldType) -> CustomField {
    CustomField {
        full_name: Some(full_name.to_owned()),
        label: Some(label.to_owned()),
        r#type: Some(field_type),
        ..CustomField::default()
    }
}

/// Returns a number field of `precision` digits, `scale` of them after the decimal point.
fn number(full_name: &str, label: &str, precision: i32, scale: i32) -> CustomField {
    CustomField {
        precision: Some(precision),
        scale: Some(scale),
        ..field(full_name, label, FieldType::Number)
    }
}

/// Returns `Built_Record__c`: a deployed custom object with a text name field, the fields
/// `Amount__c`, `Count__c` and `Due__c`, and a `New` action overridden by the Aura component
/// `RD2_EntryForm`.
///
/// The directory deploys only to an org that already holds the Aura component
/// `RD2_EntryForm`, as the org of the `sf-metadata-fixtures` repository does.
#[must_use]
pub fn built_record_object() -> CustomObject {
    CustomObject {
        action_overrides: vec![ActionOverride {
            action_name: Some("New".to_owned()),
            content: Some("RD2_EntryForm".to_owned()),
            form_factor: Some(FormFactor::Large),
            skip_record_type_select: Some(false),
            r#type: Some(ActionOverrideType::LightningComponent),
            ..ActionOverride::default()
        }],
        deployment_status: Some(DeploymentStatus::Deployed),
        fields: vec![
            number("Amount__c", "Amount", 18, 2),
            number("Count__c", "Count", 18, 0),
            field("Due__c", "Due", FieldType::Date),
        ],
        label: Some("Built Record".to_owned()),
        name_field: Some(field("Name", "Built Record Name", FieldType::Text)),
        plural_label: Some("Built Records".to_owned()),
        sharing_model: Some(SharingModel::ReadWrite),
        ..CustomObject::default()
    }
}

/// Returns `Built_Value__mdt`: a custom metadata type with one field of each kind that a
/// custom metadata record holds a typed value for.
#[must_use]
pub fn built_value_type() -> CustomObject {
    let flag = CustomField {
        default_value: Some("false".to_owned()),
        ..field("Flag__c", "Flag", FieldType::Checkbox)
    };
    let words = CustomField {
        length: Some(255),
        ..field("Words__c", "Words", FieldType::Text)
    };
    let long = CustomField {
        length: Some(32768),
        visible_lines: Some(3),
        ..field("Long__c", "Long", FieldType::LongTextArea)
    };
    CustomObject {
        fields: vec![
            number("Whole__c", "Whole", 18, 0),
            number("Decimal__c", "Decimal", 16, 2),
            field("Day__c", "Day", FieldType::Date),
            field("Moment__c", "Moment", FieldType::DateTime),
            flag,
            words,
            long,
            field("Phone__c", "Phone", FieldType::Phone),
            field("Email__c", "Email", FieldType::Email),
            field("Url__c", "Url", FieldType::Url),
        ],
        label: Some("Built Value".to_owned()),
        plural_label: Some("Built Values".to_owned()),
        ..CustomObject::default()
    }
}
