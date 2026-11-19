//! [`DateOrTimestamp`], the value of a field declared as a JavaScript `Date`.

use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A calendar date or a timestamp, as a field declared with the JavaScript type `Date` holds
/// it.
///
/// Salesforce's WSDL distinguishes `xsd:date` from `xsd:dateTime`, but the TypeScript
/// declarations write both as `Date`, so a field may hold either. The text is read as:
///
/// - a calendar date when it is exactly `YYYY-MM-DD`, such as `2024-01-15`;
/// - otherwise a timestamp, in any form [`jiff::Timestamp`] parses: a date, a time with
///   optional fractional seconds, and an offset written `Z`, `+HH:MM` or `+HHMM`, such as
///   Salesforce's `2024-01-15T10:30:00.000+0000`.
///
/// A date and time without an offset (`2024-01-15T10:30:00`) is neither, and is refused.
///
/// The value is written back exactly as it was read, so a round trip through JSON or XML
/// does not change the text. Two values are equal when they hold the same date, or the same
/// timestamp written the same way: `...+0000` and `...Z` are the same instant but not equal
/// values. A value made from a [`Timestamp`] is written in jiff's RFC 3339 form.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::date_or_timestamp::DateOrTimestamp;
///
/// let stamp: DateOrTimestamp = "2024-01-15T10:30:00.000+0000".parse()?;
/// assert_eq!(stamp.timestamp(), Some("2024-01-15T10:30:00Z".parse()?));
/// assert_eq!(stamp.to_string(), "2024-01-15T10:30:00.000+0000");
///
/// let day: DateOrTimestamp = "2024-01-15".parse()?;
/// assert_eq!(day.date(), Some(jiff::civil::date(2024, 1, 15)));
/// assert_eq!(day.to_string(), "2024-01-15");
///
/// assert!("2024-01-15T10:30:00".parse::<DateOrTimestamp>().is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DateOrTimestamp(Value);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Value {
    Date(Date),
    Timestamp {
        timestamp: Timestamp,
        text: Box<str>,
    },
}

impl DateOrTimestamp {
    /// Returns the calendar date, when the value is one.
    #[must_use]
    pub fn date(&self) -> Option<Date> {
        match &self.0 {
            Value::Date(date) => Some(*date),
            Value::Timestamp { .. } => None,
        }
    }

    /// Returns the timestamp, when the value is one.
    #[must_use]
    pub fn timestamp(&self) -> Option<Timestamp> {
        match &self.0 {
            Value::Timestamp { timestamp, .. } => Some(*timestamp),
            Value::Date(_) => None,
        }
    }
}

impl FromStr for DateOrTimestamp {
    type Err = ParseDateOrTimestampError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Ok(date) = text.parse::<Date>() {
            if date.to_string() == text {
                return Ok(Self(Value::Date(date)));
            }
        }
        text.parse::<Timestamp>()
            .map(|timestamp| {
                Self(Value::Timestamp {
                    timestamp,
                    text: text.into(),
                })
            })
            .map_err(|_| ParseDateOrTimestampError { text: text.into() })
    }
}

impl fmt::Display for DateOrTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Value::Date(date) => write!(f, "{date}"),
            Value::Timestamp { text, .. } => f.write_str(text),
        }
    }
}

impl From<Date> for DateOrTimestamp {
    fn from(date: Date) -> Self {
        Self(Value::Date(date))
    }
}

impl From<Timestamp> for DateOrTimestamp {
    fn from(timestamp: Timestamp) -> Self {
        Self(Value::Timestamp {
            timestamp,
            text: timestamp.to_string().into(),
        })
    }
}

impl TryFrom<String> for DateOrTimestamp {
    type Error = ParseDateOrTimestampError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<DateOrTimestamp> for String {
    fn from(value: DateOrTimestamp) -> Self {
        value.to_string()
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for DateOrTimestamp {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DateOrTimestamp".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A calendar date `YYYY-MM-DD`, or a timestamp with an offset `Z`, `+HH:MM` or `+HHMM`, such as `2024-01-15T10:30:00.000+0000`.",
            "anyOf": [
                { "pattern": "^\\d{4}-\\d{2}-\\d{2}$" },
                { "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}(:\\d{2}(\\.\\d+)?)?(Z|[+-]\\d{2}:?\\d{2})$" }
            ]
        })
    }
}

/// The error of reading a [`DateOrTimestamp`] from text that is neither a calendar date nor
/// a timestamp with an offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseDateOrTimestampError {
    text: Box<str>,
}

impl ParseDateOrTimestampError {
    /// Returns the text that was given.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for ParseDateOrTimestampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is neither a date `YYYY-MM-DD` nor a timestamp with an offset",
            self.text
        )
    }
}

impl std::error::Error for ParseDateOrTimestampError {}
