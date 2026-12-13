//! [`DateTime`]: reads the RFC 3339 forms and Salesforce's basic offset `…+0000` and nothing
//! else, writes RFC 3339 in UTC with exactly three fraction digits when the millisecond is
//! not zero, truncates anything finer to the earlier millisecond, and has a schema that
//! accepts every text it reads and writes.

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

/// The read forms of one instant, `2024-05-01T12:34:56.789` at UTC, in every offset spelling.
const SAME_INSTANT: [&str; 7] = [
    "2024-05-01T12:34:56.789Z",
    "2024-05-01T12:34:56.789+00:00",
    "2024-05-01T12:34:56.789-00:00",
    "2024-05-01T12:34:56.789+0000",
    "2024-05-01T14:04:56.789+0130",
    "2024-05-01T14:34:56.789+02:00",
    "2024-05-01T05:04:56.789-0730",
];

#[test]
fn every_read_form_of_an_instant_reads_to_the_same_value() {
    let expected: DateTime = SAME_INSTANT[0].parse().expect("reads");
    for text in SAME_INSTANT {
        let at: DateTime = text.parse().expect(text);
        assert_eq!(at, expected, "{text}");
        assert_eq!(at.to_string(), "2024-05-01T12:34:56.789Z", "{text}");
        let from_json: DateTime = serde_json::from_value(json!(text)).expect(text);
        assert_eq!(from_json, expected, "{text}");
    }
}

#[test]
fn text_outside_the_read_forms_is_refused() {
    for refused in [
        "2024-05-01t12:34:56Z",
        "2024-05-01T12:34:56z",
        "2024-05-01 12:34:56Z",
        "2024-05-01T12:34:56",
        "2024-05-01T12:34:56+00",
        "2024-05-01T12:34:56+0",
        "2024-05-01T12:34:56+00:00:00",
        "2024-05-01T12:34:56+000",
        "2024-05-01T12:34:56+00:0",
        "2024-05-01T12:34:56Z[UTC]",
        "2024-05-01T12:34:56.Z",
        "2024-05-01T12:34:56.1234567890Z",
        "2024-05-01T12:34Z",
        "2024-5-01T12:34:56Z",
        "2024-05-01T12:34:56Z ",
        " 2024-05-01T12:34:56Z",
        "2024-05-01T12:34:56\u{FF11}Z",
        "2024-13-01T12:34:56Z",
        "2024-02-30T12:34:56Z",
        "2024-05-01T24:34:56Z",
        "2024-05-01T12:34:56+9999",
    ] {
        assert_eq!(
            refused.parse::<DateTime>(),
            Err(ParseDateTimeError),
            "{refused:?}"
        );
        assert!(serde_json::from_value::<DateTime>(json!(refused)).is_err());
    }
}

#[cfg(feature = "schemars")]
mod schema {
    use super::*;

    /// A validator for the schema of [`DateTime`].
    fn validator() -> jsonschema::Validator {
        let schema = serde_json::to_value(schemars::schema_for!(DateTime)).expect("serializes");
        jsonschema::validator_for(&schema).expect("the schema is valid")
    }

    #[test]
    fn the_schema_is_a_string_with_the_pattern_and_no_rfc_3339_format() {
        let schema = serde_json::to_value(schemars::schema_for!(DateTime)).expect("serializes");
        assert_eq!(schema["type"], "string");
        assert_eq!(
            schema["pattern"],
            busbar_sf_types::sobjects::DATE_TIME_PATTERN
        );
        assert!(schema.get("format").is_none(), "{schema}");
    }

    #[test]
    fn the_schema_accepts_every_read_form_and_every_written_form() {
        let validator = validator();
        for text in SAME_INSTANT {
            assert!(validator.is_valid(&json!(text)), "{text}");
            let written =
                serde_json::to_value(text.parse::<DateTime>().expect("reads")).expect("writes");
            assert!(validator.is_valid(&written), "{written}");
        }
        for refused in [
            "2024-05-01",
            "2024-05-01T12:34:56",
            "2024-05-01t12:34:56z",
            "x",
            "",
        ] {
            assert!(!validator.is_valid(&json!(refused)), "{refused:?}");
        }
        assert!(!validator.is_valid(&json!(0)));
    }

    proptest! {
        #[test]
        fn the_schema_accepts_every_text_the_reader_accepts(
            text in prop_oneof![near_miss(), read_form().prop_map(|(text, _)| text)]
        ) {
            if text.parse::<DateTime>().is_ok() {
                prop_assert!(validator().is_valid(&json!(text)), "{text:?}");
            }
        }
    }
}

/// Text near the read forms: each part is a digit run of a nearby length, a nearby separator
/// or a nearby offset.
#[cfg(feature = "schemars")]
fn near_miss() -> impl Strategy<Value = String> {
    (
        "[0-9]{3,5}-[0-9]{1,3}-[0-9]{1,3}",
        prop_oneof![Just("T"), Just("t"), Just(" ")],
        "[0-9]{1,3}:[0-9]{1,3}:[0-9]{1,3}",
        prop_oneof![Just(String::new()), "\\.[0-9]{0,10}"],
        prop_oneof![
            Just("Z".to_owned()),
            Just("z".to_owned()),
            Just(String::new()),
            "[+-][0-9]{1,5}",
            "[+-][0-9]{1,3}:[0-9]{1,3}",
        ],
    )
        .prop_map(|(date, separator, clock, fraction, offset)| {
            format!("{date}{separator}{clock}{fraction}{offset}")
        })
}

