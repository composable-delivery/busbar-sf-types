//! [`VersionRange`].

use super::ApiVersion;
use serde::Serialize;
use std::fmt;

/// The API versions from [`since`](Self::since) to [`until`](Self::until), both included.
///
/// A type, a field or a value of an enum has one, which
/// [`TypeDescriptor::versions`](crate::descriptor::TypeDescriptor::versions),
/// [`field_versions`](crate::descriptor::TypeDescriptor::field_versions) and
/// [`value_versions`](crate::descriptor::TypeDescriptor::value_versions) return, when an org
/// is known not to declare it at one of the
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS): the supported versions at which
/// the org is not known to lack the type, the field or the value. It prints as `66.0 to 68.0`,
/// or as `68.0` when it holds one version.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{ApiVersion, VersionRange};
///
/// let range = VersionRange::new(ApiVersion::new(67), ApiVersion::new(68));
/// assert!(range.contains(ApiVersion::new(67)));
/// assert!(!range.contains(ApiVersion::new(66)));
/// assert_eq!(range.to_string(), "67.0 to 68.0");
/// assert_eq!(VersionRange::only(ApiVersion::new(68)).to_string(), "68.0");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VersionRange {
    since: ApiVersion,
    until: ApiVersion,
}

impl VersionRange {
    /// Returns the versions from `since` to `until`, both included.
    ///
    /// # Panics
    ///
    /// Panics when `since` is after `until`. For a range built in a `const` or a `static`,
    /// that is a compile error.
    #[must_use]
    pub const fn new(since: ApiVersion, until: ApiVersion) -> Self {
        assert!(
            since.major() <= until.major(),
            "a version range begins at or before the version it ends at"
        );
        Self { since, until }
    }

    /// Returns the range that holds `version` alone.
    #[must_use]
    pub const fn only(version: ApiVersion) -> Self {
        Self {
            since: version,
            until: version,
        }
    }

    /// Returns the first version of the range.
    #[must_use]
    pub const fn since(&self) -> ApiVersion {
        self.since
    }

    /// Returns the last version of the range.
    #[must_use]
    pub const fn until(&self) -> ApiVersion {
        self.until
    }

    /// Returns whether `version` is in the range.
    #[must_use]
    pub const fn contains(&self, version: ApiVersion) -> bool {
        self.since.major() <= version.major() && version.major() <= self.until.major()
    }
}

impl fmt::Display for VersionRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.since == self.until {
            write!(f, "{}", self.since)
        } else {
            write!(f, "{} to {}", self.since, self.until)
        }
    }
}
