//! [`StatedList`] and [`InapplicableReason`]: why an entry of a list keyed by object and
//! field applies to no generated field.

use std::fmt;

/// A list of `sf-typegen` keyed by object and field API name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum StatedList {
    /// [`SECRET_FIELDS`](super::SECRET_FIELDS).
    SecretFields,
    /// [`VALUE_TYPE_FIELDS`](super::VALUE_TYPE_FIELDS).
    ValueTypeFields,
    /// [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS).
    OrgValuedPicklists,
}

impl fmt::Display for StatedList {
    /// Writes the list's name, such as `VALUE_TYPE_FIELDS`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SecretFields => "SECRET_FIELDS",
            Self::ValueTypeFields => "VALUE_TYPE_FIELDS",
            Self::OrgValuedPicklists => "ORG_VALUED_PICKLISTS",
        })
    }
}

/// Why an entry of a [`StatedList`] applies to no generated field.
///
/// | Reason | Checked when |
/// |---|---|
/// | [`UnlistedObject`](Self::UnlistedObject) | every run, whatever objects it reads |
/// | every other reason | the run reads the entry's object; an entry for a listed object this run does not read is not checked |
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum InapplicableReason {
    /// The object is not an entry of `categories::SOBJECTS`, so no run ever generates it.
    UnlistedObject,
    /// The object's committed describe has no field of that name.
    FieldNotDescribed,
    /// A [`ValueTypeScope::NewOnly`](super::ValueTypeScope::NewOnly) entry on a field that is
    /// not `createable`, or on an object with no `New<Object>`: the scope holds no field.
    NotCreateable,
    /// An [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS) entry on a field that is not
    /// a restricted picklist, so no value enum would have been generated.
    NotRestrictedPicklist,
    /// A [`VALUE_TYPE_FIELDS`](super::VALUE_TYPE_FIELDS) entry whose value type cannot hold
    /// the field's describe type, such as `DurationDays` on a `string` field.
    DescribeTypeNotAccepted,
}

impl fmt::Display for InapplicableReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnlistedObject => "the object is not listed in SOBJECTS",
            Self::FieldNotDescribed => "the committed describe has no such field",
            Self::NotCreateable => "the field is not createable, so New<Object> does not hold it",
            Self::NotRestrictedPicklist => "the field is not a restricted picklist",
            Self::DescribeTypeNotAccepted => "the value type cannot hold the describe type",
        })
    }
}