/// A text of the read forms of an instant, with the instant: the offset is any whole minute
/// from -23:00 to +23:00, written as `Z`, `+hh:mm` or `+hhmm`, and the fraction has 3 to 9
/// digits, so the text holds the instant to the millisecond.
fn read_form() -> impl Strategy<Value = (String, jiff::Timestamp)> {
    (
        any_instant(),
        -(23 * 60)..=(23 * 60_i32),
        0..3_u8,
        3..=9_usize,
    )
        .prop_map(|(at, offset_minutes, style, digits)| {
            let offset = jiff::tz::Offset::from_seconds(offset_minutes * 60).expect("in range");
            let clock = offset.to_datetime(at).strftime("%Y-%m-%dT%H:%M:%S");
            let nanosecond = at.as_nanosecond().rem_euclid(1_000_000_000);
            let digits_of_second = format!("{nanosecond:09}");
            let fraction = format!(".{}", digits_of_second.get(..digits).unwrap_or_default());
            let sign = if offset_minutes < 0 { '-' } else { '+' };
            let (hours, minutes) = (offset_minutes.abs() / 60, offset_minutes.abs() % 60);
            let offset_text = match style {
                0 if offset_minutes == 0 => "Z".to_owned(),
                0 | 1 => format!("{sign}{hours:02}:{minutes:02}"),
                _ => format!("{sign}{hours:02}{minutes:02}"),
            };
            (format!("{clock}{fraction}{offset_text}"), at)
        })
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

/// Instants at the edges of the range, a leap day, the epoch and a fraction of every length.
const INSTANTS: [&str; 9] = [
    "0001-01-01T00:00:00Z",
    "1969-12-31T23:59:59.999Z",
    "1970-01-01T00:00:00Z",
    "2000-02-29T23:59:59.001Z",
    "2024-05-01T12:34:56.789Z",
    "2024-12-31T23:59:59.999Z",
    "2038-01-19T03:14:07Z",
    "9999-12-30T21:59:59.999Z",
    "2024-05-01T00:00:00.500Z",
];

#[test]
fn a_written_instant_reads_back_and_every_form_of_it_reads_equal() {
    for text in INSTANTS {
        let at: DateTime = text.parse().expect(text);
        assert_eq!(at.to_string(), text);
        let json = serde_json::to_string(&at).expect("writes");
        assert_eq!(serde_json::from_str::<DateTime>(&json).expect("reads"), at);
        let utc = at.timestamp();
        for offset_seconds in [
            0,
            3600,
            -3600,
            5400,
            -(7 * 3600 + 1800),
            23 * 3600 + 59 * 60,
        ] {
            let Ok(offset) = jiff::tz::Offset::from_seconds(offset_seconds) else {
                continue;
            };
            let local = offset
                .to_datetime(utc)
                .strftime("%Y-%m-%dT%H:%M:%S%.3f")
                .to_string();
            let sign = if offset_seconds < 0 { '-' } else { '+' };
            let (hours, minutes) = (offset_seconds.abs() / 3600, offset_seconds.abs() / 60 % 60);
            for form in [
                format!("{local}{sign}{hours:02}:{minutes:02}"),
                format!("{local}{sign}{hours:02}{minutes:02}"),
            ] {
                // Years before 1 and after 9999 in local time are outside both forms.
                if let Ok(read) = form.parse::<DateTime>() {
                    assert_eq!(read, at, "{form}");
                }
            }
        }
        let basic = format!("{}+0000", text.trim_end_matches('Z'));
        assert_eq!(basic.parse::<DateTime>(), Ok(at), "{basic}");
    }
}

proptest! {
    #[test]
    fn writing_then_reading_returns_the_same_instant(at in any_instant()) {
        let value = DateTime::new(at);
        let written = serde_json::to_string(&value)
            .map_err(|e| TestCaseError::fail(format!("{e}")))?;
        let read: DateTime = serde_json::from_str(&written)
            .map_err(|e| TestCaseError::fail(format!("{written}: {e}")))?;
        prop_assert_eq!(read, value);
        prop_assert_eq!(read.timestamp(), value.timestamp());
        let displayed: DateTime = value.to_string().parse()
            .map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(displayed, value);
    }

    #[test]
    fn every_read_form_of_an_instant_reads_to_that_instant((text, at) in read_form()) {
        let read: DateTime = text.parse()
            .map_err(|e| TestCaseError::fail(format!("{text}: {e}")))?;
        prop_assert_eq!(read, DateTime::new(at), "{}", text);
        let utc = read.to_string();
        prop_assert_eq!(utc.parse::<DateTime>(), Ok(read));
    }
}
