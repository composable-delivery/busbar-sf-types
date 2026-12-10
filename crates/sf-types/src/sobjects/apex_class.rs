//! The `ApexClass` object of the Tooling API, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`ApexClass`] | the record, read from the server |
//! | [`NewApexClass`] | the fields a create sends |
//! | [`ApexClassField`] | one variant per field, with its facts |
//! | [`ApexClassStatusValue`] | the values of `Status` |
//! | [`ApexClassManageableStateValue`] | the values of `ManageableState` |
//! | [`APEX_CLASS_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`], which a create sends;
//! the record holds a [`Picklist`] of it, which keeps any text read. The object has no secret
//! field, so the module has no `ApexClassWithoutSecrets`; see [the secret
//! rule](super#a-field-that-holds-a-secret) for its shape. For an object with a createable secret
//! field, such as `PackageInstallRequest`, the `New<Object>` type leaves that field out and lists
//! it in [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type but the field
//! enum is a full serde value.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    DateTime, FieldType, ListedValue, NewRecord, Picklist, Record, RecordField, SObjectApi,
    SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `ApexClass` record (key prefix `01p`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::apex_class::ApexClass;
///
/// let record: ApexClass =
///     serde_json::from_str(r#"{"attributes": {"type": "ApexClass"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ApexClass {
    /// `Id`: the record's ID. Set by Salesforce.
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// `NamespacePrefix`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "NamespacePrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub namespace_prefix: Option<String>,
    /// `Name`: text of at most 255 characters. Required on create; updateable.
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `ApiVersion`: a number. Required on create; updateable.
    #[serde(
        rename = "ApiVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub api_version: Option<f64>,
    /// `Status`: one of [`ApexClassStatusValue`]. Required on create; updateable.
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Picklist<ApexClassStatusValue>>,
    /// `IsValid`: `true` or `false`. Set on create; updateable.
    #[serde(rename = "IsValid", default, skip_serializing_if = "Option::is_none")]
    pub is_valid: Option<bool>,
    /// `BodyCrc`: a number. Set on create; updateable.
    #[serde(rename = "BodyCrc", default, skip_serializing_if = "Option::is_none")]
    pub body_crc: Option<f64>,
    /// `Body`: long text of at most 1000000 characters. Set on create; updateable.
    #[serde(rename = "Body", default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `LengthWithoutComments`: a whole number. Required on create; updateable.
    #[serde(
        rename = "LengthWithoutComments",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub length_without_comments: Option<i32>,
    /// `CreatedDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "CreatedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_date: Option<DateTime>,
    /// `CreatedById`: a reference to `User` (relationship `CreatedBy`). Set by Salesforce.
    #[serde(
        rename = "CreatedById",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub created_by_id: Option<RecordId>,
    /// `LastModifiedDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastModifiedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified_date: Option<DateTime>,
    /// `LastModifiedById`: a reference to `User` (relationship `LastModifiedBy`). Set by
    /// Salesforce.
    #[serde(
        rename = "LastModifiedById",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified_by_id: Option<RecordId>,
    /// `SystemModstamp`: an instant. Set by Salesforce.
    #[serde(
        rename = "SystemModstamp",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub system_modstamp: Option<DateTime>,
    /// `ManageableState`: one of [`ApexClassManageableStateValue`]. Set by Salesforce.
    #[serde(
        rename = "ManageableState",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub manageable_state: Option<Picklist<ApexClassManageableStateValue>>,
    /// `SymbolTable`: a structured value, a `serde_json::Value` today; holding its metadata type is
    /// a later slice. Set by Salesforce.
    #[serde(
        rename = "SymbolTable",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub symbol_table: Option<serde_json::Value>,
    /// `Metadata`: a structured value, a `serde_json::Value` today; holding its metadata type is a
    /// later slice. Set on create; updateable.
    #[serde(rename = "Metadata", default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    /// `FullName`: text of at most 255 characters. Set by Salesforce.
    #[serde(rename = "FullName", default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}

impl Record for ApexClass {
    const DESCRIPTOR: &'static SObjectDescriptor = &APEX_CLASS_SOBJECT_DESCRIPTOR;
    type Field = ApexClassField;
    const FIELDS: &'static [ApexClassField] = ApexClassField::ALL;
}

/// The fields a create of a `ApexClass` sends.
///
/// `Name`, `ApiVersion`, `Status` and `LengthWithoutComments` must be given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewApexClass {
    /// `Name`: text of at most 255 characters. Required.
    #[serde(rename = "Name")]
    pub name: String,
    /// `ApiVersion`: a number. Required.
    #[serde(rename = "ApiVersion")]
    pub api_version: f64,
    /// `Status`: one of [`ApexClassStatusValue`]. Required.
    #[serde(rename = "Status")]
    pub status: ApexClassStatusValue,
    /// `IsValid`: `true` or `false`.
    #[serde(rename = "IsValid", default, skip_serializing_if = "Option::is_none")]
    pub is_valid: Option<bool>,
    /// `BodyCrc`: a number.
    #[serde(rename = "BodyCrc", default, skip_serializing_if = "Option::is_none")]
    pub body_crc: Option<f64>,
    /// `Body`: long text of at most 1000000 characters.
    #[serde(rename = "Body", default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `LengthWithoutComments`: a whole number. Required.
    #[serde(rename = "LengthWithoutComments")]
    pub length_without_comments: i32,
    /// `Metadata`: a structured value, a `serde_json::Value` today; holding its metadata type is a
    /// later slice.
    #[serde(rename = "Metadata", default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl NewApexClass {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    pub fn new(
        name: String,
        api_version: f64,
        status: ApexClassStatusValue,
        length_without_comments: i32,
    ) -> Self {
        Self {
            name,
            api_version,
            status,
            is_valid: None,
            body_crc: None,
            body: None,
            length_without_comments,
            metadata: None,
        }
    }
}

