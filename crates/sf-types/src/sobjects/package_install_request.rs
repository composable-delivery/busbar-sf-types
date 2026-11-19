//! The `PackageInstallRequest` object of the Tooling API, generated from its describe at API
//! version 68.0.
//!
//! [`PackageInstallRequest`] is the declared type `packaging::packages::PackageInstallRequest`,
//! re-exported here with the items written beside it: one type per object. This module adds the
//! field enum, the descriptor and `impl Record`.
//!
//! | Item | |
//! |---|---|
//! | [`PackageInstallRequest`] | the record, read from the server |
//! | [`PackageInstallRequestWithoutSecrets`] | the record without its secret fields |
//! | [`NewPackageInstallRequest`] | the fields a create sends |
//! | [`PackageInstallRequestField`] | one variant per field, with its facts |
//! | [`PackageInstallRequestNameConflictResolutionValue`] | the values of `NameConflictResolution` |
//! | [`PackageInstallRequestSecurityTypeValue`] | the values of `SecurityType` |
//! | [`PackageInstallRequestPackageInstallSourceValue`] | the values of `PackageInstallSource` |
//! | [`PackageInstallRequestStatusValue`] | the values of `Status` |
//! | [`PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`](super::ListedValue),
//! which a create sends; the record holds a [`Picklist`](super::Picklist) of it, which keeps any
//! text read. A secret field is a `secrecy::SecretString`, so [`PackageInstallRequest`] is
//! `Deserialize` only, with a redacted `Debug`; [`PackageInstallRequestWithoutSecrets`] is the full
//! serde value (see [the secret rule](super#a-field-that-holds-a-secret)).
//! [`NewPackageInstallRequest`] leaves out the createable secret `Password` and lists it in
//! [`NewRecord::SUPPLIED_AT_SEND`].
//!
//! Every `datetime` field is a [`DateTime`](super::DateTime), which writes three fraction digits
//! when the millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    ChildRelationship, FieldType, NewRecord, Record, RecordField, SObjectApi, SObjectDescriptor,
    SObjectFieldDescriptor,
};
use crate::record_id::KeyPrefix;

pub use crate::packaging::packages::{
    PackageInstallRequest, PackageInstallRequestNameConflictResolutionValue,
    PackageInstallRequestPackageInstallSourceValue, PackageInstallRequestSecurityTypeValue,
    PackageInstallRequestStatusValue, PackageInstallRequestWithoutSecrets,
};

impl Record for PackageInstallRequest {
    const DESCRIPTOR: &'static SObjectDescriptor = &PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR;
    type Field = PackageInstallRequestField;
    const FIELDS: &'static [PackageInstallRequestField] = PackageInstallRequestField::ALL;
}

impl Record for PackageInstallRequestWithoutSecrets {
    const DESCRIPTOR: &'static SObjectDescriptor = &PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR;
    type Field = PackageInstallRequestField;
    const FIELDS: &'static [PackageInstallRequestField] = &[
        PackageInstallRequestField::Id,
        PackageInstallRequestField::IsDeleted,
        PackageInstallRequestField::CreatedDate,
        PackageInstallRequestField::CreatedById,
        PackageInstallRequestField::LastModifiedDate,
        PackageInstallRequestField::LastModifiedById,
        PackageInstallRequestField::SystemModstamp,
        PackageInstallRequestField::SubscriberPackageVersionKey,
        PackageInstallRequestField::NameConflictResolution,
        PackageInstallRequestField::SecurityType,
        PackageInstallRequestField::PackageInstallSource,
        PackageInstallRequestField::ProfileMappings,
        PackageInstallRequestField::EnableRss,
        PackageInstallRequestField::UpgradeType,
        PackageInstallRequestField::ApexCompileType,
        PackageInstallRequestField::SkipHandlers,
        PackageInstallRequestField::Status,
        PackageInstallRequestField::Errors,
    ];
}

