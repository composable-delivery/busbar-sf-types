//! [`OrgName`], the company name of a scratch org.

use std::fmt;
use std::str::FromStr;

use super::{TextPattern, CONTROL_OR_FORMAT_CHARACTER_PATTERN};

/// The company name of an org, such as a scratch org's `OrgName`.
///
/// This type accepts text of 1 to [`OrgName::MAX_CHARS`] characters of ASCII letters, digits,
/// space, `_`, `.` and `-`, that starts with a letter or digit and does not end with a space
/// ([`ORG_NAME_PATTERN`]). It refuses every control and format character (Unicode categories
/// `Cc` and `Cf`), every other character, non-ASCII ones among them, and a leading or trailing
/// space. The limit of 80 characters is the length of the `Organization` object's `Name` field.
///
/// The rule is the stricter of two: the framework's earlier name type allowed only these ASCII
/// characters, and this crate's earlier rule allowed any text with no `Cc` or `Cf` character.
/// To be confirmed: may be widened with a citation of Salesforce's documentation of
/// `ScratchOrgInfo.OrgName`.
///
/// Its [`FromStr`] accepts exactly the texts of at most 80 characters that [`ORG_NAME_PATTERN`]
/// matches, by the rule of [`TextPattern`], and its JSON Schema is a string of 1 to 80
/// characters with that pattern.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::OrgName;
///
/// let name: OrgName = "Example Corp".parse()?;
/// assert_eq!(name.as_str(), "Example Corp");
/// assert!("   ".parse::<OrgName>().is_err());
/// assert!("Café".parse::<OrgName>().is_err());
/// assert!(" Example".parse::<OrgName>().is_err());
/// # Ok::<(), busbar_sf_types::values::ParseOrgNameError>(())
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schemars",
    schemars(extend(
        "pattern" = ORG_NAME_PATTERN,
        "minLength" = 1,
        "maxLength" = OrgName::MAX_CHARS
    ))
)]
pub struct OrgName {
    text: String,
}

/// The JSON Schema pattern of an [`OrgName`]: an ASCII letter or digit, then ASCII letters,
/// digits, spaces, `_`, `.` and `-`, not ending with a space. With `maxLength` 80, it is the
/// grammar of [`OrgName`]'s [`FromStr`], by the rule of [`TextPattern`].
pub const ORG_NAME_PATTERN: &str = r"^[A-Za-z0-9](?:[A-Za-z0-9 _.-]*[A-Za-z0-9_.-])?$";

/// The grammar [`OrgName`]'s [`FromStr`] checks.
static ORG_NAME: TextPattern = TextPattern::new(ORG_NAME_PATTERN);

/// A character of category `Cc` or `Cf`, which [`OrgName`] refuses with
/// [`ParseOrgNameError::Control`].
static CONTROL_OR_FORMAT: TextPattern = TextPattern::new(CONTROL_OR_FORMAT_CHARACTER_PATTERN);

impl OrgName {
    /// The longest company name, in characters: 80.
    pub const MAX_CHARS: usize = 80;

    /// Returns the name's text.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::OrgName;
    ///
    /// let name: OrgName = "Example Corp".parse()?;
    /// assert_eq!(name.as_str(), "Example Corp");
    /// # Ok::<(), busbar_sf_types::values::ParseOrgNameError>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl FromStr for OrgName {
    type Err = ParseOrgNameError;

    /// Parses the grammar [`OrgName`] states.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.chars().count() > Self::MAX_CHARS {
            return Err(ParseOrgNameError::TooLong);
        }
        if CONTROL_OR_FORMAT.is_match(text) {
            return Err(ParseOrgNameError::Control);
        }
        if text.chars().all(char::is_whitespace) {
            return Err(ParseOrgNameError::Blank);
        }
        if !ORG_NAME.is_match(text) {
            return Err(ParseOrgNameError::Disallowed);
        }
        Ok(Self {
            text: text.to_owned(),
        })
    }
}

impl TryFrom<String> for OrgName {
    type Error = ParseOrgNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<OrgName> for String {
    fn from(name: OrgName) -> Self {
        name.text
    }
}

impl fmt::Display for OrgName {
    /// Writes the name as given.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// An error returned when text is not an [`OrgName`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::{OrgName, ParseOrgNameError};
///
/// assert_eq!("".parse::<OrgName>(), Err(ParseOrgNameError::Blank));
/// assert_eq!("CI\u{80}".parse::<OrgName>(), Err(ParseOrgNameError::Control));
/// assert_eq!("CI!".parse::<OrgName>(), Err(ParseOrgNameError::Disallowed));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ParseOrgNameError {
    /// The text is longer than [`OrgName::MAX_CHARS`] characters.
    #[error("the org name is longer than 80 characters")]
    TooLong,
    /// The text is empty or holds only white space.
    #[error("the org name is blank")]
    Blank,
    /// The text holds a character of category `Cc` or `Cf`, such as a tab, U+0080 or U+FEFF.
    #[error("the org name holds a control or format character")]
    Control,
    /// The text holds a character [`ORG_NAME_PATTERN`] does not allow, or a leading or trailing
    /// space.
    #[error("the org name holds a character or a leading or trailing space its rule refuses")]
    Disallowed,
}
