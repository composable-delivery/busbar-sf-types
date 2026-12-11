//! The custom metadata records `Built_Value.Filled` and `Built_Value.Empty`.

use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::xsi_value::XsiValue;

/// The member name of the record with a value for every field.
pub const FILLED_MEMBER: &str = "Built_Value.Filled";

/// The member name of the record whose values are nil.
pub const EMPTY_MEMBER: &str = "Built_Value.Empty";

/// The `xsi:type` of a whole number.
const XSD_INT: &str = "xsd:int";

/// The `xsi:type` of a decimal number.
const XSD_DOUBLE: &str = "xsd:double";

/// The `xsi:type` of a date.
const XSD_DATE: &str = "xsd:date";

/// The `xsi:type` of a date and time.
const XSD_DATE_TIME: &str = "xsd:dateTime";

/// The `xsi:type` of a boolean.
const XSD_BOOLEAN: &str = "xsd:boolean";

/// The `xsi:type` of text.
const XSD_STRING: &str = "xsd:string";

/// Returns a value of the XML Schema type `xsd_type` whose text is `text`.
fn typed(xsd_type: &str, text: &str) -> XsiValue {
    XsiValue::new().with_xsi_type(xsd_type).with_text(text)
}

/// Returns a nil value, `xsi:nil="true"`.
fn nil() -> XsiValue {
    XsiValue::new().with_xsi_nil("true")
}

/// Returns the record labelled `label` that holds `values`, each a field and its value, in
/// that order.
fn record<const N: usize>(label: &str, values: [(&str, XsiValue); N]) -> CustomMetadata {
    CustomMetadata {
        label: Some(label.to_owned()),
        protected: Some(false),
        values: values
            .into_iter()
            .map(|(field, value)| CustomMetadataValue {
                field: field.to_owned(),
                value: Some(value),
            })
            .collect(),
        ..CustomMetadata::default()
    }
}

/// Returns `Built_Value.Filled`: a value of the type each field holds.
#[must_use]
pub fn built_filled_record() -> CustomMetadata {
    record(
        "Filled",
        [
            ("Whole__c", typed(XSD_INT, "42")),
            ("Decimal__c", typed(XSD_DOUBLE, "12.50")),
            ("Day__c", typed(XSD_DATE, "2026-01-31")),
            (
                "Moment__c",
                typed(XSD_DATE_TIME, "2026-01-31T12:30:00.000Z"),
            ),
            ("Flag__c", typed(XSD_BOOLEAN, "true")),
            ("Words__c", typed(XSD_STRING, "some words")),
            ("Long__c", typed(XSD_STRING, "line one\nline two")),
            ("Phone__c", typed(XSD_STRING, "+1 555 0100")),
            ("Email__c", typed(XSD_STRING, "someone@example.com")),
            (
                "Url__c",
                typed(XSD_STRING, "https://example.com/path?a=1&b=2"),
            ),
        ],
    )
}

/// Returns `Built_Value.Empty`: a nil value for every field except `Flag__c`, which is the
/// boolean `false`.
#[must_use]
pub fn built_empty_record() -> CustomMetadata {
    record(
        "Empty",
        [
            ("Whole__c", nil()),
            ("Decimal__c", nil()),
            ("Day__c", nil()),
            ("Moment__c", nil()),
            ("Flag__c", typed(XSD_BOOLEAN, "false")),
            ("Words__c", nil()),
            ("Long__c", nil()),
            ("Phone__c", nil()),
            ("Email__c", nil()),
            ("Url__c", nil()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use busbar_sf_types::metadata::objects::{CustomField, FieldType};

    use super::*;
    use crate::objects::built_value_type;

    /// Returns the value of `field` in `record`.
    fn value_of<'a>(record: &'a CustomMetadata, field: &str) -> &'a XsiValue {
        record
            .values
            .iter()
            .find(|value| value.field == field)
            .and_then(|value| value.value.as_ref())
            .unwrap_or_else(|| panic!("the record has no value for {field}"))
    }

    /// Returns the API name of `field`.
    fn name_of(field: &CustomField) -> &str {
        field.full_name.as_deref().expect("a field has a name")
    }

    /// Returns whether `value` is of the kind a field of `field_type` holds, read through the
    /// typed reader of that kind.
    fn reads_as_kind_of(value: &XsiValue, field: &CustomField) -> bool {
        match field.r#type.as_ref().expect("a field has a type") {
            FieldType::Number if field.scale == Some(0) => value.as_i32().is_some(),
            FieldType::Number => value.as_f64().is_some(),
            FieldType::Date => value.as_date().is_some(),
            FieldType::DateTime => value.as_timestamp().is_some(),
            FieldType::Checkbox => value.as_bool().is_some(),
            FieldType::Text
            | FieldType::LongTextArea
            | FieldType::Phone
            | FieldType::Email
            | FieldType::Url => value.as_str().is_some(),
            other => panic!("{} has the unexpected type {other:?}", name_of(field)),
        }
    }

    #[test]
    fn each_filled_value_is_of_the_kind_of_its_field() {
        let filled = built_filled_record();
        let object = built_value_type();
        for field in &object.fields {
            let value = value_of(&filled, name_of(field));
            assert!(
                reads_as_kind_of(value, field),
                "{}: {value:?} for {:?}",
                name_of(field),
                field.r#type
            );
        }
        assert_eq!(filled.values.len(), object.fields.len());
    }

    #[test]
    fn the_empty_record_is_nil_but_for_the_checkbox() {
        let empty = built_empty_record();
        let object = built_value_type();
        for field in &object.fields {
            let value = value_of(&empty, name_of(field));
            if field.r#type == Some(FieldType::Checkbox) {
                assert_eq!(value.as_bool(), Some(false), "{}", name_of(field));
            } else {
                assert!(value.is_nil(), "{}: {value:?}", name_of(field));
            }
        }
        assert_eq!(empty.values.len(), object.fields.len());
    }
}