impl NewRecord for NewApexClass {
    type Record = ApexClass;
    const SUPPLIED_AT_SEND: &'static [ApexClassField] = &[];
}

/// A field of `ApexClass`, serialized as its API name.
///
/// Variant `n` is field `n` of [`APEX_CLASS_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ApexClassField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `NamespacePrefix`.
    #[serde(rename = "NamespacePrefix")]
    NamespacePrefix,
    /// `Name`.
    #[serde(rename = "Name")]
    Name,
    /// `ApiVersion`.
    #[serde(rename = "ApiVersion")]
    ApiVersion,
    /// `Status`.
    #[serde(rename = "Status")]
    Status,
    /// `IsValid`.
    #[serde(rename = "IsValid")]
    IsValid,
    /// `BodyCrc`.
    #[serde(rename = "BodyCrc")]
    BodyCrc,
    /// `Body`.
    #[serde(rename = "Body")]
    Body,
    /// `LengthWithoutComments`.
    #[serde(rename = "LengthWithoutComments")]
    LengthWithoutComments,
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
    /// `ManageableState`.
    #[serde(rename = "ManageableState")]
    ManageableState,
    /// `SymbolTable`.
    #[serde(rename = "SymbolTable")]
    SymbolTable,
    /// `Metadata`.
    #[serde(rename = "Metadata")]
    Metadata,
    /// `FullName`.
    #[serde(rename = "FullName")]
    FullName,
}

impl RecordField for ApexClassField {
    type Record = ApexClass;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::NamespacePrefix,
        Self::Name,
        Self::ApiVersion,
        Self::Status,
        Self::IsValid,
        Self::BodyCrc,
        Self::Body,
        Self::LengthWithoutComments,
        Self::CreatedDate,
        Self::CreatedById,
        Self::LastModifiedDate,
        Self::LastModifiedById,
        Self::SystemModstamp,
        Self::ManageableState,
        Self::SymbolTable,
        Self::Metadata,
        Self::FullName,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::NamespacePrefix => &FIELDS[1],
            Self::Name => &FIELDS[2],
            Self::ApiVersion => &FIELDS[3],
            Self::Status => &FIELDS[4],
            Self::IsValid => &FIELDS[5],
            Self::BodyCrc => &FIELDS[6],
            Self::Body => &FIELDS[7],
            Self::LengthWithoutComments => &FIELDS[8],
            Self::CreatedDate => &FIELDS[9],
            Self::CreatedById => &FIELDS[10],
            Self::LastModifiedDate => &FIELDS[11],
            Self::LastModifiedById => &FIELDS[12],
            Self::SystemModstamp => &FIELDS[13],
            Self::ManageableState => &FIELDS[14],
            Self::SymbolTable => &FIELDS[15],
            Self::Metadata => &FIELDS[16],
            Self::FullName => &FIELDS[17],
        }
    }
}

/// A value of `ApexClass.Status`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ApexClassStatusValue {
    /// `Inactive`.
    #[serde(rename = "Inactive")]
    Inactive,
    /// `Active`.
    #[serde(rename = "Active")]
    Active,
    /// `Deleted`.
    #[serde(rename = "Deleted")]
    Deleted,
}