/// The fields a create of a `PackageInstallRequest` sends.
///
/// `SubscriberPackageVersionKey`, `NameConflictResolution` and `SecurityType` must be given. The
/// secret `Password` is left out: the crate that sends the create supplies it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewPackageInstallRequest {
    /// `SubscriberPackageVersionKey`: text of at most 18 characters. Required.
    #[serde(rename = "SubscriberPackageVersionKey")]
    pub subscriber_package_version_key: String,
    /// `NameConflictResolution`: one of [`PackageInstallRequestNameConflictResolutionValue`].
    /// Required.
    #[serde(rename = "NameConflictResolution")]
    pub name_conflict_resolution: PackageInstallRequestNameConflictResolutionValue,
    /// `SecurityType`: one of [`PackageInstallRequestSecurityTypeValue`]. Required.
    #[serde(rename = "SecurityType")]
    pub security_type: PackageInstallRequestSecurityTypeValue,
    /// `PackageInstallSource`: one of [`PackageInstallRequestPackageInstallSourceValue`].
    #[serde(
        rename = "PackageInstallSource",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub package_install_source: Option<PackageInstallRequestPackageInstallSourceValue>,
    /// `ProfileMappings`: a `serde_json::Value`, the declared type.
    #[serde(
        rename = "ProfileMappings",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub profile_mappings: Option<serde_json::Value>,
    /// `EnableRss`: `true` or `false`.
    #[serde(rename = "EnableRss", default, skip_serializing_if = "Option::is_none")]
    pub enable_rss: Option<bool>,
    /// `UpgradeType`: text of at most 15 characters.
    #[serde(
        rename = "UpgradeType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub upgrade_type: Option<String>,
    /// `ApexCompileType`: text of at most 15 characters.
    #[serde(
        rename = "ApexCompileType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub apex_compile_type: Option<String>,
    /// `SkipHandlers`: text of at most 255 characters.
    #[serde(
        rename = "SkipHandlers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub skip_handlers: Option<String>,
}

impl NewPackageInstallRequest {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    pub fn new(
        subscriber_package_version_key: String,
        name_conflict_resolution: PackageInstallRequestNameConflictResolutionValue,
        security_type: PackageInstallRequestSecurityTypeValue,
    ) -> Self {
        Self {
            subscriber_package_version_key,
            name_conflict_resolution,
            security_type,
            package_install_source: None,
            profile_mappings: None,
            enable_rss: None,
            upgrade_type: None,
            apex_compile_type: None,
            skip_handlers: None,
        }
    }
}

impl NewRecord for NewPackageInstallRequest {
    type Record = PackageInstallRequest;
    const SUPPLIED_AT_SEND: &'static [PackageInstallRequestField] =
        &[PackageInstallRequestField::Password];
}

/// A field of `PackageInstallRequest`, serialized as its API name.
///
/// Variant `n` is field `n` of [`PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PackageInstallRequestField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `IsDeleted`.
    #[serde(rename = "IsDeleted")]
    IsDeleted,
    /// `CreatedDate`.
    #[serde(rename = "CreatedDate")]
    CreatedDate,
    /// `CreatedById`.
    #[serde(rename = "CreatedById")]
    CreatedById,
    /// `LastModifiedDate`.
    #[serde(rename = "LastModifiedDate")]
    LastModifiedDate,
    /// `LastModifiedById`.
    #[serde(rename = "LastModifiedById")]
    LastModifiedById,
    /// `SystemModstamp`.
    #[serde(rename = "SystemModstamp")]
    SystemModstamp,
    /// `SubscriberPackageVersionKey`.
    #[serde(rename = "SubscriberPackageVersionKey")]
    SubscriberPackageVersionKey,
    /// `NameConflictResolution`.
    #[serde(rename = "NameConflictResolution")]
    NameConflictResolution,
    /// `SecurityType`.
    #[serde(rename = "SecurityType")]
    SecurityType,
    /// `PackageInstallSource`.
    #[serde(rename = "PackageInstallSource")]
    PackageInstallSource,
    /// `ProfileMappings`.
    #[serde(rename = "ProfileMappings")]
    ProfileMappings,
    /// `Password`.
    #[serde(rename = "Password")]
    Password,
    /// `EnableRss`.
    #[serde(rename = "EnableRss")]
    EnableRss,
    /// `UpgradeType`.
    #[serde(rename = "UpgradeType")]
    UpgradeType,
    /// `ApexCompileType`.
    #[serde(rename = "ApexCompileType")]
    ApexCompileType,
    /// `SkipHandlers`.
    #[serde(rename = "SkipHandlers")]
    SkipHandlers,
    /// `Status`.
    #[serde(rename = "Status")]
    Status,
    /// `Errors`.
    #[serde(rename = "Errors")]
    Errors,
}

impl RecordField for PackageInstallRequestField {
    type Record = PackageInstallRequest;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::IsDeleted,
        Self::CreatedDate,
        Self::CreatedById,
        Self::LastModifiedDate,
        Self::LastModifiedById,
        Self::SystemModstamp,
        Self::SubscriberPackageVersionKey,
        Self::NameConflictResolution,
        Self::SecurityType,
        Self::PackageInstallSource,
        Self::ProfileMappings,
        Self::Password,
        Self::EnableRss,
        Self::UpgradeType,
        Self::ApexCompileType,
        Self::SkipHandlers,
        Self::Status,
        Self::Errors,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::IsDeleted => &FIELDS[1],
            Self::CreatedDate => &FIELDS[2],
            Self::CreatedById => &FIELDS[3],
            Self::LastModifiedDate => &FIELDS[4],
            Self::LastModifiedById => &FIELDS[5],
            Self::SystemModstamp => &FIELDS[6],
            Self::SubscriberPackageVersionKey => &FIELDS[7],
            Self::NameConflictResolution => &FIELDS[8],
            Self::SecurityType => &FIELDS[9],
            Self::PackageInstallSource => &FIELDS[10],
            Self::ProfileMappings => &FIELDS[11],
            Self::Password => &FIELDS[12],
            Self::EnableRss => &FIELDS[13],
            Self::UpgradeType => &FIELDS[14],
            Self::ApexCompileType => &FIELDS[15],
            Self::SkipHandlers => &FIELDS[16],
            Self::Status => &FIELDS[17],
            Self::Errors => &FIELDS[18],
        }
    }
}

