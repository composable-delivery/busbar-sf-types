//! [`TemporalValue`], the value of a field declared as a JavaScript `Date`.

use jiff::civil::{Date, Time};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A calendar date, a timestamp or a time of day, as a field declared with the JavaScript type
/// `Date` holds it.
///
/// Salesforce's WSDL distinguishes `xsd:date`, `xsd:dateTime` and `xsd:time`, but the
/// TypeScript [declarations](crate#terms) write all three as `Date`, so a field may hold any of them. The
/// text is read as:
///
/// - a calendar date when it is exactly `YYYY-MM-DD`, such as `2024-01-15`;
/// - a time of day when it is `HH:MM:SS`, with optional fractional seconds and an optional
///   offset written `Z`, `+HH:MM` or `+HHMM`, such as the `08:00:00.000Z` of a business hours
///   entry;
/// - otherwise a timestamp, in any form [`jiff::Timestamp`] parses: a date, a time with
///   optional fractional seconds, and an offset written `Z`, `+HH:MM` or `+HHMM`, such as
///   Salesforce's `2024-01-15T10:30:00.000+0000`.
///
/// A date and time without an offset (`2024-01-15T10:30:00`) is none of them, and is refused.
///
/// The value is written back exactly as it was read, so a round trip through JSON or XML
/// does not change the text. Two values are equal when they hold the same date, or the same
/// timestamp or time of day written the same way: `...+0000` and `...Z` are the same instant
/// but not equal values. A value made from a [`Timestamp`] is written in jiff's RFC 3339 form,
/// and one made from a [`Time`] as jiff writes it, without an offset.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::temporal_value::TemporalValue;
///
/// let stamp: TemporalValue = "2024-01-15T10:30:00.000+0000".parse()?;
/// assert_eq!(stamp.timestamp(), Some("2024-01-15T10:30:00Z".parse()?));
/// assert_eq!(stamp.to_string(), "2024-01-15T10:30:00.000+0000");
///
/// let day: TemporalValue = "2024-01-15".parse()?;
/// assert_eq!(day.date(), Some(jiff::civil::date(2024, 1, 15)));
/// assert_eq!(day.to_string(), "2024-01-15");
///
/// let opening: TemporalValue = "08:00:00.000Z".parse()?;
/// assert_eq!(opening.time(), Some(jiff::civil::time(8, 0, 0, 0)));
/// assert_eq!(opening.to_string(), "08:00:00.000Z");
///
/// assert!("2024-01-15T10:30:00".parse::<TemporalValue>().is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TemporalValue(Value);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Value {
    Date(Date),
    Timestamp {
        timestamp: Timestamp,
        text: Box<str>,
    },
    Time {
        time: Time,
        text: Box<str>,
    },
}

impl TemporalValue {
    /// Returns the calendar date, when the value is one.
    #[must_use]
    pub fn date(&self) -> Option<Date> {
        match &self.0 {
            Value::Date(date) => Some(*date),
            Value::Timestamp { .. } | Value::Time { .. } => None,
        }
    }

    /// Returns the timestamp, when the value is one.
    #[must_use]
    pub fn timestamp(&self) -> Option<Timestamp> {
        match &self.0 {
            Value::Timestamp { timestamp, .. } => Some(*timestamp),
            Value::Date(_) | Value::Time { .. } => None,
        }
    }

    /// Returns the time of day as it is written, when the value is one.
    ///
    /// An offset written after the time is not applied: `08:00:00.000Z` and
    /// `08:00:00.000+02:00` are both eight o'clock. Salesforce writes the times of a business
    /// hours entry with `Z` and reads them in the time zone the entry names.
    #[must_use]
    pub fn time(&self) -> Option<Time> {
        match &self.0 {
            Value::Time { time, .. } => Some(*time),
            Value::Date(_) | Value::Timestamp { .. } => None,
        }
    }
}

