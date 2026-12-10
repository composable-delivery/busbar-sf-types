//! [`TimeOfDay`], the value of a `time` field, and [`TIME_OF_DAY_PATTERN`].

use std::fmt;
use std::str::FromStr;

/// The JSON Schema pattern of a [`TimeOfDay`]: `hh:mm:ss.sssZ`, hours `00` to `23`.
///
/// [`TimeOfDay`]'s [`FromStr`] accepts exactly the texts that match it.
pub const TIME_OF_DAY_PATTERN: &str = r"^([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\.[0-9]{3}Z$";

/// The value of a `time` field: a time of day to the millisecond, such as
/// `BusinessHours.MondayStartTime`.
///
/// Salesforce writes it as `hh:mm:ss.sssZ`, such as `08:30:00.000Z`. The trailing `Z` is part
/// of the wire form and carries no zone: the value is a time of day with no date and no
/// offset, so it is held as a [`jiff::civil::Time`]. That reading of the `Z` is **to be
/// confirmed** against the Salesforce documentation.
///
/// It reads and writes that text through [`FromStr`] and [`Display`](fmt::Display), and its
/// JSON Schema is a string with the pattern [`TIME_OF_DAY_PATTERN`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::TimeOfDay;
///
/// let start: TimeOfDay = serde_json::from_str("\"08:30:00.000Z\"")?;
/// assert_eq!(start.time(), jiff::civil::time(8, 30, 0, 0));
/// assert_eq!(serde_json::to_string(&start)?, "\"08:30:00.000Z\"");
/// assert!(serde_json::from_str::<TimeOfDay>("\"08:30:00\"").is_err());
/// assert!(serde_json::from_str::<TimeOfDay>("\"24:00:00.000Z\"").is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
pub struct TimeOfDay {
    time: jiff::civil::Time,
}

impl TimeOfDay {
    /// Returns the time of day `time`, truncated to the millisecond, the precision of the
    /// wire form; so a value made here equals the one read back after a write.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::sobjects::TimeOfDay;
    ///
    /// let time = TimeOfDay::new(jiff::civil::time(17, 0, 0, 123_456_789));
    /// assert_eq!(time.to_string(), "17:00:00.123Z");
    /// ```
    #[must_use]
    pub fn new(time: jiff::civil::Time) -> Self {
        let millisecond = i32::from(time.millisecond());
        Self {
            time: jiff::civil::time(
                time.hour(),
                time.minute(),
                time.second(),
                millisecond * 1_000_000,
            ),
        }
    }

    /// Returns the time of day.
    #[must_use]
    pub fn time(&self) -> jiff::civil::Time {
        self.time
    }
}

impl fmt::Debug for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("TimeOfDay").field(&self.to_string()).finish()
    }
}

impl fmt::Display for TimeOfDay {
    /// Writes the wire form, `hh:mm:ss.sssZ`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let time = self.time;
        write!(
            f,
            "{:02}:{:02}:{:02}.{:03}Z",
            time.hour(),
            time.minute(),
            time.second(),
            time.millisecond()
        )
    }
}

impl FromStr for TimeOfDay {
    type Err = ParseTimeOfDayError;

    /// Parses the wire form, `hh:mm:ss.sssZ`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseTimeOfDayError`] when `text` does not match [`TIME_OF_DAY_PATTERN`].
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = text.as_bytes();
        let [h1, h2, b':', m1, m2, b':', s1, s2, b'.', f1, f2, f3, b'Z'] = *bytes else {
            return Err(ParseTimeOfDayError);
        };
        let digits = [h1, h2, m1, m2, s1, s2, f1, f2, f3];
        if !digits.iter().all(u8::is_ascii_digit) {
            return Err(ParseTimeOfDayError);
        }
        let number = |high: u8, low: u8| i8::try_from((high - b'0') * 10 + (low - b'0'));
        let (Ok(hour), Ok(minute), Ok(second)) = (number(h1, h2), number(m1, m2), number(s1, s2))
        else {
            return Err(ParseTimeOfDayError);
        };
        if hour > 23 || minute > 59 || second > 59 {
            return Err(ParseTimeOfDayError);
        }
        let millisecond =
            i32::from(f1 - b'0') * 100 + i32::from(f2 - b'0') * 10 + i32::from(f3 - b'0');
        let time = jiff::civil::Time::new(hour, minute, second, millisecond * 1_000_000)
            .map_err(|_| ParseTimeOfDayError)?;
        Ok(Self { time })
    }
}

impl TryFrom<String> for TimeOfDay {
    type Error = ParseTimeOfDayError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<TimeOfDay> for String {
    fn from(time: TimeOfDay) -> Self {
        time.to_string()
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for TimeOfDay {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TimeOfDay".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": TIME_OF_DAY_PATTERN,
        })
    }
}

/// An error returned when text is not a time of day in the form `hh:mm:ss.sssZ`.
///
/// It does not hold the text.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::{ParseTimeOfDayError, TimeOfDay};
///
/// assert_eq!("8:30".parse::<TimeOfDay>(), Err(ParseTimeOfDayError));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("a time of day is written hh:mm:ss.sssZ")]
pub struct ParseTimeOfDayError;