/// The facts of `PackageInstallRequest`.
pub static PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "PackageInstallRequest",
    "PackageInstallRequest",
    "sobjects::package_install_request",
    "sobject-package-install-request",
    SObjectApi::Tooling,
)
.with_key_prefix(KeyPrefix::from_static("0Hf"))
.with_createable(true)
.with_queryable(true)
.with_retrieveable(true)
.with_fields(&FIELDS)
.with_child_relationships(&CHILD_RELATIONSHIPS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 19] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new("IsDeleted", "is_deleted", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "CreatedDate",
        "created_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "CreatedById",
        "created_by_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["User"])
    .with_relationship_name("CreatedBy"),
    SObjectFieldDescriptor::new(
        "LastModifiedDate",
        "last_modified_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "LastModifiedById",
        "last_modified_by_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["User"])
    .with_relationship_name("LastModifiedBy"),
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
        "SubscriberPackageVersionKey",
        "subscriber_package_version_key",
        FieldType::String,
        "xsd:string",
    )
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(54),
    SObjectFieldDescriptor::new(
        "NameConflictResolution",
        "name_conflict_resolution",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(255)
    .with_byte_length(765)
    .with_restricted_picklist(true)
    .with_picklist_values(&["RenameAllForTest", "RenameMetadata", "Block"]),
    SObjectFieldDescriptor::new(
        "SecurityType",
        "security_type",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(255)
    .with_byte_length(765)
    .with_restricted_picklist(true)
    .with_picklist_values(&["Full", "None", "Custom", "Push"]),
    SObjectFieldDescriptor::new(
        "PackageInstallSource",
        "package_install_source",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(255)
    .with_byte_length(765)
    .with_restricted_picklist(true)
    .with_picklist_values(&["U", "R", "D", "S", "A"]),
    SObjectFieldDescriptor::new(
        "ProfileMappings",
        "profile_mappings",
        FieldType::ComplexValue,
        "SubscriberPackageProfileMappings",
    )
    .with_nillable(true)
    .with_createable(true),
    SObjectFieldDescriptor::new("Password", "password", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(100)
        .with_byte_length(300)
        .with_secret(true),
    SObjectFieldDescriptor::new("EnableRss", "enable_rss", FieldType::Boolean, "xsd:boolean")
        .with_createable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "UpgradeType",
        "upgrade_type",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(15)
    .with_byte_length(45),
    SObjectFieldDescriptor::new(
        "ApexCompileType",
        "apex_compile_type",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(15)
    .with_byte_length(45),
    SObjectFieldDescriptor::new(
        "SkipHandlers",
        "skip_handlers",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(255)
    .with_byte_length(765),
    SObjectFieldDescriptor::new("Status", "status", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_restricted_picklist(true)
        .with_picklist_values(&["InProgress", "Success", "Error", "Unknown", "Canceled"]),
    SObjectFieldDescriptor::new(
        "Errors",
        "errors",
        FieldType::ComplexValue,
        "SubscriberPackageInstallErrors",
    )
    .with_nillable(true),
];

/// The named child relationships, ordered by relationship name.
static CHILD_RELATIONSHIPS: [ChildRelationship; 1] = [ChildRelationship::new(
    "PackageInstallRequestErrors",
    "PackageVersionInstallRequestError",
    "ParentRequestId",
)
.with_cascade_delete(true)];

/// The typed references of [`PackageInstallRequest`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(all(feature = "sobject-package-install-request", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(all(feature = "sobject-package-install-request", feature = "sobject-user"))]
    impl super::super::Reference for CreatedBy {
        type From = super::PackageInstallRequest;
        type To = super::super::user::User;
        const FIELD: super::PackageInstallRequestField =
            super::PackageInstallRequestField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(all(feature = "sobject-package-install-request", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(all(feature = "sobject-package-install-request", feature = "sobject-user"))]
    impl super::super::Reference for LastModifiedBy {
        type From = super::PackageInstallRequest;
        type To = super::super::user::User;
        const FIELD: super::PackageInstallRequestField =
            super::PackageInstallRequestField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }
}
