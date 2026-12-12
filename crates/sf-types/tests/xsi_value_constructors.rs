//! Each typed constructor of `XsiValue` states the XML Schema type of its argument, writes the
//! text an org writes for it, and is read back by the reader of that type.

use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::xsi_value::XsiValue;
use jiff::civil::date;
use jiff::Timestamp;

/// The type and the text of `value`.
fn written(value: &XsiValue) -> (Option<&str>, Option<&str>) {
    (value.xsi_type.as_deref(), value.text.as_deref())
}

#[test]
fn nil_is_the_absent_value() {
    let value = XsiValue::nil();
    assert!(value.is_nil());
    assert_eq!(value.xsi_nil.as_deref(), Some("true"));
    assert_eq!(written(&value), (None, None));
}

#[test]
fn a_string_keeps_its_text_exactly() {
    let value = XsiValue::string("  line one\nline two ");
    assert_eq!(
        written(&value),
        (Some("xsd:string"), Some("  line one\nline two "))
    );
    assert_eq!(value.as_str(), Some("  line one\nline two "));
    assert!(!value.is_nil());
}

#[test]
fn the_empty_string_has_no_text_and_reads_as_empty() {
    let value = XsiValue::string("");
    assert_eq!(written(&value), (Some("xsd:string"), None));
    assert_eq!(value.as_str(), Some(""));
}

#[test]
fn a_boolean_is_true_or_false() {
    assert_eq!(
        written(&XsiValue::boolean(true)),
        (Some("xsd:boolean"), Some("true"))
    );
    assert_eq!(
        written(&XsiValue::boolean(false)),
        (Some("xsd:boolean"), Some("false"))
    );
    assert_eq!(XsiValue::boolean(true).as_bool(), Some(true));
    assert_eq!(XsiValue::boolean(false).as_bool(), Some(false));
}

#[test]
fn an_int_is_its_decimal_digits() {
    for number in [0, 42, -7, i32::MAX, i32::MIN] {
        let value = XsiValue::int(number);
        assert_eq!(value.xsi_type.as_deref(), Some("xsd:int"));
        assert_eq!(value.text, Some(number.to_string()));
        assert_eq!(value.as_i32(), Some(number));
        assert_eq!(value.as_f64(), None);
    }
}

#[test]
fn a_double_has_a_digit_after_the_point() {
    for (number, text) in [
        (42.0, "42.0"),
        (12.5, "12.5"),
        (-0.25, "-0.25"),
        (0.0, "0.0"),
        (0.1, "0.1"),
    ] {
        let value = XsiValue::double(number);
        assert_eq!(written(&value), (Some("xsd:double"), Some(text)));
        assert_eq!(value.as_f64(), Some(number));
        assert_eq!(value.as_i32(), None);
    }
}

#[test]
fn a_double_of_any_size_reads_back_as_itself() {
    for number in [f64::MAX, f64::MIN, f64::MIN_POSITIVE, 1e21, 1.5e-9] {
        assert_eq!(XsiValue::double(number).as_f64(), Some(number));
    }
}

#[test]
fn a_double_that_is_no_number_is_named_as_xml_schema_names_it() {
    assert_eq!(XsiValue::double(f64::INFINITY).text.as_deref(), Some("INF"));
    assert_eq!(
        XsiValue::double(f64::NEG_INFINITY).text.as_deref(),
        Some("-INF")
    );
    assert_eq!(XsiValue::double(f64::NAN).text.as_deref(), Some("NaN"));
    assert_eq!(
        XsiValue::double(f64::INFINITY).as_f64(),
        Some(f64::INFINITY)
    );
    assert_eq!(
        XsiValue::double(f64::NEG_INFINITY).as_f64(),
        Some(f64::NEG_INFINITY)
    );
    assert!(XsiValue::double(f64::NAN).as_f64().is_some_and(f64::is_nan));
}

#[test]
fn a_date_is_year_month_day() {
    let day = date(2026, 1, 31);
    let value = XsiValue::date(day);
    assert_eq!(written(&value), (Some("xsd:date"), Some("2026-01-31")));
    assert_eq!(value.as_date(), Some(day));
    assert_eq!(value.as_timestamp(), None);
}

#[test]
fn a_date_time_is_utc_with_milliseconds() {
    let instant: Timestamp = "2026-01-31T13:30:00.25+01:00".parse().expect("an instant");
    let value = XsiValue::date_time(instant);
    assert_eq!(
        written(&value),
        (Some("xsd:dateTime"), Some("2026-01-31T12:30:00.250Z"))
    );
    assert_eq!(value.as_timestamp(), Some(instant));
    assert_eq!(value.as_date(), None);
}

#[test]
fn a_date_time_writes_nothing_finer_than_a_millisecond() {
    let instant: Timestamp = "2026-01-31T12:30:00.123456789Z"
        .parse()
        .expect("an instant");
    assert_eq!(
        XsiValue::date_time(instant).text.as_deref(),
        Some("2026-01-31T12:30:00.123Z")
    );
}

/// The document of a record that holds one value of each constructor reads back as the record.
#[test]
fn a_record_of_built_values_is_written_and_read_back() {
    let values = [
        XsiValue::nil(),
        XsiValue::string("some words"),
        XsiValue::string(""),
        XsiValue::boolean(true),
        XsiValue::int(42),
        XsiValue::double(12.5),
        XsiValue::date(date(2026, 1, 31)),
        XsiValue::date_time(Timestamp::UNIX_EPOCH),
    ];
    let record = CustomMetadata {
        label: Some("Built".to_owned()),
        values: values
            .into_iter()
            .enumerate()
            .map(|(index, value)| CustomMetadataValue {
                field: format!("Field_{index}__c"),
                value: Some(value),
            })
            .collect(),
        ..CustomMetadata::default()
    };
    let xml = record.to_metadata_xml().expect("writes");
    assert!(
        xml.contains("<value xsi:type=\"xsd:double\">12.5</value>"),
        "{xml}"
    );
    assert!(xml.contains("<value xsi:nil=\"true\"/>"), "{xml}");
    assert_eq!(
        CustomMetadata::from_metadata_xml(&xml).expect("reads back"),
        record
    );
}
