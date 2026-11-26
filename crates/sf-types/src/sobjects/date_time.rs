//! [`DateTime`], the value of a `datetime` field.

use std::fmt;
use std::str::FromStr;

/// The value of a `datetime` field: an instant to the millisecond, such as
/// `PermissionSetAssignment.SystemModstamp`.
///
/// Salesforce's REST API writes it as `2024-05-01T12:34:56.000+0000`, and accepts both that
/// form and the RFC 3339 form `2024-05-01T12:34:56Z` on input for a `dateTime` field.
///
/// # Read forms
///
/// The text is a date `YYYY-MM-DD`, an upper-case `T`, a time `hh:mm:ss` with an optional
/// fraction of 1 to 9 digits, and an offset, which is one of:
///
/// | Offset | Form |
/// |---|---|
/// | `Z` | RFC 3339 UTC |
/// | `+hh:mm`, `-hh:mm` | RFC 3339 numeric offset |
/// | `+hhmm`, `-hhmm` | Salesforce's basic offset, such as `+0000` or `-0730` |
///
/// Any other text is refused, including a lower-case `t` or `z`, a space for the `T`, a
/// missing offset, an offset of only hours and a calendar value out of range. The text of
/// [`DATE_TIME_PATTERN`] is these forms.
///
/// # Written form
///
/// One form: RFC 3339 in UTC.
///
/// | Fraction of the second | Written |
/// |---|---|
/// | zero | no fraction: `2024-05-01T12:34:56Z` |
/// | not zero | exactly three digits, the milliseconds: `2024-05-01T12:34:56.789Z` |
///
/// The value holds milliseconds, the describe's precision. Anything finer, read or given to
/// [`new`](Self::new), is **truncated** to the earlier millisecond, never refused.
///
/// # JSON Schema
///
/// The schema is a string with the pattern [`DATE_TIME_PATTERN`], which matches every text
/// this type reads and every text it writes. It carries no `date-time` format because that
/// format is RFC 3339, which refuses the basic offset `+0000` that the type reads. The pattern
/// does not check that the date and time exist; the reader does.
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

    /// Parses the read forms in the type's documentation, such as `2024-05-01T12:34:56.000+0000`
    /// or `2024-05-01T12:34:56Z`, and truncates the instant to the earlier millisecond.
    ///
    /// # Errors
    ///
    /// Returns [`ParseDateTimeError`] when `text` is not one of the read forms or names a date
    /// or time that does not exist.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if !has_read_form(text) {
            return Err(ParseDateTimeError);
        }
        text.parse::<jiff::Timestamp>()
            .map(Self::new)
            .map_err(|_| ParseDateTimeError)
    }
}

/// The JSON Schema pattern of [`DateTime`]: the forms it reads and writes.
///
/// It matches the shape only; `2024-13-45T99:99:99Z` matches and is refused by the reader.
pub const DATE_TIME_PATTERN: &str = r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{1,9})?(Z|[+-][0-9]{2}(:[0-9]{2}|[0-9]{2}))$";

/// Whether `text` has the shape [`DATE_TIME_PATTERN`] describes.
fn has_read_form(text: &str) -> bool {
    let Some((date, time)) = text.split_once('T') else {
        return false;
    };
    let Some(offset_start) = time.find(['Z', '+', '-']) else {
        return false;
    };
    let Some((clock, offset)) = time.split_at_checked(offset_start) else {
        return false;
    };
    has_date_form(date) && has_clock_form(clock) && has_offset_form(offset)
}

/// Whether `text` is `YYYY-MM-DD`.
fn has_date_form(text: &str) -> bool {
    has_digit_groups(text, '-', &[4, 2, 2])
}

/// Whether `text` is `hh:mm:ss`, with a fraction of 1 to 9 digits after a `.`.
fn has_clock_form(text: &str) -> bool {
    let (seconds, fraction) = match text.split_once('.') {
        Some((seconds, fraction)) => (seconds, Some(fraction)),
        None => (text, None),
    };
    has_digit_groups(seconds, ':', &[2, 2, 2])
        && fraction.is_none_or(|digits| {
            (1..=MAX_FRACTION_DIGITS).contains(&digits.len())
                && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Whether `text` is `Z`, `+hh:mm`, `-hh:mm`, `+hhmm` or `-hhmm`.
fn has_offset_form(text: &str) -> bool {
    if text == "Z" {
        return true;
    }
    let Some(digits) = text.strip_prefix(['+', '-']) else {
        return false;
    };
    has_digit_groups(digits, ':', &[2, 2]) || has_digit_groups(digits, ':', &[4])
}

/// Whether `text`, split at `separator`, has exactly the groups of ASCII digits whose lengths
/// `lengths` gives.
fn has_digit_groups(text: &str, separator: char, lengths: &[usize]) -> bool {
    let mut groups = text.split(separator);
    lengths.iter().all(|&length| {
        groups
            .next()
            .is_some_and(|group| group.len() == length && group.bytes().all(|b| b.is_ascii_digit()))
    }) && groups.next().is_none()
}

/// The most fraction digits a read accepts, the most [`jiff::Timestamp`] parses.
const MAX_FRACTION_DIGITS: usize = 9;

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
            "pattern": DATE_TIME_PATTERN,
        })
    }
}

/// An error returned when text is not one of the read forms of a [`DateTime`].
///
/// It does not hold the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("an instant is written as RFC 3339 or with a basic offset, such as 2024-05-01T12:34:56.000+0000")]
pub struct ParseDateTimeError;
