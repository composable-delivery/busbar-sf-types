//! [`DateTime`]: reads Salesforce's `…+0000` and every jiff form, writes RFC 3339 in UTC with
//! exactly three fraction digits when the millisecond is not zero, and truncates anything
//! finer to the earlier millisecond.

use busbar_sf_types::sobjects::{DateTime, ParseDateTimeError};
use proptest::prelude::*;
use serde_json::{json, Value};

#[test]
fn the_documented_forms_read_and_write() {
    for (given, written) in [
        ("2024-05-01T12:34:56.000+0000", "2024-05-01T12:34:56Z"),
        ("2024-05-01T12:34:56Z", "2024-05-01T12:34:56Z"),
        ("2024-05-01T12:34:56.5+0000", "2024-05-01T12:34:56.500Z"),
        ("2024-05-01T12:34:56.789+0000", "2024-05-01T12:34:56.789Z"),
        ("2024-05-01T12:34:56.789999Z", "2024-05-01T12:34:56.789Z"),
        ("2024-05-01T14:34:56.001+02:00", "2024-05-01T12:34:56.001Z"),
    ] {
        let at: DateTime = serde_json::from_value(json!(given)).expect("reads");
        assert_eq!(
            serde_json::to_value(at).expect("writes"),
            json!(written),
            "{given}"
        );
        assert_eq!(at.to_string(), written);
        assert_eq!(format!("{at:?}"), format!("DateTime({written:?})"));
        assert_eq!(written.parse::<DateTime>(), Ok(at));
    }
}

#[test]
fn new_truncates_to_the_earlier_millisecond_also_before_1970() {
    let at = DateTime::new("2024-05-01T12:34:56.123456Z".parse().expect("an instant"));
    assert_eq!(at.to_string(), "2024-05-01T12:34:56.123Z");
    let before = DateTime::new("1969-12-31T23:59:59.9999Z".parse().expect("an instant"));
    assert_eq!(before.to_string(), "1969-12-31T23:59:59.999Z");
    let exact = DateTime::new(
        "1969-12-31T23:59:59.000000001Z"
            .parse()
            .expect("an instant"),
    );
    assert_eq!(exact.to_string(), "1969-12-31T23:59:59Z");
    assert_eq!(
        exact.timestamp(),
        "1969-12-31T23:59:59Z"
            .parse::<jiff::Timestamp>()
            .expect("an instant")
    );
}

#[test]
fn text_jiff_does_not_parse_is_refused_without_the_text() {
    for refused in ["2024-05-01", "12:34:56", "MARKER-not-an-instant", ""] {
        let error = refused.parse::<DateTime>().expect_err("refused");
        assert_eq!(error, ParseDateTimeError);
        assert!(serde_json::from_value::<DateTime>(json!(refused)).is_err());
    }
    let error = "MARKER-not-an-instant"
        .parse::<DateTime>()
        .expect_err("refused");
    assert!(!error.to_string().contains("MARKER") && !format!("{error:?}").contains("MARKER"));
    assert!(serde_json::from_value::<DateTime>(json!(0)).is_err());
}

#[test]
fn the_bounds_of_jiff_construct_and_the_last_instant_round_trips() {
    let last = DateTime::new(jiff::Timestamp::MAX);
    assert_eq!(last.to_string(), "9999-12-30T22:00:00.999Z");
    assert_eq!(
        last.timestamp().subsec_nanosecond() % 1_000_000,
        0,
        "new(Timestamp::MAX) holds {:?}: not truncated to the millisecond",
        last.timestamp()
    );
    assert_eq!(last.to_string().parse::<DateTime>(), Ok(last));
    let first = DateTime::new(jiff::Timestamp::MIN);
    assert_eq!(first.timestamp(), jiff::Timestamp::MIN);
    let year_one: DateTime = "0001-01-01T00:00:00Z".parse().expect("year 1");
    assert_eq!(year_one.to_string(), "0001-01-01T00:00:00Z");
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_is_a_date_time_string() {
    let schema = serde_json::to_value(schemars::schema_for!(DateTime)).expect("serializes");
    assert_eq!(schema["type"], "string");
    assert_eq!(schema["format"], "date-time");
}

/// An instant of years 1 to 9999 at nanosecond precision.
fn any_instant() -> impl Strategy<Value = jiff::Timestamp> {
    let bound = |text: &str| {
        text.parse::<jiff::Timestamp>()
            .expect("an instant in range")
            .as_second()
    };
    (
        bound("0001-01-01T00:00:00Z")..bound("9999-12-30T00:00:00Z"),
        0..1_000_000_000_i32,
    )
        .prop_map(|(second, nanosecond)| {
            jiff::Timestamp::new(second, nanosecond).expect("in range")
        })
}

proptest! {
    #[test]
    fn the_write_has_three_digits_exactly_when_the_truncated_millisecond_is_not_zero(
        at in any_instant()
    ) {
        let value = DateTime::new(at);
        // The earlier millisecond, also before 1970.
        let floor = i64::try_from(at.as_nanosecond().div_euclid(1_000_000))
            .map_err(|e| TestCaseError::fail(format!("{e}")))?;
        let millisecond = floor.rem_euclid(1000);
        let seconds = at.strftime("%Y-%m-%dT%H:%M:%S").to_string();
        let expected = if millisecond == 0 {
            format!("{seconds}Z")
        } else {
            format!("{seconds}.{millisecond:03}Z")
        };
        prop_assert_eq!(value.to_string(), expected.clone());
        prop_assert_eq!(
            value.timestamp(),
            jiff::Timestamp::from_millisecond(floor).map_err(|e| TestCaseError::fail(format!("{e}")))?
        );
        let wire = format!("{seconds}.{millisecond:03}+0000");
        let read: DateTime = serde_json::from_value(Value::String(wire.clone()))
            .map_err(|e| TestCaseError::fail(format!("{wire}: {e}")))?;
        prop_assert_eq!(read, value);
        let again: DateTime = expected.parse().map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(again, value);
    }
}
