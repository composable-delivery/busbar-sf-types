//! [`MemberVersions`].

use super::VersionRange;
use serde::Serialize;

/// The wire name of a field, or the wire text of an enum value, with the range of API versions
/// in which an org is known to declare it.
///
/// A [`TypeDescriptor`](super::TypeDescriptor) holds three lists of them: the declared values
/// that have a range ([`versioned_values`](super::TypeDescriptor::versioned_values)), and the
/// fields and values that the type does not hold and that an org declared at earlier versions
/// ([`former_fields`](super::TypeDescriptor::former_fields),
/// [`former_values`](super::TypeDescriptor::former_values)).
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{ApiVersion, MemberVersions, VersionRange};
///
/// let range = VersionRange::new(ApiVersion::new(66), ApiVersion::new(67));
/// let former = MemberVersions::new("legacyMode", range);
/// assert_eq!(former.name(), "legacyMode");
/// assert_eq!(former.versions(), range);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MemberVersions {
    name: &'static str,
    versions: VersionRange,
}

impl MemberVersions {
    /// Returns the member `name` with the range `versions`.
    #[must_use]
    pub const fn new(name: &'static str, versions: VersionRange) -> Self {
        Self { name, versions }
    }

    /// Returns the wire name of the field, or the wire text of the enum value.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the API versions in which an org is known to declare the member.
    #[must_use]
    pub const fn versions(&self) -> VersionRange {
        self.versions
    }
}

/// Returns the range of the member of `members` named `name`.
pub(super) fn find(members: &[MemberVersions], name: &str) -> Option<VersionRange> {
    members
        .iter()
        .find(|member| member.name == name)
        .map(|member| member.versions)
}

/// Returns whether `names` holds `name`, in a `const`.
pub(super) const fn holds(names: &[&str], name: &str) -> bool {
    let mut index = 0;
    while index < names.len() {
        if same(names[index], name) {
            return true;
        }
        index += 1;
    }
    false
}

/// Returns whether `a` and `b` are the same text, in a `const`.
pub(super) const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut index = 0;
    while index < a.len() {
        if a[index] != b[index] {
            return false;
        }
        index += 1;
    }
    true
}
