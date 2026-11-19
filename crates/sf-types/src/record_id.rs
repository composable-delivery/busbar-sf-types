//! Salesforce record IDs and the key prefixes that name their object.
//!
//! These types moved here from `busbar_sf_client::record_id`, which re-exports them at that
//! path, so one [`RecordId`] type exists across the crates. Their behaviour is unchanged: a
//! 15-character ID is normalised to 18 characters, an 18-character ID with a wrong checksum is
//! refused, and both serialize as the 18-character text.

use std::fmt;
use std::str::FromStr;

/// The JSON Schema pattern of a [`RecordId`]: 15 ASCII letters and digits, then optionally 3
/// more. Every text [`RecordId`]'s [`FromStr`] accepts matches it; an 18-character text with a
/// wrong checksum matches it and is refused.
pub const RECORD_ID_PATTERN: &str = "^[A-Za-z0-9]{15}([A-Za-z0-9]{3})?$";

/// A Salesforce record ID, held in its 18-character form.
///
/// Salesforce writes an ID in two forms. The 15-character form is case-sensitive. The
/// 18-character form adds three checksum characters that encode the case of the first 15, so it
/// survives case-insensitive systems. This type accepts both forms. It verifies the checksum of
/// an 18-character ID and computes the checksum of a 15-character one, so two IDs of the same
/// record are equal whichever form they were read from.
///
/// The checksum: split the first 15 characters into three groups of 5. For each group, set bit
/// `i` when character `i` is an upper-case letter `A` to `Z`. The resulting number, 0 to 31,
/// indexes `ABCDEFGHIJKLMNOPQRSTUVWXYZ012345`.
///
/// The first three characters are the [`KeyPrefix`] of the record's object.
///
/// Its JSON Schema is a string with the pattern [`RECORD_ID_PATTERN`]: 15 ASCII letters and
/// digits, then optionally 3 more. The checksum of an 18-character ID is not written as a
/// pattern; [`FromStr`] checks it.
///
/// [`FromStr`] compares the three checksum characters exactly as given, so an 18-character ID
/// whose checksum is written in lower case, such as `001000000000001aaa`, is refused. Whether
/// Salesforce accepts or writes a lower-case checksum is unconfirmed.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::record_id::{KeyPrefix, RecordId};
///
/// let long: RecordId = "001000000000001AAA".parse()?;
/// let short: RecordId = "001000000000001".parse()?;
/// assert_eq!(long, short);
/// assert_eq!(long.as_str(), "001000000000001AAA");
/// assert_eq!(long.key_prefix(), KeyPrefix::from_static("001"));
/// # Ok::<(), busbar_sf_types::record_id::ParseRecordIdError>(())
/// ```
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(extend("pattern" = RECORD_ID_PATTERN)))]
pub struct RecordId {
    characters: [u8; 18],
}

impl RecordId {
    /// Returns the 18-character form of the ID.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::RecordId;
    ///
    /// let id: RecordId = "001000000000001".parse()?;
    /// assert_eq!(id.as_str(), "001000000000001AAA");
    /// # Ok::<(), busbar_sf_types::record_id::ParseRecordIdError>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        ascii_text(&self.characters)
    }

    /// Returns the 15-character, case-sensitive form of the ID.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::RecordId;
    ///
    /// let id: RecordId = "001000000000001AAA".parse()?;
    /// assert_eq!(id.as_case_sensitive_str(), "001000000000001");
    /// # Ok::<(), busbar_sf_types::record_id::ParseRecordIdError>(())
    /// ```
    #[must_use]
    pub fn as_case_sensitive_str(&self) -> &str {
        let (case_sensitive, _checksum) = self.characters.split_at(CASE_SENSITIVE_LENGTH);
        ascii_text(case_sensitive)
    }

    /// Returns the [`KeyPrefix`] of the record's object, the ID's first three characters.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::{KeyPrefix, RecordId};
    ///
    /// let id: RecordId = "00D000000000001".parse()?;
    /// assert_eq!(id.key_prefix(), KeyPrefix::from_static("00D"));
    /// # Ok::<(), busbar_sf_types::record_id::ParseRecordIdError>(())
    /// ```
    #[must_use]
    pub fn key_prefix(&self) -> KeyPrefix {
        let [first, second, third, ..] = self.characters;
        KeyPrefix {
            characters: [first, second, third],
        }
    }
}

