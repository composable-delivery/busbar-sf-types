//! [`ApiVersion`] and the errors of reading and checking one.

use super::VersionRange;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// A Salesforce API version, such as `68.0`: the version a `package.xml` states, which the org
/// reads the package's documents as.
///
/// It holds the version's major number; every Salesforce API version has the minor number `0`.
/// Versions are ordered by that number.
///
/// | Form | Text |
/// |---|---|
/// | [`Display`](fmt::Display) | the major number and `.0`, such as `68.0` |
/// | [`FromStr`] | exactly the text `Display` writes: `68.0`, and not `068.0`, `+68.0` or `68` |
/// | serde | that text, as a string |
///
/// There is no default version. The versions a document can be checked as are
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS).
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::ApiVersion;
///
/// let version: ApiVersion = "68.0".parse()?;
/// assert_eq!(version, ApiVersion::new(68));
/// assert_eq!(version.to_string(), "68.0");
/// assert!(ApiVersion::new(67) < version);
/// assert!("68".parse::<ApiVersion>().is_err());
/// # Ok::<(), busbar_sf_types::descriptor::ParseApiVersionError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApiVersion(u16);

impl ApiVersion {
    /// Returns the version whose major number is `major`: `ApiVersion::new(68)` is `68.0`.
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
            // Only the spelling `Display` writes: no sign and no leading zero.
            .filter(|version| version.to_string() == text)
            .ok_or_else(|| ParseApiVersionError {
                text: text.to_owned(),
            })
    }
}

impl Serialize for ApiVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ApiVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = std::borrow::Cow::<str>::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for ApiVersion {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ApiVersion".into()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        concat!(module_path!(), "::ApiVersion").into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^[0-9]+\\.0$",
            "description": "A Salesforce API version, such as 68.0."
        })
    }
}

/// The error of reading an [`ApiVersion`] from text that is not what
/// [`Display`](fmt::Display) writes for a version: a number of at most 65535, in ASCII digits
/// with no sign and no leading zero, followed by `.0`.
///
/// It holds the text that was refused, and its message shows it.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::ApiVersion;
///
/// let error = "068.0".parse::<ApiVersion>().expect_err("a leading zero");
/// assert_eq!(error.text(), "068.0");
/// assert_eq!(
///     error.to_string(),
///     "`068.0` is not an API version, which is written as `68.0` is"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
#[error("`{text}` is not an API version, which is written as `68.0` is")]
pub struct ParseApiVersionError {
    text: String,
}

impl ParseApiVersionError {
    /// Returns the text that was refused.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The error of checking a document as an [`ApiVersion`] that is outside
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS).
///
/// The message names the version and the supported versions.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
/// use busbar_sf_types::traits::XmlError;
///
/// let version = ApiVersion::new(30);
/// let Err(XmlError::UnsupportedApiVersion(error)) =
///     undeclared_elements_at(ApexClass::DESCRIPTOR, version, "<ApexClass/>")
/// else {
///     panic!("30.0 is not a supported version");
/// };
/// assert_eq!(error.version(), version);
/// assert_eq!(error.supported(), busbar_sf_types::SUPPORTED_API_VERSIONS);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[error("the API version {version} is not one of the supported versions, {supported}")]
pub struct UnsupportedApiVersionError {
    version: ApiVersion,
    supported: VersionRange,
}

impl UnsupportedApiVersionError {
    /// Returns the version that was given.
    #[must_use]
    pub const fn version(&self) -> ApiVersion {
        self.version
    }

    /// Returns the supported versions, [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS).
    #[must_use]
    pub const fn supported(&self) -> VersionRange {
        self.supported
    }
}

/// Checks that `version` is one of [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS).
pub(crate) fn check_supported(version: ApiVersion) -> Result<(), UnsupportedApiVersionError> {
    let supported = crate::SUPPORTED_API_VERSIONS;
    if supported.contains(version) {
        Ok(())
    } else {
        Err(UnsupportedApiVersionError { version, supported })
    }
}
