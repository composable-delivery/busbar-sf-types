//! The form of an API name, which [`ObjectName`](super::ObjectName) and the two parts of a
//! [`FieldPath`](super::FieldPath) share.

/// The JSON Schema pattern of an API name: an ASCII letter, then ASCII letters, digits and
/// `_`.
///
/// A namespace prefix and a suffix such as `__c` are parts of the name and match the pattern:
/// `ns__Invoice__c`.
pub const API_NAME_PATTERN: &str = "^[A-Za-z][A-Za-z0-9_]*$";

/// Why a text is not an API name.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::text::{ApiNameError, ObjectName};
///
/// let error = "Invoice c".parse::<ObjectName>().expect_err("a space is refused");
/// assert_eq!(error.reason(), ApiNameError::InvalidCharacter { character: ' ' });
/// assert_eq!(
///     error.reason().to_string(),
///     "the name holds ' ', which is not an ASCII letter, a digit or `_`"
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ApiNameError {
    /// The text is empty.
    #[error("the name is empty")]
    Empty,
    /// The first character is not an ASCII letter.
    #[error("the name starts with {character:?}, which is not an ASCII letter")]
    InvalidStart {
        /// The first character.
        character: char,
    },
    /// A character after the first is not an ASCII letter, a digit or `_`.
    #[error("the name holds {character:?}, which is not an ASCII letter, a digit or `_`")]
    InvalidCharacter {
        /// The first such character.
        character: char,
    },
}

/// Checks that `text` matches [`API_NAME_PATTERN`].
pub(super) fn check(text: &str) -> Result<(), ApiNameError> {
    let mut characters = text.chars();
    let first = characters.next().ok_or(ApiNameError::Empty)?;
    if !first.is_ascii_alphabetic() {
        return Err(ApiNameError::InvalidStart { character: first });
    }
    match characters.find(|character| !character.is_ascii_alphanumeric() && *character != '_') {
        Some(character) => Err(ApiNameError::InvalidCharacter { character }),
        None => Ok(()),
    }
}