impl ListedValue for ApexClassStatusValue {
    const LISTED: &'static [Self] = &[Self::Inactive, Self::Active, Self::Deleted];

    fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => "Inactive",
            Self::Active => "Active",
            Self::Deleted => "Deleted",
        }
    }
}

/// A value of `ApexClass.ManageableState`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ApexClassManageableStateValue {
    /// `released`.
    #[serde(rename = "released")]
    Released,
    /// `deleted`.
    #[serde(rename = "deleted")]
    Deleted,
    /// `deprecated`.
    #[serde(rename = "deprecated")]
    Deprecated,
    /// `installed`.
    #[serde(rename = "installed")]
    Installed,
    /// `beta`.
    #[serde(rename = "beta")]
    Beta,
    /// `unmanaged`.
    #[serde(rename = "unmanaged")]
    Unmanaged,
    /// `installedEditable`.
    #[serde(rename = "installedEditable")]
    InstalledEditable,
    /// `deprecatedEditable`.
    #[serde(rename = "deprecatedEditable")]
    DeprecatedEditable,
}

impl ListedValue for ApexClassManageableStateValue {
    const LISTED: &'static [Self] = &[
        Self::Released,
        Self::Deleted,
        Self::Deprecated,
        Self::Installed,
        Self::Beta,
        Self::Unmanaged,
        Self::InstalledEditable,
        Self::DeprecatedEditable,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Released => "released",
            Self::Deleted => "deleted",
            Self::Deprecated => "deprecated",
            Self::Installed => "installed",
            Self::Beta => "beta",
            Self::Unmanaged => "unmanaged",
            Self::InstalledEditable => "installedEditable",
            Self::DeprecatedEditable => "deprecatedEditable",
        }
    }
}

/// The facts of `ApexClass`.
pub static APEX_CLASS_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "ApexClass",
    "ApexClass",
    "sobjects::apex_class",
    "sobject-apex-class",
    SObjectApi::Tooling,
)
.with_key_prefix(KeyPrefix::from_static("01p"))
.with_createable(true)
.with_updateable(true)
.with_deletable(true)
.with_queryable(true)
.with_retrieveable(true)
.with_searchable(true)
.with_replicateable(true)
.with_fields(&FIELDS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 18] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new(
        "NamespacePrefix",
        "namespace_prefix",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(15)
    .with_byte_length(45),
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(255)
        .with_byte_length(765),
    SObjectFieldDescriptor::new("ApiVersion", "api_version", FieldType::Double, "xsd:double")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_precision(18)
        .with_scale(1),
    SObjectFieldDescriptor::new("Status", "status", FieldType::Picklist, "xsd:string")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_restricted_picklist(true)
        .with_picklist_values(&["Inactive", "Active", "Deleted"]),
    SObjectFieldDescriptor::new("IsValid", "is_valid", FieldType::Boolean, "xsd:boolean")
        .with_createable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new("BodyCrc", "body_crc", FieldType::Double, "xsd:double")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_precision(18),
    SObjectFieldDescriptor::new("Body", "body", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_length(1000000)
        .with_byte_length(3000000),
    SObjectFieldDescriptor::new(
        "LengthWithoutComments",
        "length_without_comments",
        FieldType::Int,
        "xsd:int",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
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
        "ManageableState",
        "manageable_state",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "released",
        "deleted",
        "deprecated",
        "installed",
        "beta",
        "unmanaged",
        "installedEditable",
        "deprecatedEditable",
    ]),
    SObjectFieldDescriptor::new(
        "SymbolTable",
        "symbol_table",
        FieldType::ComplexValue,
        "urn:SymbolTable",
    )
    .with_nillable(true),
    SObjectFieldDescriptor::new("Metadata", "metadata", FieldType::ComplexValue, "ApexClass")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true),
    SObjectFieldDescriptor::new("FullName", "full_name", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765),
];

/// The typed references of [`ApexClass`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(all(feature = "sobject-apex-class", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(all(feature = "sobject-apex-class", feature = "sobject-user"))]
    impl super::super::Reference for CreatedBy {
        type From = super::ApexClass;
        type To = super::super::user::User;
        const FIELD: super::ApexClassField = super::ApexClassField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(all(feature = "sobject-apex-class", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(all(feature = "sobject-apex-class", feature = "sobject-user"))]
    impl super::super::Reference for LastModifiedBy {
        type From = super::ApexClass;
        type To = super::super::user::User;
        const FIELD: super::ApexClassField = super::ApexClassField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }
}
