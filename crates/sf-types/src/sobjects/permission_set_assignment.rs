//! The `PermissionSetAssignment` object, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`PermissionSetAssignment`] | the record, read from the server |
//! | [`NewPermissionSetAssignment`] | the fields a create sends |
//! | [`PermissionSetAssignmentField`] | one variant per field, with its facts |
//! | [`PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! The object has no restricted picklist and no secret field, so the module has no `…Value` enum
//! and no `PermissionSetAssignmentWithoutSecrets`; see [`ListedValue`](super::ListedValue) and [the
//! secret rule](super#a-field-that-holds-a-secret) for their shape. For an object with a createable
//! secret field, such as `PackageInstallRequest`, the `New<Object>` type leaves that field out and
//! lists it in [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type but the
//! field enum is a full serde value.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    DateTime, FieldType, NewRecord, Record, RecordField, SObjectApi, SObjectDescriptor,
    SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `PermissionSetAssignment` record (key prefix `0Pa`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
///
/// let record: PermissionSetAssignment =
///     serde_json::from_str(r#"{"attributes": {"type": "PermissionSetAssignment"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct PermissionSetAssignment {
    /// `Id`: the record's ID. Set by Salesforce.
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// `PermissionSetId`: a reference to `PermissionSet` (relationship `PermissionSet`). Set on
    /// create; not updateable.
    #[serde(
        rename = "PermissionSetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_set_id: Option<RecordId>,
    /// `PermissionSetGroupId`: a reference to `PermissionSetGroup` (relationship
    /// `PermissionSetGroup`). Set on create; not updateable.
    #[serde(
        rename = "PermissionSetGroupId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_set_group_id: Option<RecordId>,
    /// `AssigneeId`: a reference to `User` (relationship `Assignee`). Required on create; not
    /// updateable.
    #[serde(
        rename = "AssigneeId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub assignee_id: Option<RecordId>,
    /// `SystemModstamp`: an instant. Set by Salesforce.
    #[serde(
        rename = "SystemModstamp",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub system_modstamp: Option<DateTime>,
    /// `ExpirationDate`: an instant. Set on create; updateable.
    #[serde(
        rename = "ExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration_date: Option<DateTime>,
    /// `IsActive`: `true` or `false`. Set by Salesforce.
    #[serde(rename = "IsActive", default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// `IsRevoked`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(rename = "IsRevoked", default, skip_serializing_if = "Option::is_none")]
    pub is_revoked: Option<bool>,
}

impl Record for PermissionSetAssignment {
    const DESCRIPTOR: &'static SObjectDescriptor = &PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR;
    type Field = PermissionSetAssignmentField;
    const FIELDS: &'static [PermissionSetAssignmentField] = PermissionSetAssignmentField::ALL;
}

/// The fields a create of a `PermissionSetAssignment` sends.
///
/// `AssigneeId` must be given.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewPermissionSetAssignment {
    /// `PermissionSetId`: a reference to `PermissionSet`.
    #[serde(
        rename = "PermissionSetId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_set_id: Option<RecordId>,
    /// `PermissionSetGroupId`: a reference to `PermissionSetGroup`.
    #[serde(
        rename = "PermissionSetGroupId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_set_group_id: Option<RecordId>,
    /// `AssigneeId`: a reference to `User`. Required.
    #[serde(rename = "AssigneeId")]
    pub assignee_id: RecordId,
    /// `ExpirationDate`: an instant.
    #[serde(
        rename = "ExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration_date: Option<DateTime>,
}

impl NewPermissionSetAssignment {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    pub fn new(assignee_id: RecordId) -> Self {
        Self {
            permission_set_id: None,
            permission_set_group_id: None,
            assignee_id,
            expiration_date: None,
        }
    }
}

impl NewRecord for NewPermissionSetAssignment {
    type Record = PermissionSetAssignment;
    const SUPPLIED_AT_SEND: &'static [PermissionSetAssignmentField] = &[];
}

