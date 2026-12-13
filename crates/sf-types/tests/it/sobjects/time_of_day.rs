//! [`TimeOfDay`]: the wire form `hh:mm:ss.sssZ`, exactly [`TIME_OF_DAY_PATTERN`].

use crate::record_id::matches_pattern;
use busbar_sf_types::sobjects::{ParseTimeOfDayError, TimeOfDay, TIME_OF_DAY_PATTERN};
use proptest::prelude::*;
use serde_json::{json, Value};

#[test]
fn the_documented_values_read_write_and_refuse() {
    let start: TimeOfDay = serde_json::from_value(json!("08:30:00.000Z")).expect("reads");
    assert_eq!(start.time(), jiff::civil::time(8, 30, 0, 0));
    assert_eq!(
        serde_json::to_value(start).expect("writes"),
        json!("08:30:00.000Z")
    );
    assert_eq!(format!("{start:?}"), "TimeOfDay(\"08:30:00.000Z\")");
    for refused in [
        "08:30:00",
        "24:00:00.000Z",
        "8:30",
        "08:60:00.000Z",
        "08:30:60.000Z",
    ] {
        assert_eq!(
            refused.parse::<TimeOfDay>(),
            Err(ParseTimeOfDayError),
            "{refused}"
        );
        assert!(serde_json::from_value::<TimeOfDay>(json!(refused)).is_err());
    }
    assert_eq!(
        ParseTimeOfDayError.to_string(),
        "a time of day is written hh:mm:ss.sssZ"
    );
}

#[test]
fn new_truncates_to_the_millisecond() {
    let time = TimeOfDay::new(jiff::civil::time(17, 0, 0, 123_456_789));
    assert_eq!(time.to_string(), "17:00:00.123Z");
    assert_eq!(time.time(), jiff::civil::time(17, 0, 0, 123_000_000));
    assert_eq!(time.to_string().parse::<TimeOfDay>(), Ok(time));
    let last = TimeOfDay::new(jiff::civil::time(23, 59, 59, 999_999_999));
    assert_eq!(last.to_string(), "23:59:59.999Z");
}

#[test]
fn the_fraction_is_always_exactly_three_digits() {
    // Unlike `DateTime`, a time of day writes three digits even when they are zero, and
    // reads only three.
    let midnight = TimeOfDay::new(jiff::civil::time(0, 0, 0, 0));
    assert_eq!(midnight.to_string(), "00:00:00.000Z");
    for refused in [
        "08:30:00.5Z",
        "08:30:00.50Z",
        "08:30:00.5000Z",
        "08:30:00Z",
        "08:30:00.Z",
    ] {
        assert_eq!(
            refused.parse::<TimeOfDay>(),
            Err(ParseTimeOfDayError),
            "{refused}"
        );
    }
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_is_a_string_with_the_pattern() {
    let schema = serde_json::to_value(schemars::schema_for!(TimeOfDay)).expect("serializes");
    assert_eq!(schema["type"], "string");
    assert_eq!(schema["pattern"], TIME_OF_DAY_PATTERN);
}

/// Text near the wire form: right shape with any digits, or any of its characters.
fn time_like() -> impl Strategy<Value = String> {
    prop_oneof![
        "[0-9]{2}:[0-9]{2}:[0-9]{2}\\.[0-9]{3}Z",
        "[0-2][0-9]:[0-6][0-9]:[0-6][0-9]\\.[0-9]{3}[Zz+]",
        "[0-9:.Z+ ]{0,16}",
        "[0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]{1,4})?Z?",
    ]
}

proptest! {
    #[test]
    fn the_parser_accepts_exactly_the_pattern(text in time_like()) {
        let matches = matches_pattern(TIME_OF_DAY_PATTERN, &text);
        let parsed = text.parse::<TimeOfDay>();
        prop_assert_eq!(parsed.is_ok(), matches, "{:?}: parsed {:?}", text, parsed);
        if let Ok(time) = parsed {
            prop_assert_eq!(time.to_string(), text);
        }
    }

    #[test]
    fn every_millisecond_time_round_trips_through_json(
        hour in 0..24_i8, minute in 0..60_i8, second in 0..60_i8, millisecond in 0..1000_i32
    ) {
        let time = TimeOfDay::new(jiff::civil::time(hour, minute, second, millisecond * 1_000_000));
        let json = serde_json::to_value(time).map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(&json, &Value::String(time.to_string()));
        let read: TimeOfDay = serde_json::from_value(json).map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(read, time);
    }
}
