//! [`DurationDays`]: 1 to 30, as a number.

use busbar_sf_types::values::{DurationDays, DurationDaysOutOfRange};
use serde_json::json;

#[test]
fn the_bounds_are_accepted_and_one_beyond_each_is_refused() {
    assert_eq!((DurationDays::MIN, DurationDays::MAX), (1, 30));
    for days in [1, 2, 29, 30] {
        let value = DurationDays::new(days).expect("in range");
        assert_eq!(value.get(), days);
        assert_eq!(u8::from(value), days);
        assert_eq!(i32::from(value), i32::from(days));
        assert_eq!(value.to_string(), days.to_string());
        assert_eq!(DurationDays::try_from(days), Ok(value));
    }
    for days in [0, 31, u8::MAX] {
        assert_eq!(
            DurationDays::new(days),
            Err(DurationDaysOutOfRange { days })
        );
        assert_eq!(
            DurationDays::try_from(days),
            Err(DurationDaysOutOfRange { days })
        );
    }
    assert_eq!(
        DurationDaysOutOfRange { days: 31 }.to_string(),
        "a scratch org lives 1 to 30 days"
    );
}

#[test]
fn its_json_form_is_the_number() {
    let value = DurationDays::new(7).expect("in range");
    assert_eq!(serde_json::to_value(value).expect("writes"), json!(7));
    assert_eq!(
        serde_json::from_value::<DurationDays>(json!(7)).ok(),
        Some(value)
    );
    for refused in [
        json!(0),
        json!(31),
        json!(-1),
        json!(256),
        json!("7"),
        json!(7.5),
    ] {
        assert!(
            serde_json::from_value::<DurationDays>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[cfg(feature = "schemars")]
#[test]
fn its_schema_is_an_integer_from_1_to_30() {
    let schema = serde_json::to_value(schemars::schema_for!(DurationDays)).expect("serializes");
    assert_eq!(schema["type"], "integer", "{schema}");
    assert_eq!(schema["minimum"], 1, "{schema}");
    assert_eq!(schema["maximum"], 30, "{schema}");
}
