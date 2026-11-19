//! [`FieldType`]: the 26 describe types of API version 68.0, each read and written as the
//! describe names it.

use busbar_sf_types::sobjects::FieldType;
use serde_json::json;

/// Every variant with the describe's name for it, as the documentation lists them.
pub(crate) const WIRE_NAMES: [(FieldType, &str); 26] = [
    (FieldType::Id, "id"),
    (FieldType::Reference, "reference"),
    (FieldType::Boolean, "boolean"),
    (FieldType::String, "string"),
    (FieldType::TextArea, "textarea"),
    (FieldType::Picklist, "picklist"),
    (FieldType::MultiPicklist, "multipicklist"),
    (FieldType::Combobox, "combobox"),
    (FieldType::Int, "int"),
    (FieldType::Long, "long"),
    (FieldType::Double, "double"),
    (FieldType::Currency, "currency"),
    (FieldType::Percent, "percent"),
    (FieldType::Date, "date"),
    (FieldType::DateTime, "datetime"),
    (FieldType::Time, "time"),
    (FieldType::Url, "url"),
    (FieldType::Email, "email"),
    (FieldType::Phone, "phone"),
    (FieldType::EncryptedString, "encryptedstring"),
    (FieldType::Base64, "base64"),
    (FieldType::Address, "address"),
    (FieldType::Location, "location"),
    (FieldType::AnyType, "anyType"),
    (FieldType::ComplexValue, "complexvalue"),
    (FieldType::Json, "json"),
];

#[test]
fn each_type_reads_and_writes_its_describe_name() {
    for (field_type, name) in WIRE_NAMES {
        assert_eq!(
            serde_json::to_value(field_type).expect("writes"),
            json!(name)
        );
        let read: FieldType = serde_json::from_value(json!(name)).expect("reads");
        assert_eq!(read, field_type);
    }
}

#[test]
fn an_unknown_describe_type_does_not_read() {
    for unknown in ["DateTime", "ID", "text", "anytype", ""] {
        assert!(
            serde_json::from_value::<FieldType>(json!(unknown)).is_err(),
            "{unknown}"
        );
    }
}
