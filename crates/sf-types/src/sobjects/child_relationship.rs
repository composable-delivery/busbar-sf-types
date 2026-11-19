//! [`ChildRelationship`].

use serde::Serialize;

/// A relationship from an object to the records of another object that refer to it, from
/// the parent's describe (describe `childRelationships[]`).
///
/// For example, `User`'s relationship `PermissionSetAssignments` lists the
/// `PermissionSetAssignment` records whose `AssigneeId` is the user. A SOQL query follows it
/// by name in a subquery.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::{catalog, ChildRelationship};
///
/// let named: Vec<&ChildRelationship> = catalog()
///     .objects()
///     .iter()
///     .flat_map(|object| object.child_relationships)
///     .collect();
/// assert!(named.iter().all(|child| !child.relationship_name.is_empty()));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ChildRelationship {
    /// The name a SOQL subquery uses, such as `PermissionSetAssignments` (describe
    /// `relationshipName`).
    pub relationship_name: &'static str,
    /// The object whose records refer to the parent, such as `PermissionSetAssignment`
    /// (describe `childSObject`).
    pub child_sobject: &'static str,
    /// The child's reference field that holds the parent's ID, such as `AssigneeId`
    /// (describe `field`).
    pub field: &'static str,
    /// Whether deleting the parent deletes the children (describe `cascadeDelete`).
    pub cascade_delete: bool,
    /// Whether the parent cannot be deleted while a child refers to it (describe
    /// `restrictedDelete`).
    pub restricted_delete: bool,
}

/// Builds a child relationship in a `const` or `static`, the one way generated code makes
/// one, as [`SObjectDescriptor::new`](super::SObjectDescriptor::new) does for an object.
impl ChildRelationship {
    /// Returns the relationship `relationship_name` from the children `child_sobject`
    /// through their field `field`, with `cascade_delete` and `restricted_delete` `false`.
    #[must_use]
    pub const fn new(
        relationship_name: &'static str,
        child_sobject: &'static str,
        field: &'static str,
    ) -> Self {
        Self {
            relationship_name,
            child_sobject,
            field,
            cascade_delete: false,
            restricted_delete: false,
        }
    }

    /// Sets [`cascade_delete`](Self::cascade_delete).
    #[must_use]
    pub const fn with_cascade_delete(self, cascade_delete: bool) -> Self {
        Self {
            cascade_delete,
            ..self
        }
    }

    /// Sets [`restricted_delete`](Self::restricted_delete).
    #[must_use]
    pub const fn with_restricted_delete(self, restricted_delete: bool) -> Self {
        Self {
            restricted_delete,
            ..self
        }
    }
}
