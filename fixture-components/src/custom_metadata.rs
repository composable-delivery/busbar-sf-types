//! The custom metadata records `Built_Value.Filled` and `Built_Value.Empty`.

use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::xsi_value::XsiValue;
use jiff::civil::Date;
use jiff::Timestamp;

use crate::objects::{
    DAY_FIELD, DECIMAL_FIELD, EMAIL_FIELD, FLAG_FIELD, LONG_FIELD, MOMENT_FIELD, PHONE_FIELD,
    URL_FIELD, WHOLE_FIELD, WORDS_FIELD,
};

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
            (WHOLE_FIELD, XsiValue::int(42)),
            (DECIMAL_FIELD, XsiValue::double(12.5)),
            (DAY_FIELD, XsiValue::date(DAY)),
            (MOMENT_FIELD, XsiValue::date_time(MOMENT)),
            (FLAG_FIELD, XsiValue::boolean(true)),
            (WORDS_FIELD, XsiValue::string("some words")),
            (LONG_FIELD, XsiValue::string("line one\nline two")),
            (PHONE_FIELD, XsiValue::string("+1 555 0100")),
            (EMAIL_FIELD, XsiValue::string("someone@example.com")),
            (
                URL_FIELD,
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
            (WHOLE_FIELD, XsiValue::nil()),
            (DECIMAL_FIELD, XsiValue::nil()),
            (DAY_FIELD, XsiValue::nil()),
            (MOMENT_FIELD, XsiValue::nil()),
            (FLAG_FIELD, XsiValue::boolean(false)),
            (WORDS_FIELD, XsiValue::nil()),
            (LONG_FIELD, XsiValue::nil()),
            (PHONE_FIELD, XsiValue::nil()),
            (EMAIL_FIELD, XsiValue::nil()),
            (URL_FIELD, XsiValue::nil()),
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
            value_of(&filled, MOMENT_FIELD).text.as_deref(),
            Some("2026-01-31T12:30:00.000Z")
        );
        assert_eq!(value_of(&filled, DAY_FIELD).as_date(), Some(DAY));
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
