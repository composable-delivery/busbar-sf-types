//! [`TemporalValue`]: a calendar date, a timestamp or a time of day, written back exactly as
//! it was read.

use busbar_sf_types::temporal_value::{ParseTemporalValueError, TemporalValue};
use jiff::civil::{Date, Time};
use jiff::Timestamp;
use proptest::prelude::*;
use serde_json::{json, Value};

/// Reads `text` as JSON and as `FromStr`, asserts the two agree, and returns the value.
fn read(text: &str) -> TemporalValue {
    let parsed: TemporalValue = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
    let from_json: TemporalValue =
        serde_json::from_value(json!(text)).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(parsed, from_json, "{text}");
    parsed
}

/// Asserts that `text` reads and writes back, through `Display` and through JSON, unchanged.
fn assert_round_trips_exactly(text: &str) -> TemporalValue {
    let value = read(text);
    assert_eq!(value.to_string(), text);
    assert_eq!(serde_json::to_value(&value).expect("JSON"), json!(text));
    value
}

/// Asserts that `text` is refused with a [`ParseTemporalValueError`] naming it, and that
/// JSON refuses it too.
fn assert_refused(text: &str) {
    let error: ParseTemporalValueError = text
        .parse::<TemporalValue>()
        .expect_err("the text is refused");
    assert_eq!(error.text(), text);
    let json_error =
        serde_json::from_value::<TemporalValue>(json!(text)).expect_err("JSON refuses the text");
    assert!(json_error.is_data(), "{json_error}");
    assert!(
        json_error.to_string().contains(&error.to_string()),
        "{json_error}"
    );
}

