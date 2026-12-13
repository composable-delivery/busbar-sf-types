//! [`FieldPath`], the name of a field with the object it is a field of.

use std::str::FromStr;

use super::api_name::{self, ApiNameError};

/// The JSON Schema pattern of a [`FieldPath`]: two API names joined by one `.`.
pub const FIELD_PATH_PATTERN: &str = r"^[A-Za-z][A-Za-z0-9_]*\.[A-Za-z][A-Za-z0-9_]*$";

/// The API name of an object, a `.`, and the API name of a field of it, such as
/// `Account.Industry`.
///
/// This type accepts the texts [`FIELD_PATH_PATTERN`] matches: two API names, each an ASCII
/// letter then ASCII letters, digits and `_`, joined by one `.`. It refuses every other text,
/// so a document whose element holds one is not read. An optional field reads an empty
/// element as absent. The type does not check that an org has the object or the field.
///
/// The text is held as given. Salesforce compares API names without regard to case; this
/// type's `Eq`, `Ord` and `Hash` compare the text exactly.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::FieldPath;
///
/// let path: FieldPath = "Invoice__c.Amount__c".parse()?;
/// assert_eq!(path.object(), "Invoice__c");
/// assert_eq!(path.field(), "Amount__c");
/// assert_eq!(path, "Invoice__c.Amount__c");
/// assert!("Amount__c".parse::<FieldPath>().is_err());
/// assert!("Account.Owner.Name".parse::<FieldPath>().is_err());
/// # Ok::<(), busbar_sf_types::text::ParseFieldPathError>(())
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(extend("pattern" = FIELD_PATH_PATTERN)))]
pub struct FieldPath {
    text: String,
    /// The byte index of the `.` in `text`.
    separator: usize,
}

super::text_type!(FieldPath);

impl FieldPath {
    /// Returns the name of the object: the text before the `.`.
    #[must_use]
    pub fn object(&self) -> &str {
        &self.text[..self.separator]
    }

    /// Returns the name of the field: the text after the `.`.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.text[self.separator + 1..]
    }
}

impl FromStr for FieldPath {
    type Err = ParseFieldPathError;

    /// Parses the form [`FieldPath`] states.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::try_from(text.to_owned())
    }
}

impl TryFrom<String> for FieldPath {
    type Error = ParseFieldPathError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let Some(separator) = text.find('.') else {
            return Err(ParseFieldPathError::NoSeparator { text });
        };
        if let Err(reason) = api_name::check(&text[..separator]) {
            return Err(ParseFieldPathError::Object { text, reason });
        }
        if let Err(reason) = api_name::check(&text[separator + 1..]) {
            return Err(ParseFieldPathError::Field { text, reason });
        }
        Ok(Self { text, separator })
    }
}

/// An error returned when text is not a [`FieldPath`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::{ApiNameError, FieldPath, ParseFieldPathError};
///
/// assert_eq!(
///     "Industry".parse::<FieldPath>(),
///     Err(ParseFieldPathError::NoSeparator { text: "Industry".to_owned() })
/// );
/// assert_eq!(
///     "Account.".parse::<FieldPath>(),
///     Err(ParseFieldPathError::Field {
///         text: "Account.".to_owned(),
///         reason: ApiNameError::Empty,
///     })
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ParseFieldPathError {
    /// The text has no `.` between an object and a field.
    #[error("{text:?} is not the path of a field: it has no `.` between an object and a field")]
    NoSeparator {
        /// The text that was refused.
        text: String,
    },
    /// The text before the first `.` is not an API name.
    #[error("{text:?} is not the path of a field: its object name: {reason}")]
    Object {
        /// The text that was refused.
        text: String,
        /// Why the part before the `.` is not an API name.
        reason: ApiNameError,
    },
    /// The text after the first `.` is not an API name. A second `.` is refused here.
    #[error("{text:?} is not the path of a field: its field name: {reason}")]
    Field {
        /// The text that was refused.
        text: String,
        /// Why the part after the `.` is not an API name.
        reason: ApiNameError,
    },
}

impl ParseFieldPathError {
    /// Returns the text that was refused.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::NoSeparator { text } | Self::Object { text, .. } | Self::Field { text, .. } => {
                text
            }
        }
    }

    /// Returns the text that was refused, consuming the error.
    #[must_use]
    pub fn into_text(self) -> String {
        match self {
            Self::NoSeparator { text } | Self::Object { text, .. } | Self::Field { text, .. } => {
                text
            }
        }
    }
}
