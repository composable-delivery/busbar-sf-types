//! [`MemberVersions`] and the lookups of the generated version table.

use super::{ApiVersion, VersionRange};
use serde::Serialize;

/// The wire name of a field, or the wire text of an enum value, with the API versions in which
/// an org is known to declare it.
///
/// [`TypeDescriptor::versioned_values`](crate::descriptor::TypeDescriptor::versioned_values),
/// [`former_fields`](crate::descriptor::TypeDescriptor::former_fields) and
/// [`former_values`](crate::descriptor::TypeDescriptor::former_values) return them, in order
/// of name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MemberVersions {
    name: &'static str,
    versions: VersionRange,
}

impl MemberVersions {
    /// The member `name`, declared from the version `since`.0 to the version `until`.0.
    pub(crate) const fn new(name: &'static str, since: u16, until: u16) -> Self {
        let versions = VersionRange::new(ApiVersion::new(since), ApiVersion::new(until));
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

/// Returns the range of the member of `members`, sorted by name, that is named `name`.
pub(crate) fn find(members: &[MemberVersions], name: &str) -> Option<VersionRange> {
    let found = members.binary_search_by_key(&name, |member| member.name);
    Some(members[found.ok()?].versions)
}

/// Returns the members that `table`, sorted by owner, lists for the type or enum `owner`.
pub(super) fn members(
    table: &'static [(&'static str, &'static [MemberVersions])],
    owner: Option<&str>,
) -> &'static [MemberVersions] {
    owner
        .and_then(|owner| table.binary_search_by_key(&owner, |(name, _)| name).ok())
        .map_or(&[], |found| table[found].1)
}

/// Defines the statics of the generated `version_table` module: `TYPES`, each type with its
/// range, and one static for each table that follows, each owner with its members. Every list
/// is sorted by name, as [`find`] and [`members`] need.
macro_rules! version_table {
    (
        types { $($type:literal $type_since:literal $type_until:literal),* $(,)? }
        $($table:ident {
            $($owner:literal [$($member:literal $since:literal $until:literal),*]),* $(,)?
        })*
    ) => {
        use $crate::descriptor::MemberVersions;
        pub(crate) static TYPES: &[MemberVersions] =
            &[$(MemberVersions::new($type, $type_since, $type_until)),*];
        $(pub(crate) static $table: &[(&str, &[MemberVersions])] =
            &[$(($owner, &[$(MemberVersions::new($member, $since, $until)),*])),*];)*
    };
}
pub(crate) use version_table;
