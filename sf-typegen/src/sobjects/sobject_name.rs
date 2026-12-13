//! [`SObjectName`], a checked sObject API name, and [`DescribeTypeName`].

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The most bytes an [`SObjectName`] holds.
pub const SOBJECT_NAME_MAX_LEN: usize = 80;

/// An sObject's API name, checked, such as `ScratchOrgInfo` or `ns__Invoice__c`.
///
/// It names a describe file, `<name>.json`, and a module, so the rule keeps it a plain
/// identifier, never a path:
///
/// | Rule | Refusal |
/// |---|---|
/// | at least one byte | [`Empty`](ParseSObjectNameError::Empty) |
/// | at most [`SOBJECT_NAME_MAX_LEN`] bytes | [`TooLong`](ParseSObjectNameError::TooLong) |
/// | only ASCII letters, digits and `_` | [`Character`](ParseSObjectNameError::Character) |
/// | one to three segments joined by `__`; each starts with a letter, does not end with `_` and holds no other `__` | [`Segment`](ParseSObjectNameError::Segment) |
///
/// The rules are checked in the table's order, and the first broken one is returned. A name
/// with `__` is a custom or namespaced object: it is a valid `SObjectName`, and
/// [`filter`](super::filter) refuses it for
/// [`SObjectTarget::BusbarSfTypes`](super::SObjectTarget::BusbarSfTypes).
///
/// It is serialized as the name. [`from_static`](Self::from_static) checks a literal at
/// compile time, as [`SOBJECTS`](crate::categories::SOBJECTS) does.
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::{ParseSObjectNameError, SObjectName};
///
/// const USER: SObjectName = SObjectName::from_static("User");
/// assert_eq!(USER, "User");
/// assert!("ns__Invoice__c".parse::<SObjectName>().is_ok());
/// assert_eq!("../User".parse::<SObjectName>(), Err(ParseSObjectNameError::Character));
/// assert_eq!("User_".parse::<SObjectName>(), Err(ParseSObjectNameError::Segment));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SObjectName {
    name: Cow<'static, str>,
}

impl SObjectName {
    /// Returns `name`, checked when the call is evaluated: at compile time in a `const`.
    ///
    /// # Panics
    ///
    /// When `name` breaks a rule of [`SObjectName`]; in a `const` that is a compile error.
    #[must_use]
    pub const fn from_static(name: &'static str) -> Self {
        if Self::check(name).is_err() {
            panic!("not an sObject API name");
        }
        Self {
            name: Cow::Borrowed(name),
        }
    }

    /// Returns the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }

    /// Checks `name` against the rules of [`SObjectName`], in their order, at compile time
    /// when called in a `const`.
    ///
    /// # Errors
    ///
    /// Returns the [`ParseSObjectNameError`] of the first rule `name` breaks.
    pub const fn check(name: &str) -> Result<(), ParseSObjectNameError> {
        check(name.as_bytes())
    }
}

/// Checks `name` against the rules of [`SObjectName`], in their order.
const fn check(name: &[u8]) -> Result<(), ParseSObjectNameError> {
    if name.is_empty() {
        return Err(ParseSObjectNameError::Empty);
    }
    if name.len() > SOBJECT_NAME_MAX_LEN {
        return Err(ParseSObjectNameError::TooLong);
    }
    let mut at = 0;
    while at < name.len() {
        if !(name[at].is_ascii_alphanumeric() || name[at] == b'_') {
            return Err(ParseSObjectNameError::Character);
        }
        at += 1;
    }
    // Each segment is a letter, then letters, digits and single `_`; `__` starts the next.
    let mut segments = 1;
    let mut segment_start = true;
    let mut at = 0;
    while at < name.len() {
        if segment_start {
            if !name[at].is_ascii_alphabetic() {
                return Err(ParseSObjectNameError::Segment);
            }
            segment_start = false;
        } else if name[at] == b'_' {
            if at + 1 == name.len() {
                return Err(ParseSObjectNameError::Segment);
            }
            if name[at + 1] == b'_' {
                segments += 1;
                if segments > 3 {
                    return Err(ParseSObjectNameError::Segment);
                }
                segment_start = true;
                at += 1;
            }
        }
        at += 1;
    }
    if segment_start {
        return Err(ParseSObjectNameError::Segment);
    }
    Ok(())
}