/// A field of `PermissionSetAssignment`, serialized as its API name.
///
/// Variant `n` is field `n` of [`PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PermissionSetAssignmentField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `PermissionSetId`.
    #[serde(rename = "PermissionSetId")]
    PermissionSetId,
    /// `PermissionSetGroupId`.
    #[serde(rename = "PermissionSetGroupId")]
    PermissionSetGroupId,
    /// `AssigneeId`.
    #[serde(rename = "AssigneeId")]
    AssigneeId,
    /// `SystemModstamp`.
    #[serde(rename = "SystemModstamp")]
    SystemModstamp,
    /// `ExpirationDate`.
    #[serde(rename = "ExpirationDate")]
    ExpirationDate,
    /// `IsActive`.
    #[serde(rename = "IsActive")]
    IsActive,
    /// `IsRevoked`.
    #[serde(rename = "IsRevoked")]
    IsRevoked,
}

impl RecordField for PermissionSetAssignmentField {
    type Record = PermissionSetAssignment;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::PermissionSetId,
        Self::PermissionSetGroupId,
        Self::AssigneeId,
        Self::SystemModstamp,
        Self::ExpirationDate,
        Self::IsActive,
        Self::IsRevoked,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::PermissionSetId => &FIELDS[1],
            Self::PermissionSetGroupId => &FIELDS[2],
            Self::AssigneeId => &FIELDS[3],
            Self::SystemModstamp => &FIELDS[4],
            Self::ExpirationDate => &FIELDS[5],
            Self::IsActive => &FIELDS[6],
            Self::IsRevoked => &FIELDS[7],
        }
    }
}

/// The facts of `PermissionSetAssignment`.
pub static PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR: SObjectDescriptor =
    SObjectDescriptor::new(
        "PermissionSetAssignment",
        "PermissionSetAssignment",
        "sobjects::permission_set_assignment",
        "sobject-permission-set-assignment",
        SObjectApi::Rest,
    )
    .with_key_prefix(KeyPrefix::from_static("0Pa"))
    .with_createable(true)
    .with_updateable(true)
    .with_deletable(true)
    .with_queryable(true)
    .with_retrieveable(true)
    .with_fields(&FIELDS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 8] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new(
        "PermissionSetId",
        "permission_set_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["PermissionSet"])
    .with_relationship_name("PermissionSet"),
    SObjectFieldDescriptor::new(
        "PermissionSetGroupId",
        "permission_set_group_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["PermissionSetGroup"])
    .with_relationship_name("PermissionSetGroup"),
    SObjectFieldDescriptor::new("AssigneeId", "assignee_id", FieldType::Reference, "tns:ID")
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["User"])
        .with_relationship_name("Assignee"),
    SObjectFieldDescriptor::new(
        "SystemModstamp",
        "system_modstamp",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "ExpirationDate",
        "expiration_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new("IsActive", "is_active", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new("IsRevoked", "is_revoked", FieldType::Boolean, "xsd:boolean")
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
];

/// The typed references of [`PermissionSetAssignment`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `PermissionSetId` to `PermissionSet`, followed in SOQL as `PermissionSet`.
    #[cfg(all(
        feature = "sobject-permission-set-assignment",
        feature = "sobject-permission-set"
    ))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PermissionSet;

    #[cfg(all(
        feature = "sobject-permission-set-assignment",
        feature = "sobject-permission-set"
    ))]
    impl super::super::Reference for PermissionSet {
        type From = super::PermissionSetAssignment;
        type To = super::super::permission_set::PermissionSet;
        const FIELD: super::PermissionSetAssignmentField =
            super::PermissionSetAssignmentField::PermissionSetId;
        const RELATIONSHIP_NAME: &'static str = "PermissionSet";
    }

    /// `AssigneeId` to `User`, followed in SOQL as `Assignee`.
    #[cfg(all(
        feature = "sobject-permission-set-assignment",
        feature = "sobject-user"
    ))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Assignee;

    #[cfg(all(
        feature = "sobject-permission-set-assignment",
        feature = "sobject-user"
    ))]
    impl super::super::Reference for Assignee {
        type From = super::PermissionSetAssignment;
        type To = super::super::user::User;
        const FIELD: super::PermissionSetAssignmentField =
            super::PermissionSetAssignmentField::AssigneeId;
        const RELATIONSHIP_NAME: &'static str = "Assignee";
    }
}
