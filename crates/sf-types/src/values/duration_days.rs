//! [`DurationDays`], the number of days a scratch org lives.

use std::fmt;

/// The number of days, [`DurationDays::MIN`] to [`DurationDays::MAX`] (1 to 30), until a
/// scratch org expires: `ScratchOrgInfo.DurationDays`.
///
/// Salesforce counts a scratch org's life in whole days, so the type holds a whole number of
/// days, not a [`std::time::Duration`]. Its JSON form is the number, and its JSON Schema is an
/// integer from 1 to 30.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::DurationDays;
///
/// let days = DurationDays::new(7)?;
/// assert_eq!(days.get(), 7);
/// assert!(DurationDays::new(0).is_err());
/// assert!(serde_json::from_str::<DurationDays>("31").is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "u8", into = "u8")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schemars",
    schemars(extend("minimum" = DurationDays::MIN, "maximum" = DurationDays::MAX))
)]
pub struct DurationDays {
    days: u8,
}

impl DurationDays {
    /// The shortest life of a scratch org: 1 day.
    pub const MIN: u8 = 1;

    /// The longest life of a scratch org: 30 days.
    pub const MAX: u8 = 30;

    /// Returns `days` as a scratch org's life.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::DurationDays;
    ///
    /// assert_eq!(DurationDays::new(30)?.get(), 30);
    /// # Ok::<(), busbar_sf_types::values::DurationDaysOutOfRange>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`DurationDaysOutOfRange`] when `days` is not from 1 to 30.
    pub fn new(days: u8) -> Result<Self, DurationDaysOutOfRange> {
        if (Self::MIN..=Self::MAX).contains(&days) {
            Ok(Self { days })
        } else {
            Err(DurationDaysOutOfRange { days })
        }
    }

    /// Returns the number of days.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::DurationDays;
    ///
    /// assert_eq!(DurationDays::new(1)?.get(), 1);
    /// # Ok::<(), busbar_sf_types::values::DurationDaysOutOfRange>(())
    /// ```
    #[must_use]
    pub fn get(self) -> u8 {
        self.days
    }
}

impl TryFrom<u8> for DurationDays {
    type Error = DurationDaysOutOfRange;

    fn try_from(days: u8) -> Result<Self, Self::Error> {
        Self::new(days)
    }
}

impl From<DurationDays> for u8 {
    fn from(days: DurationDays) -> Self {
        days.days
    }
}

impl From<DurationDays> for i32 {
    /// Returns the number of days as the `int` the `NewScratchOrgInfo.duration_days` field holds.
    fn from(days: DurationDays) -> Self {
        i32::from(days.days)
    }
}

impl fmt::Display for DurationDays {
    /// Writes the number of days.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.days)
    }
}

/// An error returned when a number of days is not from 1 to 30.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::DurationDays;
///
/// assert_eq!(DurationDays::new(31).unwrap_err().days, 31);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("a scratch org lives 1 to 30 days")]
pub struct DurationDaysOutOfRange {
    /// The number that was refused.
    pub days: u8,
}
