//! [`Formula`], one formula of the platform's formula language.

/// One formula of the platform's formula language, such as `Amount > 1000`.
///
/// This type accepts every text and does not parse it: this crate has no grammar of the
/// formula language, so the type states what the text is without checking it. A literal such
/// as `"New"` or `0` is a formula.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::Formula;
///
/// let formula = Formula::from("ISBLANK(Email)");
/// assert_eq!(formula.as_str(), "ISBLANK(Email)");
/// assert_eq!(formula, "ISBLANK(Email)");
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Formula {
    text: String,
}

super::text_type!(Formula);

impl std::str::FromStr for Formula {
    type Err = std::convert::Infallible;

    /// Returns the formula that holds `text`; every text is accepted.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(text))
    }
}

impl From<String> for Formula {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl From<&str> for Formula {
    fn from(text: &str) -> Self {
        Self {
            text: text.to_owned(),
        }
    }
}