impl fmt::Debug for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RecordId").field(&self.as_str()).finish()
    }
}

impl fmt::Display for RecordId {
    /// Writes the 18-character form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RecordId {
    type Err = ParseRecordIdError;

    /// Parses a 15- or 18-character ID.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseRecordIdError`]:
    ///
    /// | Variant | Cause |
    /// |---|---|
    /// | [`Length`](ParseRecordIdError::Length) | the text is not 15 or 18 bytes long |
    /// | [`Character`](ParseRecordIdError::Character) | a byte is not an ASCII letter or digit; checked after the length |
    /// | [`Checksum`](ParseRecordIdError::Checksum) | the last three characters of an 18-character ID do not match the first 15 |
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = text.as_bytes();
        if bytes.len() != CASE_SENSITIVE_LENGTH && bytes.len() != CASE_INSENSITIVE_LENGTH {
            return Err(ParseRecordIdError::Length {
                length: bytes.len(),
            });
        }
        if let Some(position) = first_non_alphanumeric(bytes) {
            return Err(ParseRecordIdError::Character { position });
        }
        let (case_sensitive, given_checksum) = bytes.split_at(CASE_SENSITIVE_LENGTH);
        let checksum = checksum(case_sensitive);
        if !given_checksum.is_empty() && given_checksum != checksum {
            return Err(ParseRecordIdError::Checksum);
        }
        let mut characters = [0; CASE_INSENSITIVE_LENGTH];
        let (head, tail) = characters.split_at_mut(CASE_SENSITIVE_LENGTH);
        head.copy_from_slice(case_sensitive);
        tail.copy_from_slice(&checksum);
        Ok(Self { characters })
    }
}

/// The length of the case-sensitive form of a record ID.
const CASE_SENSITIVE_LENGTH: usize = 15;

/// The length of the case-insensitive form, with its three checksum characters.
const CASE_INSENSITIVE_LENGTH: usize = 18;

/// The characters a checksum character is drawn from, indexed by the five case bits of a group.
const CHECKSUM_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";

/// Returns the three checksum characters of the 15 `characters` of a case-sensitive ID.
fn checksum(characters: &[u8]) -> [u8; 3] {
    let mut checksum = [0; 3];
    for (character, group) in checksum.iter_mut().zip(characters.chunks(5)) {
        let index = group
            .iter()
            .enumerate()
            .filter(|(_, byte)| byte.is_ascii_uppercase())
            .fold(0usize, |bits, (position, _)| bits | (1 << position));
        // A group has five characters, so `index` is below 32, the alphabet's length.
        *character = CHECKSUM_ALPHABET.get(index).copied().unwrap_or(b'A');
    }
    checksum
}

/// Returns the position of the first byte of `bytes` that is not an ASCII letter or digit.
fn first_non_alphanumeric(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|byte| !byte.is_ascii_alphanumeric())
}

/// Returns `characters`, which are ASCII letters and digits by construction, as text.
fn ascii_text(characters: &[u8]) -> &str {
    std::str::from_utf8(characters).unwrap_or_default()
}

