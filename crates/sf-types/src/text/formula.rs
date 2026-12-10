//! [`Formula`], one formula of the platform's formula language.

/// One formula of the platform's formula language, such as `Amount > 1000`.
///
/// The value holds the text a document wrote and refuses none: it does not parse the formula.
/// A literal such as `"New"` or `0` is a formula.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::Formula;
///
/// let formula = Formula::from("ISBLANK(Email)");
/// assert_eq!(formula.as_str(), "ISBLANK(Email)");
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

text_type!(Formula);
