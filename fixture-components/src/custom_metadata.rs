//! The custom metadata records `Built_Value.Filled` and `Built_Value.Empty`.

use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::xsi_value::XsiValue;
use jiff::civil::Date;
use jiff::Timestamp;

/// The member name of the record with a value for every field.
pub const FILLED_MEMBER: &str = "Built_Value.Filled";

/// The member name of the record whose values are nil.
pub const EMPTY_MEMBER: &str = "Built_Value.Empty";

/// The day `Day__c` of `Built_Value.Filled` holds: 2026-01-31.
const DAY: Date = jiff::civil::date(2026, 1, 31);

/// The instant `Moment__c` of `Built_Value.Filled` holds: 2026-01-31T12:30:00Z, as seconds
/// since the Unix epoch.
const MOMENT: Timestamp = Timestamp::constant(1_769_862_600, 0);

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
            ("Whole__c", XsiValue::int(42)),
            ("Decimal__c", XsiValue::double(12.5)),
            ("Day__c", XsiValue::date(DAY)),
            ("Moment__c", XsiValue::date_time(MOMENT)),
            ("Flag__c", XsiValue::boolean(true)),
            ("Words__c", XsiValue::string("some words")),
            ("Long__c", XsiValue::string("line one\nline two")),
            ("Phone__c", XsiValue::string("+1 555 0100")),
            ("Email__c", XsiValue::string("someone@example.com")),
            (
                "Url__c",
                XsiValue::string("https://example.com/path?a=1&b=2"),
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
            ("Whole__c", XsiValue::nil()),
            ("Decimal__c", XsiValue::nil()),
            ("Day__c", XsiValue::nil()),
            ("Moment__c", XsiValue::nil()),
            ("Flag__c", XsiValue::boolean(false)),
            ("Words__c", XsiValue::nil()),
            ("Long__c", XsiValue::nil()),
            ("Phone__c", XsiValue::nil()),
            ("Email__c", XsiValue::nil()),
            ("Url__c", XsiValue::nil()),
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
    fn the_moment_is_half_past_noon_on_the_day() {
        let filled = built_filled_record();
        assert_eq!(
            value_of(&filled, "Moment__c").text.as_deref(),
            Some("2026-01-31T12:30:00.000Z")
        );
        assert_eq!(value_of(&filled, "Day__c").as_date(), Some(DAY));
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
