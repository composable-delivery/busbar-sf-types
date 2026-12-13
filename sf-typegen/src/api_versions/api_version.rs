//! [`ApiVersion`] and [`VersionRange`].

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A Salesforce API version, such as `68.0`.
///
/// It is the version's major number. It is written, and serialized, as the number followed by
/// `.0`, and read from exactly the text it is written as: `068.0` is refused.
///
/// # Examples
///
/// ```
/// use sf_typegen::api_versions::ApiVersion;
///
/// let version: ApiVersion = "68.0".parse()?;
/// assert_eq!(version, ApiVersion::new(68));
/// assert_eq!(version.to_string(), "68.0");
/// assert!("68".parse::<ApiVersion>().is_err());
/// # Ok::<(), sf_typegen::api_versions::ParseApiVersionError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct ApiVersion(u16);

impl ApiVersion {
    /// Returns the version whose major number is `major`.
    #[must_use]
    pub const fn new(major: u16) -> Self {
        Self(major)
    }

    /// Returns the major number, `68` for `68.0`.
    #[must_use]
    pub const fn major(self) -> u16 {
        self.0
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.0", self.0)
    }
}

impl FromStr for ApiVersion {
    type Err = ParseApiVersionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.strip_suffix(".0")
            .and_then(|major| major.parse().ok())
            .map(Self)
            // Only the spelling the version is written as: no sign and no leading zero.
            .filter(|version| version.to_string() == text)
            .ok_or_else(|| ParseApiVersionError {
                text: text.to_owned(),
            })
    }
}

impl From<ApiVersion> for String {
    fn from(version: ApiVersion) -> Self {
        version.to_string()
    }
}

impl TryFrom<String> for ApiVersion {
    type Error = ParseApiVersionError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

/// The error of reading an [`ApiVersion`] from text that is not what a version is written as:
/// a number of at most 65535, without a sign or a leading zero, followed by `.0`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{text}` is not an API version of the form `68.0`")]
pub struct ParseApiVersionError {
    /// The text that was given.
    pub text: String,
}

/// The API versions from [`since`](Self::since) to [`until`](Self::until), both included.
///
/// # Examples
///
/// ```
/// use sf_typegen::api_versions::{ApiVersion, VersionRange};
///
/// let range = VersionRange {
///     since: ApiVersion::new(67),
///     until: ApiVersion::new(68),
/// };
/// assert!(range.contains(ApiVersion::new(68)));
/// assert!(!range.contains(ApiVersion::new(66)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionRange {
    /// The first version of the range.
    pub since: ApiVersion,
    /// The last version of the range.
    pub until: ApiVersion,
}

impl VersionRange {
    /// Returns the range that holds `version` alone.
    #[must_use]
    pub const fn only(version: ApiVersion) -> Self {
        Self {
            since: version,
            until: version,
        }
    }

    /// Returns whether `version` is in the range.
    #[must_use]
    pub fn contains(self, version: ApiVersion) -> bool {
        self.since <= version && version <= self.until
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_read_from_digits_and_point_zero_only() {
        assert_eq!("66.0".parse(), Ok(ApiVersion::new(66)));
        for text in [
            "", ".0", "66", "66.1", "66.00", "v66.0", " 66.0", "+66.0", "066.0", "00.0", "99999.0",
        ] {
            assert_eq!(
                text.parse::<ApiVersion>(),
                Err(ParseApiVersionError {
                    text: text.to_owned()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_version_serializes_as_its_text() {
        let json = serde_json::to_string(&ApiVersion::new(68)).expect("serializes");
        assert_eq!(json, "\"68.0\"");
        assert_eq!(
            serde_json::from_str::<ApiVersion>(&json).expect("deserializes"),
            ApiVersion::new(68)
        );
        assert!(serde_json::from_str::<ApiVersion>("68").is_err());
    }
}
