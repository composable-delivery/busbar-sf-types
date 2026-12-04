//! [`Reference`] and [`Children`]: typed relationships between generated records.

use super::Record;

/// A reference field of one record type to another, as a generated zero-sized type, such as
/// `permission_set_assignment::references::PermissionSet`.
///
/// It types what the field's descriptor states by name:
/// [`reference_to`](super::SObjectFieldDescriptor::reference_to) and
/// [`relationship_name`](super::SObjectFieldDescriptor::relationship_name). A SOQL relationship
/// path (`PermissionSet.Name`), a semi-join and a typed read of the parent are built from it.
///
/// `sf-typegen` emits one per reference field and target object, in the module
/// `<object>::references`:
///
/// | Case | What is emitted |
/// |---|---|
/// | one target, its feature compiled in | a type named for the relationship, such as `references::PermissionSet` |
/// | several targets (polymorphic, such as `OwnerId` to `User` and `Group`) | nothing typed, even when only one target is listed: `reference_to` names every target, and the target of one value is the object whose `key_prefix` is its ID's |
/// | a target whose feature is off | the type, behind `#[cfg(feature = "sobject-<target>")]`: no feature is turned on by another |
/// | a target that is not listed, such as `User.ProfileId` to `Profile` | nothing typed: the field's descriptor still has `reference_to` `["Profile"]` and `relationship_name` `Profile`, and a query names the path as text |
/// | a field with no `relationshipName` | nothing: SOQL cannot follow it |
/// | a field whose describe type is not `reference` that names targets, such as `ApexTrigger.EntityDefinitionId` (`string`) | nothing typed: the field keeps its describe type, and `reference_to` records the targets as described |
///
/// So a `Reference` exists only for a `reference` field with exactly one target, and the
/// target is a listed object.
///
/// # Examples
///
/// What `sf-typegen` emits for `PermissionSetAssignment.PermissionSetId` and `AssigneeId`:
///
/// ```text
/// pub mod references {
///     #[cfg(feature = "sobject-permission-set")]
///     pub struct PermissionSet;
///     #[cfg(feature = "sobject-permission-set")]
///     impl Reference for PermissionSet {
///         type From = super::PermissionSetAssignment;
///         type To = crate::sobjects::permission_set::PermissionSet;
///         const FIELD: super::PermissionSetAssignmentField =
///             super::PermissionSetAssignmentField::PermissionSetId;
///         const RELATIONSHIP_NAME: &'static str = "PermissionSet";
///     }
///
///     #[cfg(feature = "sobject-user")]
///     pub struct Assignee;
///     #[cfg(feature = "sobject-user")]
///     impl Reference for Assignee {
///         type From = super::PermissionSetAssignment;
///         type To = crate::sobjects::user::User;
///         const FIELD: super::PermissionSetAssignmentField =
///             super::PermissionSetAssignmentField::AssigneeId;
///         const RELATIONSHIP_NAME: &'static str = "Assignee";
///     }
/// }
/// ```
pub trait Reference {
    /// The record that holds the reference field.
    type From: Record;
    /// The record the field points to.
    type To: Record;
    /// The reference field.
    const FIELD: <Self::From as Record>::Field;
    /// The name a SOQL path uses to follow the field, such as `Assignee`.
    const RELATIONSHIP_NAME: &'static str;
}

/// A child relationship of one record type, as a generated zero-sized type, such as
/// `permission_set::children::Assignments`.
///
/// It types a [`ChildRelationship`](super::ChildRelationship) of the parent's descriptor,
/// for a child subquery (`SELECT Id, (SELECT AssigneeId FROM Assignments) FROM
/// PermissionSet`). `sf-typegen` emits one per named child relationship whose child is
/// listed, in `<object>::children`, behind the child's feature; any other child
/// relationship is in the descriptor by name only.
///
/// # Examples
///
/// What `sf-typegen` emits for `PermissionSet`'s child relationship `Assignments`:
///
/// ```text
/// pub mod children {
///     #[cfg(feature = "sobject-permission-set-assignment")]
///     pub struct Assignments;
///     #[cfg(feature = "sobject-permission-set-assignment")]
///     impl Children for Assignments {
///         type Parent = super::PermissionSet;
///         type Child = crate::sobjects::permission_set_assignment::PermissionSetAssignment;
///         const RELATIONSHIP_NAME: &'static str = "Assignments";
///         const FIELD: crate::sobjects::permission_set_assignment::PermissionSetAssignmentField =
///             crate::sobjects::permission_set_assignment::PermissionSetAssignmentField::PermissionSetId;
///     }
/// }
/// ```
pub trait Children {
    /// The parent record.
    type Parent: Record;
    /// The child record.
    type Child: Record;
    /// The name a child subquery uses, such as `Assignments`.
    const RELATIONSHIP_NAME: &'static str;
    /// The child's reference field that holds the parent's ID, such as `PermissionSetId`.
    const FIELD: <Self::Child as Record>::Field;
}