/// Whether `text` is two ASCII digits.
fn is_two_digits(text: &str) -> bool {
    text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Returns `text` without the offset that ends it, written `Z`, `+HH:MM`, `+HHMM` or with `-`
/// for `+`. Text that ends in no offset is returned whole.
fn without_offset(text: &str) -> &str {
    if let Some(clock) = text.strip_suffix('Z') {
        return clock;
    }
    let Some(sign) = text.rfind(['+', '-']) else {
        return text;
    };
    let (clock, offset) = text.split_at(sign);
    let digits = &offset[1..];
    let (hours, minutes) = match digits.len() {
        5 if digits.as_bytes()[2] == b':' => (&digits[..2], &digits[3..]),
        4 if digits.is_ascii() => digits.split_at(2),
        _ => return text,
    };
    if is_two_digits(hours) && is_two_digits(minutes) {
        clock
    } else {
        text
    }
}

/// Reads a time of day written `HH:MM:SS`, with optional fractional seconds and an optional
/// offset.
fn time_of_day(text: &str) -> Option<Time> {
    let clock = without_offset(text);
    let (whole, fraction) = match clock.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (clock, None),
    };
    // jiff also reads forms that are no time of XML Schema, such as `T10:30` and `1030`, and
    // a time with a date before it.
    let mut parts = whole.split(':');
    let shaped = parts
        .by_ref()
        .take(3)
        .filter(|part| is_two_digits(part))
        .count()
        == 3
        && parts.next().is_none()
        && fraction.is_none_or(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        });
    if shaped {
        clock.parse().ok()
    } else {
        None
    }
}

impl FromStr for TemporalValue {
    type Err = ParseTemporalValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Ok(date) = text.parse::<Date>() {
            if date.to_string() == text {
                return Ok(Self(Value::Date(date)));
            }
        }
        if let Some(time) = time_of_day(text) {
            return Ok(Self(Value::Time {
                time,
                text: text.into(),
            }));
        }
        text.parse::<Timestamp>()
            .map(|timestamp| {
                Self(Value::Timestamp {
                    timestamp,
                    text: text.into(),
                })
            })
            .map_err(|_| ParseTemporalValueError { text: text.into() })
    }
}

impl fmt::Display for TemporalValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Value::Date(date) => write!(f, "{date}"),
            Value::Timestamp { text, .. } | Value::Time { text, .. } => f.write_str(text),
        }
    }
}

impl From<Date> for TemporalValue {
    fn from(date: Date) -> Self {
        Self(Value::Date(date))
    }
}

impl From<Timestamp> for TemporalValue {
    fn from(timestamp: Timestamp) -> Self {
        Self(Value::Timestamp {
            timestamp,
            text: timestamp.to_string().into(),
        })
    }
}

impl From<Time> for TemporalValue {
    fn from(time: Time) -> Self {
        Self(Value::Time {
            time,
            text: time.to_string().into(),
        })
    }
}

impl TryFrom<String> for TemporalValue {
    type Error = ParseTemporalValueError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<TemporalValue> for String {
    fn from(value: TemporalValue) -> Self {
        value.to_string()
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for TemporalValue {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TemporalValue".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A calendar date `YYYY-MM-DD`; a timestamp with an offset `Z`, `+HH:MM` or `+HHMM`, such as `2024-01-15T10:30:00.000+0000`; or a time of day `HH:MM:SS` with optional fractional seconds and an optional offset, such as `08:00:00.000Z`.",
            "anyOf": [
                { "pattern": "^\\d{4}-\\d{2}-\\d{2}$" },
                { "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}(:\\d{2}(\\.\\d+)?)?(Z|[+-]\\d{2}:?\\d{2})$" },
                { "pattern": "^\\d{2}:\\d{2}:\\d{2}(\\.\\d+)?(Z|[+-]\\d{2}:?\\d{2})?$" }
            ]
        })
    }
}

/// The error of reading a [`TemporalValue`] from text that is not a calendar date, a
/// timestamp with an offset or a time of day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseTemporalValueError {
    text: Box<str>,
}

impl ParseTemporalValueError {
    /// Returns the text that was given.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for ParseTemporalValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a date `YYYY-MM-DD`, a timestamp with an offset or a time of day `HH:MM:SS`",
            self.text
        )
    }
}

impl std::error::Error for ParseTemporalValueError {}