impl fmt::Display for SObjectName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl FromStr for SObjectName {
    type Err = ParseSObjectNameError;

    /// Parses `text` with the rules of [`SObjectName`].
    ///
    /// # Errors
    ///
    /// Returns the [`ParseSObjectNameError`] of the first rule `text` breaks.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        check(text.as_bytes()).map(|()| Self {
            name: Cow::Owned(text.to_owned()),
        })
    }
}

impl TryFrom<String> for SObjectName {
    type Error = ParseSObjectNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        check(text.as_bytes()).map(|()| Self {
            name: Cow::Owned(text),
        })
    }
}

impl From<SObjectName> for String {
    fn from(name: SObjectName) -> Self {
        name.name.into_owned()
    }
}

impl PartialEq<str> for SObjectName {
    fn eq(&self, other: &str) -> bool {
        self.name == other
    }
}

impl PartialEq<&str> for SObjectName {
    fn eq(&self, other: &&str) -> bool {
        self.name == *other
    }
}

/// Why text is not an [`SObjectName`]. It does not hold the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ParseSObjectNameError {
    /// The text is empty.
    #[error("an sObject API name is not empty")]
    Empty,
    /// The text is longer than [`SOBJECT_NAME_MAX_LEN`] bytes.
    #[error("an sObject API name holds at most 80 bytes")]
    TooLong,
    /// The text holds a byte other than an ASCII letter, digit or `_`.
    #[error("an sObject API name holds only ASCII letters, digits and `_`")]
    Character,
    /// A segment between `__` is empty, starts with no letter, or ends with `_`, or there are
    /// more than three segments.
    #[error(
        "an sObject API name is one to three segments joined by `__`, each starting with a letter"
    )]
    Segment,
}

/// The most bytes a [`DescribeTypeName`] holds.
pub const DESCRIBE_TYPE_NAME_MAX_LEN: usize = 32;

/// The text of a describe field's `type`, checked: 1 to [`DESCRIBE_TYPE_NAME_MAX_LEN`] ASCII
/// letters, such as `fancytext`.
///
/// [`FilterError::UnknownFieldType`](super::FilterError::UnknownFieldType) holds it to name a
/// type outside the 26 [`DescribeFieldType`](super::DescribeFieldType)s; the check keeps any
/// other text a describe holds out of the error.
///
/// # Examples
///
/// ```
/// use sf_typegen::sobjects::DescribeTypeName;
///
/// assert_eq!("fancytext".parse::<DescribeTypeName>().map(|n| n.to_string()).as_deref(), Ok("fancytext"));
/// assert!("acme.my.salesforce.com".parse::<DescribeTypeName>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DescribeTypeName {
    name: String,
}

impl DescribeTypeName {
    /// Returns the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for DescribeTypeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl FromStr for DescribeTypeName {
    type Err = ParseDescribeTypeNameError;

    /// Parses `text`: 1 to [`DESCRIBE_TYPE_NAME_MAX_LEN`] ASCII letters.
    ///
    /// # Errors
    ///
    /// Returns [`ParseDescribeTypeNameError`] for any other text.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if (1..=DESCRIBE_TYPE_NAME_MAX_LEN).contains(&text.len())
            && text.bytes().all(|b| b.is_ascii_alphabetic())
        {
            Ok(Self {
                name: text.to_owned(),
            })
        } else {
            Err(ParseDescribeTypeNameError)
        }
    }
}

impl TryFrom<String> for DescribeTypeName {
    type Error = ParseDescribeTypeNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<DescribeTypeName> for String {
    fn from(name: DescribeTypeName) -> Self {
        name.name
    }
}

/// Why text is not a [`DescribeTypeName`]. It does not hold the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("a describe type name is 1 to 32 ASCII letters")]
pub struct ParseDescribeTypeNameError;
