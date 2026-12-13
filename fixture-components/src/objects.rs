//! The custom object `Built_Record__c` and the custom metadata type `Built_Value__mdt`.

use busbar_sf_types::common::{ActionOverride, ActionOverrideType, FormFactor};
use busbar_sf_types::metadata::objects::{
    CustomField, CustomObject, DeploymentStatus, FieldType, SharingModel,
};

/// The member name of the custom object.
pub const RECORD_OBJECT_MEMBER: &str = "Built_Record__c";

/// The member name of the custom metadata type.
pub const VALUE_TYPE_MEMBER: &str = "Built_Value__mdt";

/// The API name of the number field `Amount__c` of `Built_Record__c`.
pub const AMOUNT_FIELD: &str = "Amount__c";

/// The API name of the whole-number field `Count__c` of `Built_Record__c`.
pub const COUNT_FIELD: &str = "Count__c";

/// The API name of the date field `Due__c` of `Built_Record__c`.
pub const DUE_FIELD: &str = "Due__c";

/// The API name of the whole-number field of `Built_Value__mdt`.
pub const WHOLE_FIELD: &str = "Whole__c";

/// The API name of the decimal field of `Built_Value__mdt`.
pub const DECIMAL_FIELD: &str = "Decimal__c";

/// The API name of the date field of `Built_Value__mdt`.
pub const DAY_FIELD: &str = "Day__c";

/// The API name of the date and time field of `Built_Value__mdt`.
pub const MOMENT_FIELD: &str = "Moment__c";

/// The API name of the checkbox field of `Built_Value__mdt`.
pub const FLAG_FIELD: &str = "Flag__c";

/// The API name of the text field of `Built_Value__mdt`.
pub const WORDS_FIELD: &str = "Words__c";

/// The API name of the long text area field of `Built_Value__mdt`.
pub const LONG_FIELD: &str = "Long__c";

/// The API name of the phone field of `Built_Value__mdt`.
pub const PHONE_FIELD: &str = "Phone__c";

/// The API name of the email field of `Built_Value__mdt`.
pub const EMAIL_FIELD: &str = "Email__c";

/// The API name of the URL field of `Built_Value__mdt`.
pub const URL_FIELD: &str = "Url__c";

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
            number(AMOUNT_FIELD, "Amount", 18, 2),
            number(COUNT_FIELD, "Count", 18, 0),
            field(DUE_FIELD, "Due", FieldType::Date),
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
        ..field(FLAG_FIELD, "Flag", FieldType::Checkbox)
    };
    let words = CustomField {
        length: Some(255),
        ..field(WORDS_FIELD, "Words", FieldType::Text)
    };
    let long = CustomField {
        length: Some(32768),
        visible_lines: Some(3),
        ..field(LONG_FIELD, "Long", FieldType::LongTextArea)
    };
    CustomObject {
        fields: vec![
            number(WHOLE_FIELD, "Whole", 18, 0),
            number(DECIMAL_FIELD, "Decimal", 16, 2),
            field(DAY_FIELD, "Day", FieldType::Date),
            field(MOMENT_FIELD, "Moment", FieldType::DateTime),
            flag,
            words,
            long,
            field(PHONE_FIELD, "Phone", FieldType::Phone),
            field(EMAIL_FIELD, "Email", FieldType::Email),
            field(URL_FIELD, "Url", FieldType::Url),
        ],
        label: Some("Built Value".to_owned()),
        plural_label: Some("Built Values".to_owned()),
        ..CustomObject::default()
    }
}