fn instant(text: &str) -> Timestamp {
    text.parse().unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[test]
fn calendar_date_round_trips_exactly_and_is_a_date() {
    let value = assert_round_trips_exactly("2024-01-15");
    assert_eq!(value.date(), Some(jiff::civil::date(2024, 1, 15)));
    assert_eq!(value.timestamp(), None);
    assert_eq!(value.time(), None);
}

#[test]
fn time_of_day_of_a_business_hours_entry_round_trips_exactly_and_is_a_time() {
    let value = assert_round_trips_exactly("08:30:00.000Z");
    assert_eq!(value.time(), Some(jiff::civil::time(8, 30, 0, 0)));
    assert_eq!(value.date(), None);
    assert_eq!(value.timestamp(), None);
}

#[test]
fn time_of_day_without_an_offset_and_with_either_offset_form_round_trips_exactly() {
    for text in ["17:45:10", "17:45:10.5", "17:45:10+02:00", "17:45:10-0530"] {
        let value = assert_round_trips_exactly(text);
        assert_eq!(value.time().map(|time| time.hour()), Some(17), "{text}");
    }
    let fraction = assert_round_trips_exactly("17:45:10.123456789Z");
    assert_eq!(
        fraction.time(),
        Some(jiff::civil::time(17, 45, 10, 123_456_789))
    );
}

/// The offset written after a time of day is kept in the text and not applied to the time.
#[test]
fn offset_of_a_time_of_day_is_not_applied() {
    let zulu = read("08:00:00Z");
    let ahead = read("08:00:00+02:00");
    assert_eq!(zulu.time(), ahead.time());
    assert_ne!(zulu, ahead);
}

#[test]
fn text_that_is_almost_a_time_of_day_is_refused() {
    for text in [
        "08:00",
        "8:00:00",
        "T08:00:00",
        "080000",
        "08:00:00.",
        "08:00:00.Z",
        "08:00:00+2",
        "08:00:00+02:0",
        "08:00:00+ab:cd",
        "08:00:00 Z",
        "24:00:00",
        "08:60:00",
        "08:00:00:00",
        "08:00:00ZZ",
    ] {
        assert_refused(text);
    }
}

#[test]
fn salesforce_timestamp_with_milliseconds_and_a_compact_offset_round_trips_exactly() {
    let value = assert_round_trips_exactly("2024-01-15T10:30:00.000+0000");
    assert_eq!(value.timestamp(), Some(instant("2024-01-15T10:30:00Z")));
    assert_eq!(value.date(), None);
}

#[test]
fn timestamp_in_utc_written_with_z_round_trips_exactly() {
    let value = assert_round_trips_exactly("2024-01-15T10:30:00Z");
    assert_eq!(value.timestamp(), Some(instant("2024-01-15T10:30:00Z")));
}

#[test]
fn timestamp_with_fractional_seconds_and_a_colon_offset_round_trips_exactly() {
    let value = assert_round_trips_exactly("2024-01-15T10:30:00.123456789-05:00");
    assert_eq!(
        value.timestamp(),
        Some(instant("2024-01-15T15:30:00.123456789Z"))
    );
}

#[test]
fn timestamp_without_fractional_seconds_and_with_an_offset_round_trips_exactly() {
    let value = assert_round_trips_exactly("2024-01-15T10:30:00+02:00");
    assert_eq!(value.timestamp(), Some(instant("2024-01-15T08:30:00Z")));
}

#[test]
fn date_and_time_without_an_offset_is_refused() {
    assert_refused("2024-01-15T10:30:00");
}

#[test]
fn empty_text_is_refused() {
    assert_refused("");
}

#[test]
fn date_with_a_time_zone_name_is_refused() {
    assert_refused("2024-01-15[America/New_York]");
}

#[test]
fn number_is_refused_as_json_of_the_wrong_type() {
    let error = serde_json::from_value::<TemporalValue>(json!(20_240_115))
        .expect_err("a number is not a date, a timestamp or a time of day");
    assert!(error.is_data(), "{error}");
    assert!(
        error.to_string().contains("invalid type: integer"),
        "{error}"
    );
}

#[test]
fn error_names_the_text_and_the_accepted_forms() {
    let error = "soon".parse::<TemporalValue>().expect_err("refused");
    assert_eq!(
        error.to_string(),
        "`soon` is not a date `YYYY-MM-DD`, a timestamp with an offset or a time of day `HH:MM:SS`"
    );
}

/// Equality includes the text read: one instant written two ways is two values.
#[test]
fn same_instant_written_two_ways_is_two_unequal_values() {
    let compact = read("2024-01-15T10:30:00.000+0000");
    let zulu = read("2024-01-15T10:30:00Z");
    assert_eq!(compact.timestamp(), zulu.timestamp());
    assert_ne!(compact, zulu);
}

#[test]
fn same_text_read_twice_is_equal() {
    assert_eq!(
        read("2024-01-15T10:30:00.000+0000"),
        read("2024-01-15T10:30:00.000+0000")
    );
}

#[test]
fn value_made_from_a_timestamp_is_written_in_rfc_3339() {
    let value = TemporalValue::from(instant("2024-01-15T10:30:00.000+0000"));
    assert_eq!(value.to_string(), "2024-01-15T10:30:00Z");
}

#[test]
fn value_made_from_a_time_is_written_without_an_offset_and_equals_that_text_read() {
    let value = TemporalValue::from(jiff::civil::time(8, 30, 0, 0));
    assert_eq!(value.to_string(), "08:30:00");
    assert_eq!(value, read("08:30:00"));
}

#[test]
fn value_made_from_a_date_equals_the_date_read_from_text() {
    assert_eq!(
        TemporalValue::from(jiff::civil::date(2024, 1, 15)),
        read("2024-01-15")
    );
}

#[test]
fn field_of_a_json_object_reads_and_writes_as_a_string() {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Holder {
        at: TemporalValue,
    }
    let document = json!({ "at": "2024-01-15T10:30:00.000+0000" });
    let holder: Holder = serde_json::from_value(document.clone()).expect("reads");
    assert_eq!(serde_json::to_value(&holder).expect("writes"), document);
}

/// Every [`Timestamp`] jiff can hold.
fn any_timestamp() -> impl Strategy<Value = Timestamp> {
    (
        Timestamp::MIN.as_second()..=Timestamp::MAX.as_second(),
        0..1_000_000_000_i32,
    )
        .prop_filter_map("a timestamp in jiff's range", |(second, nanosecond)| {
            Timestamp::new(second, nanosecond).ok()
        })
}

/// Every [`Time`] jiff can hold.
fn any_time() -> impl Strategy<Value = Time> {
    (0..24_i8, 0..60_i8, 0..60_i8, 0..1_000_000_000_i32).prop_map(
        |(hour, minute, second, nanosecond)| jiff::civil::time(hour, minute, second, nanosecond),
    )
}

/// Every [`Date`] jiff can hold.
fn any_date() -> impl Strategy<Value = Date> {
    (Date::MIN.year()..=Date::MAX.year(), 1..=12_i8, 1..=31_i8)
        .prop_filter_map("a valid calendar date", |(year, month, day)| {
            Date::new(year, month, day).ok()
        })
}

proptest! {
    #[test]
    fn any_timestamp_jiff_writes_reads_back_as_the_same_timestamp(timestamp in any_timestamp()) {
        let text = timestamp.to_string();
        let value: TemporalValue = text.parse().map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(value.timestamp(), Some(timestamp));
        prop_assert_eq!(value.date(), None);
        prop_assert_eq!(value.to_string(), text);
    }

    #[test]
    fn any_date_jiff_writes_reads_back_as_the_same_date(date in any_date()) {
        let text = date.to_string();
        let value: TemporalValue = text.parse().map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(value.date(), Some(date));
        prop_assert_eq!(value.timestamp(), None);
        prop_assert_eq!(value.time(), None);
        let json: Value = serde_json::to_value(&value).map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(json, Value::String(text));
    }

    #[test]
    fn any_time_jiff_writes_reads_back_as_the_same_time(time in any_time(), zulu in any::<bool>()) {
        let text = if zulu { format!("{time}Z") } else { time.to_string() };
        let value: TemporalValue = text.parse().map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(value.time(), Some(time));
        prop_assert_eq!(value.date(), None);
        prop_assert_eq!(value.timestamp(), None);
        prop_assert_eq!(value.to_string(), text);
    }
}
