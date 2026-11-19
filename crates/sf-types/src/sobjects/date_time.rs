//! [`DateTime`], the value of a `datetime` field.

use std::fmt;
use std::str::FromStr;

/// The value of a `datetime` field: an instant to the millisecond, such as
/// `PermissionSetAssignment.SystemModstamp`.
///
/// Salesforce writes it as `2024-05-01T12:34:56.000+0000`. This type reads that form and
/// every form [`jiff::Timestamp`] parses, and writes RFC 3339 in UTC:
///
/// | Fraction of the second | Written |
/// |---|---|
/// | zero | no fraction: `2024-05-01T12:34:56Z` |
/// | not zero | exactly three digits, the milliseconds: `2024-05-01T12:34:56.789Z` |
///
/// The value holds milliseconds, the describe's precision. Anything finer, read or given to
/// [`new`](Self::new), is **truncated** to the earlier millisecond, never refused. That
/// Salesforce accepts the written form on create and update is to be confirmed.
///
/// Its JSON Schema is a string of format `date-time`.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::DateTime;
///
/// let at: DateTime = serde_json::from_str("\"2024-05-01T12:34:56.000+0000\"")?;
/// assert_eq!(serde_json::to_string(&at)?, "\"2024-05-01T12:34:56Z\"");
/// let at: DateTime = serde_json::from_str("\"2024-05-01T12:34:56.5+0000\"")?;
/// assert_eq!(serde_json::to_string(&at)?, "\"2024-05-01T12:34:56.500Z\"");
/// let at: DateTime = serde_json::from_str("\"2024-05-01T12:34:56.789999Z\"")?;
/// assert_eq!(at.to_string(), "2024-05-01T12:34:56.789Z");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct DateTime {
    timestamp: jiff::Timestamp,
}

impl DateTime {
    /// Returns the instant `timestamp`, truncated to the earlier millisecond.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::sobjects::DateTime;
    ///
    /// let at = DateTime::new("2024-05-01T12:34:56.123456Z".parse().expect("an instant"));
    /// assert_eq!(at.to_string(), "2024-05-01T12:34:56.123Z");
    /// ```
    #[must_use]
    pub fn new(timestamp: jiff::Timestamp) -> Self {
        let nanosecond = timestamp.as_nanosecond();
        let truncated = nanosecond - nanosecond.rem_euclid(NANOSECONDS_PER_MILLISECOND);
        // `truncated` lies between `jiff::Timestamp::MIN`, a whole second, and `timestamp`, so
        // jiff accepts it; `MIN` stands in for the refusal that cannot happen, and it too has
        // no fraction finer than a millisecond.
        let timestamp = jiff::Timestamp::from_nanosecond(truncated).unwrap_or(jiff::Timestamp::MIN);
        Self { timestamp }
    }

    /// Returns the instant.
    #[must_use]
    pub fn timestamp(&self) -> jiff::Timestamp {
        self.timestamp
    }
}

impl fmt::Debug for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DateTime").field(&self.to_string()).finish()
    }
}

impl fmt::Display for DateTime {
    /// Writes RFC 3339 in UTC, with three fraction digits when the millisecond is not zero.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.timestamp.strftime("%Y-%m-%dT%H:%M:%S");
        let millisecond = self
            .timestamp
            .as_nanosecond()
            .rem_euclid(NANOSECONDS_PER_SECOND)
            / NANOSECONDS_PER_MILLISECOND;
        if millisecond == 0 {
            write!(f, "{seconds}Z")
        } else {
            write!(f, "{seconds}.{millisecond:03}Z")
        }
    }
}

impl FromStr for DateTime {
    type Err = ParseDateTimeError;

    /// Parses any form [`jiff::Timestamp`] parses, such as `2024-05-01T12:34:56.000+0000`,
    /// and truncates it to the earlier millisecond.
    ///
    /// # Errors
    ///
    /// Returns [`ParseDateTimeError`] when [`jiff::Timestamp`] does not parse `text`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse::<jiff::Timestamp>()
            .map(Self::new)
            .map_err(|_| ParseDateTimeError)
    }
}

/// The nanoseconds in a millisecond.
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

/// The nanoseconds in a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

impl TryFrom<String> for DateTime {
    type Error = ParseDateTimeError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<DateTime> for String {
    fn from(at: DateTime) -> Self {
        at.to_string()
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for DateTime {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DateTime".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "format": "date-time",
        })
    }
}

/// An error returned when text is not an instant [`jiff::Timestamp`] parses.
///
/// It does not hold the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("an instant is written as RFC 3339, such as 2024-05-01T12:34:56.000+0000")]
pub struct ParseDateTimeError;
