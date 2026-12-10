//! The API versions a [`TypeDescriptor`] states for its type and the type's members, found in
//! the generated version table.

use super::member_versions::{find, members};
use super::{MemberVersions, VersionRange};
use crate::descriptor::{TypeDescriptor, TypeKind};
use crate::version_table;

/// The API versions in which an org is known to declare the type and its members. Only the
/// `api-versions` feature has these methods.
///
/// Each is found by the type's [`salesforce_name`](Self::salesforce_name) in one table that the
/// generator writes from an org's saved `describeMetadata` and `describeValueType` replies at
/// each of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS). The table has an
/// entry only for what the replies show absent at a supported version. The replies are not a
/// complete list of what an org declares, so no entry does not say that every version declares
/// the type or the member: its history is not known.
///
/// | Descriptor | Found |
/// |---|---|
/// | of a generated Metadata API type or enum | the entries under its Salesforce name |
/// | built with [`new`](Self::new) under the Salesforce name of a generated Metadata API type | those same entries |
/// | of a [`TypeKind::ToolingRecord`] or a [`TypeKind::Index`], or with no Salesforce name | nothing |
impl TypeDescriptor {
    /// The name the version table lists the type under.
    fn versioned_name(&self) -> Option<&'static str> {
        match self.kind {
            TypeKind::ToolingRecord | TypeKind::Index => None,
            TypeKind::MetadataComponent
            | TypeKind::Settings
            | TypeKind::MetadataBase
            | TypeKind::NestedValue
            | TypeKind::Enum => self.salesforce_name,
        }
    }

    /// Returns the supported versions in which an org is known to declare the type, or `None`
    /// when the type's history is not known.
    ///
    /// A type has a range when the replies show it absent at a supported version:
    /// `describeMetadata` lists it, or `describeValueType` lists its fields, at another
    /// version and not at that one. A type that the replies show only as the type of a field
    /// has no range: the field has one. An enum has none; its values have.
    /// [`undeclared_elements_at`](super::undeclared_elements_at) refuses a type at a version
    /// only when its range is `Some` and does not contain the version.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    ///
    /// assert_eq!(ApexClass::DESCRIPTOR.versions(), None);
    /// # }
    /// ```
    #[must_use]
    pub fn versions(&self) -> Option<VersionRange> {
        find(version_table::TYPES, self.versioned_name()?)
    }

    /// Returns the supported versions in which an org is known to declare the field named
    /// `wire_name` in the type, or `None` when the field's history is not known or the type
    /// has no such field.
    ///
    /// A field has a range when the replies list the fields of its type at a supported version
    /// without it and list it at another. The range is found under the name of the type and
    /// then, for a field merged in from the [`bases`](Self::bases), under each base that has
    /// the field, in the order of the bases.
    /// [`undeclared_elements_at`](super::undeclared_elements_at) refuses a field at a version
    /// only when its range is `Some` and does not contain the version.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    ///
    /// assert_eq!(ApexClass::DESCRIPTOR.field_versions("status"), None);
    /// # }
    /// ```
    #[must_use]
    pub fn field_versions(&self, wire_name: &str) -> Option<VersionRange> {
        let own = members(version_table::FIELDS, self.versioned_name());
        find(own, wire_name).or_else(|| {
            let mut bases = self.bases.iter().map(|base| base.get());
            bases.find_map(|base| base.field(wire_name).and(base.field_versions(wire_name)))
        })
    }

    /// Returns the [`declared_values`](Self::declared_values) that have a range, each with
    /// the supported versions in which an org is known to declare it, in order of their text;
    /// empty when no declared value has one.
    ///
    /// A value has a range when the replies list values for the enum at a supported version
    /// without it and list it at another.
    #[must_use]
    pub fn versioned_values(&self) -> &'static [MemberVersions] {
        members(version_table::VALUES, self.versioned_name())
    }

    /// Returns the supported versions in which an org is known to declare the value whose wire
    /// text is `value`, or `None` when the value's history is not known or `value` is not one
    /// of the [`declared_values`](Self::declared_values).
    ///
    /// It is the range that [`versioned_values`](Self::versioned_values) gives the value.
    /// [`undeclared_values_at`](super::undeclared_values_at) refuses a declared value at a
    /// version only when its range is `Some` and does not contain the version.
    #[must_use]
    pub fn value_versions(&self, value: &str) -> Option<VersionRange> {
        find(self.versioned_values(), value)
    }

    /// Returns the fields that an org declared in the type at earlier supported versions and
    /// does not declare at the last, each with the versions that are known to declare it, in
    /// order of name; empty when none is known.
    ///
    /// None of them is one of the [`fields`](Self::fields): the Rust type cannot hold it.
    /// [`undeclared_elements_at`](super::undeclared_elements_at) reports an element named for
    /// one at every version, with these versions as its
    /// [`declared_in`](crate::descriptor::UndeclaredElement::declared_in).
    #[must_use]
    pub fn former_fields(&self) -> &'static [MemberVersions] {
        members(version_table::FORMER_FIELDS, self.versioned_name())
    }

    /// Returns the values that an org declared for the enum at earlier supported versions and
    /// does not declare at the last, each with the versions that are known to declare it, in
    /// order of their text; empty when none is known.
    ///
    /// None of them is one of the [`declared_values`](Self::declared_values): a read refuses
    /// it. [`undeclared_values_at`](super::undeclared_values_at) reports an element that holds
    /// one at every version, with these versions as its
    /// [`declared_in`](crate::descriptor::UndeclaredValue::declared_in).
    #[must_use]
    pub fn former_values(&self) -> &'static [MemberVersions] {
        members(version_table::FORMER_VALUES, self.versioned_name())
    }
}
