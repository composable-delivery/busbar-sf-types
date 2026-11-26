//! [`Username`], a Salesforce user name such as a scratch org's `SignupUsername`.

use std::fmt;
use std::str::FromStr;

use super::{TextPattern, CONTROL_OR_FORMAT_CHARACTER_PATTERN};

/// A Salesforce user name, such as `admin@example.com`.
///
/// Salesforce requires a user name to be in the form of an email address and at most 80
/// characters long. This type accepts text of at most [`Username::MAX_CHARS`] characters of a
/// local part of ASCII letters, digits, `_`, `.`, `+` and `-`, one `@`, and a domain of ASCII
/// letters, digits, `_`, `.` and `-` that holds a `.` and neither starts nor ends with one
/// ([`USERNAME_PATTERN`]). It refuses every control and format character (Unicode categories
/// `Cc` and `Cf`), every space and other character, non-ASCII ones among them, a second `@`,
/// and a domain with no `.`, such as `a@b`.
///
/// The rule is the stricter of two: the framework's earlier user name type allowed only these
/// ASCII characters (and a domain with no `.`), and this crate's earlier rule required the
/// dotted domain but allowed any character outside `Cc`, `Cf` and `Z`. To be confirmed: may be
/// widened with a citation of Salesforce's documentation, which may accept forms of an email
/// address, such as a quoted local part, that this type refuses.
///
/// The text is held as given. Salesforce compares user names without regard to case; this
/// type's `Eq`, `Ord` and `Hash` compare the text exactly.
///
/// Its [`FromStr`] accepts exactly the texts of at most 80 characters that [`USERNAME_PATTERN`]
/// matches, by the rule of [`TextPattern`], and its JSON Schema is a string with that pattern and
/// at most 80 characters.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::Username;
///
/// let name: Username = "admin@example.com".parse()?;
/// assert_eq!(name.as_str(), "admin@example.com");
/// assert!("admin".parse::<Username>().is_err());
/// assert!("admin@example".parse::<Username>().is_err());
/// assert!("adm\u{ed}n@example.com".parse::<Username>().is_err());
/// # Ok::<(), busbar_sf_types::values::ParseUsernameError>(())
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schemars",
    schemars(extend("pattern" = USERNAME_PATTERN, "maxLength" = Username::MAX_CHARS))
)]
pub struct Username {
    text: String,
}

/// The JSON Schema pattern of a [`Username`]: a local part of ASCII letters, digits, `_`, `.`,
/// `+` and `-`, `@`, and a domain of ASCII letters, digits, `_`, `.` and `-` with an inner `.`.
/// With `maxLength` 80, it is the grammar of [`Username`]'s [`FromStr`], by the rule of
/// [`TextPattern`].
pub const USERNAME_PATTERN: &str =
    r"^[A-Za-z0-9_.+-]+@[A-Za-z0-9_-][A-Za-z0-9_.-]*\.[A-Za-z0-9_.-]*[A-Za-z0-9_-]$";

/// The grammar [`Username`]'s [`FromStr`] checks.
static USERNAME: TextPattern = TextPattern::new(USERNAME_PATTERN);

/// A character of category `Cc` or `Cf`, which [`Username`] refuses with
/// [`ParseUsernameError::Control`].
static CONTROL_OR_FORMAT: TextPattern = TextPattern::new(CONTROL_OR_FORMAT_CHARACTER_PATTERN);

impl Username {
    /// The longest user name Salesforce accepts, in characters: 80.
    pub const MAX_CHARS: usize = 80;

    /// Returns the user name's text.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::Username;
    ///
    /// let name: Username = "admin@example.com".parse()?;
    /// assert_eq!(name.as_str(), "admin@example.com");
    /// # Ok::<(), busbar_sf_types::values::ParseUsernameError>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl FromStr for Username {
    type Err = ParseUsernameError;

    /// Parses the grammar [`Username`] states.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.chars().count() > Self::MAX_CHARS {
            return Err(ParseUsernameError::TooLong);
        }
        if CONTROL_OR_FORMAT.is_match(text) {
            return Err(ParseUsernameError::Control);
        }
        if !USERNAME.is_match(text) {
            return Err(ParseUsernameError::NotAnEmailAddress);
        }
        Ok(Self {
            text: text.to_owned(),
        })
    }
}

impl TryFrom<String> for Username {
    type Error = ParseUsernameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Username> for String {
    fn from(name: Username) -> Self {
        name.text
    }
}

impl fmt::Display for Username {
    /// Writes the user name as given.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// An error returned when text is not a [`Username`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::{ParseUsernameError, Username};
///
/// assert_eq!("admin".parse::<Username>(), Err(ParseUsernameError::NotAnEmailAddress));
/// assert_eq!("admin\u{FEFF}@example.com".parse::<Username>(), Err(ParseUsernameError::Control));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ParseUsernameError {
    /// The text is longer than [`Username::MAX_CHARS`] characters.
    #[error("the user name is longer than 80 characters")]
    TooLong,
    /// The text is not in the form of an email address that [`Username`] states.
    #[error("the user name is not in the form of an email address")]
    NotAnEmailAddress,
    /// The text holds a character of category `Cc` or `Cf`, such as a tab, U+0080 or U+FEFF.
    #[error("the user name holds a control or format character")]
    Control,
}