impl TryFrom<String> for RecordId {
    type Error = ParseRecordIdError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<RecordId> for String {
    fn from(id: RecordId) -> Self {
        id.as_str().to_owned()
    }
}

/// An error returned when text is not a Salesforce record ID.
///
/// No variant holds the text.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::record_id::{ParseRecordIdError, RecordId};
///
/// assert_eq!(
///     "001000000000001AAB".parse::<RecordId>(),
///     Err(ParseRecordIdError::Checksum)
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ParseRecordIdError {
    /// The text is not 15 or 18 characters long.
    #[error("a record ID has 15 or 18 characters, not {length}")]
    Length {
        /// The number of bytes in the text.
        length: usize,
    },
    /// A character is not an ASCII letter or digit.
    #[error(
        "the character at position {position} of the record ID is not an ASCII letter or digit"
    )]
    Character {
        /// The zero-based position of the first such character.
        position: usize,
    },
    /// The last three characters of an 18-character ID do not match the case of the first 15.
    #[error("the record ID's checksum does not match")]
    Checksum,
}

/// The three-character prefix that names the object of a record ID, such as `001` for Account.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::record_id::KeyPrefix;
///
/// const SCRATCH_ORG_INFO: KeyPrefix = KeyPrefix::from_static("2SR");
/// assert_eq!(SCRATCH_ORG_INFO.as_str(), "2SR");
/// ```
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct KeyPrefix {
    characters: [u8; 3],
}

impl KeyPrefix {
    /// Returns the key prefix written as `prefix`, checked when the program is compiled.
    ///
    /// Use it to name an object's prefix in a constant.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::KeyPrefix;
    ///
    /// const ACCOUNT: KeyPrefix = KeyPrefix::from_static("001");
    /// assert_eq!(ACCOUNT.to_string(), "001");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics when `prefix` is not three ASCII letters or digits. In a constant, the panic is a
    /// compile error.
    #[must_use]
    pub const fn from_static(prefix: &'static str) -> Self {
        let bytes = prefix.as_bytes();
        assert!(bytes.len() == 3, "a key prefix has three characters");
        let mut index = 0;
        while index < 3 {
            assert!(
                bytes[index].is_ascii_alphanumeric(),
                "a key prefix is ASCII letters and digits"
            );
            index += 1;
        }
        Self {
            characters: [bytes[0], bytes[1], bytes[2]],
        }
    }

    /// Returns the prefix as text.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::KeyPrefix;
    ///
    /// assert_eq!(KeyPrefix::from_static("00D").as_str(), "00D");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        ascii_text(&self.characters)
    }
}

impl fmt::Debug for KeyPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("KeyPrefix").field(&self.as_str()).finish()
    }
}

impl fmt::Display for KeyPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for KeyPrefix {
    type Err = ParseKeyPrefixError;

    /// Parses three ASCII letters or digits.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseKeyPrefixError`]:
    ///
    /// | Variant | Cause |
    /// |---|---|
    /// | [`Length`](ParseKeyPrefixError::Length) | the text is not 3 bytes long |
    /// | [`Character`](ParseKeyPrefixError::Character) | a byte is not an ASCII letter or digit; checked after the length |
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let characters: [u8; 3] = text
            .as_bytes()
            .try_into()
            .map_err(|_| ParseKeyPrefixError::Length { length: text.len() })?;
        if let Some(position) = first_non_alphanumeric(&characters) {
            return Err(ParseKeyPrefixError::Character { position });
        }
        Ok(Self { characters })
    }
}

/// An error returned when text is not a [`KeyPrefix`].
///
/// No variant holds the text.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::record_id::ParseKeyPrefixError;
///
/// let error = ParseKeyPrefixError::Length { length: 2 };
/// assert_eq!(error.to_string(), "a key prefix has 3 characters, not 2");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ParseKeyPrefixError {
    /// The text is not 3 bytes long.
    #[error("a key prefix has 3 characters, not {length}")]
    Length {
        /// The number of bytes in the text.
        length: usize,
    },
    /// A character is not an ASCII letter or digit.
    #[error(
        "the character at position {position} of the key prefix is not an ASCII letter or digit"
    )]
    Character {
        /// The zero-based position of the first such character.
        position: usize,
    },
}

impl TryFrom<String> for KeyPrefix {
    type Error = ParseKeyPrefixError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<KeyPrefix> for String {
    fn from(prefix: KeyPrefix) -> Self {
        prefix.as_str().to_owned()
    }
}
