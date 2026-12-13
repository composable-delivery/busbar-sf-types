//! The `ActiveScratchOrg` object, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`ActiveScratchOrg`] | the record, read from the server |
//! | [`NewActiveScratchOrg`] | the fields a create sends |
//! | [`ActiveScratchOrgField`] | one variant per field, with its facts |
//! | [`ActiveScratchOrgEditionValue`] | the values of `Edition` |
//! | [`ACTIVE_SCRATCH_ORG_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`], which a create sends;
//! the record holds a [`Picklist`] of it, which keeps any text read. The object has no secret
//! field, so the module has no `ActiveScratchOrgWithoutSecrets`; see [the secret
//! rule](super#a-field-that-holds-a-secret) for its shape. For an object with a createable secret
//! field, such as `PackageInstallRequest`, the `New<Object>` type leaves that field out and lists
//! it in [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type but the field
//! enum is a full serde value.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    ChildRelationship, DateTime, FieldType, ListedValue, NewRecord, Picklist, Record, RecordField,
    SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `ActiveScratchOrg` record (key prefix `2AS`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::active_scratch_org::ActiveScratchOrg;
///
/// let record: ActiveScratchOrg =
///     serde_json::from_str(r#"{"attributes": {"type": "ActiveScratchOrg"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ActiveScratchOrg {
    /// `Id`: the record's ID. Set by Salesforce.
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// `OwnerId`: a reference to `Group` or `User` (relationship `Owner`). Set on create;
    /// updateable.
    #[serde(rename = "OwnerId", default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<RecordId>,
    /// `IsDeleted`: `true` or `false`. Set by Salesforce.
    #[serde(rename = "IsDeleted", default, skip_serializing_if = "Option::is_none")]
    pub is_deleted: Option<bool>,
    /// `Name`: text of at most 255 characters. Set by Salesforce.
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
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
    /// `LastViewedDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastViewedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_viewed_date: Option<DateTime>,
    /// `LastReferencedDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastReferencedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_referenced_date: Option<DateTime>,
    /// `ScratchOrg`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "ScratchOrg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scratch_org: Option<String>,
    /// `ScratchOrgInfoId`: a reference to `ScratchOrgInfo` (relationship `ScratchOrgInfo`). Set by
    /// Salesforce.
    #[serde(
        rename = "ScratchOrgInfoId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scratch_org_info_id: Option<RecordId>,
    /// `Description`: long text of at most 2000 characters. Set on create; updateable.
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// `Features`: long text of at most 10000 characters. Set by Salesforce.
    #[serde(rename = "Features", default, skip_serializing_if = "Option::is_none")]
    pub features: Option<String>,
    /// `Edition`: one of [`ActiveScratchOrgEditionValue`]. Set by Salesforce.
    #[serde(rename = "Edition", default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<Picklist<ActiveScratchOrgEditionValue>>,
    /// `SignupTrialDays`: a whole number. Set by Salesforce.
    #[serde(
        rename = "SignupTrialDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_trial_days: Option<i32>,
    /// `ExpirationDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "ExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration_date: Option<jiff::civil::Date>,
    /// `SignupInstance`: text of at most 8 characters. Set by Salesforce.
    #[serde(
        rename = "SignupInstance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_instance: Option<String>,
    /// `Namespace`: text of at most 9 characters. Set by Salesforce.
    #[serde(rename = "Namespace", default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `SignupUsername`: text of at most 80 characters. Set by Salesforce.
    #[serde(
        rename = "SignupUsername",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_username: Option<String>,
    /// `SignupEmail`: an email address. Set by Salesforce.
    #[serde(
        rename = "SignupEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_email: Option<String>,
    /// `OrgName`: text of at most 80 characters. Set by Salesforce.
    #[serde(rename = "OrgName", default, skip_serializing_if = "Option::is_none")]
    pub org_name: Option<String>,
    /// `LastLoginDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "LastLoginDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_login_date: Option<jiff::civil::Date>,
    /// `HasSampleData`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "HasSampleData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_sample_data: Option<bool>,
    /// `Snapshot`: text of at most 80 characters. Set by Salesforce.
    #[serde(rename = "Snapshot", default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
}

impl Record for ActiveScratchOrg {
    const DESCRIPTOR: &'static SObjectDescriptor = &ACTIVE_SCRATCH_ORG_SOBJECT_DESCRIPTOR;
    type Field = ActiveScratchOrgField;
    const FIELDS: &'static [ActiveScratchOrgField] = ActiveScratchOrgField::ALL;
}

/// The fields a create of a `ActiveScratchOrg` sends.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewActiveScratchOrg {
    /// `OwnerId`: a reference to `Group` or `User`.
    #[serde(rename = "OwnerId", default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<RecordId>,
    /// `Description`: long text of at most 2000 characters.
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
}

impl NewActiveScratchOrg {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    pub fn new() -> Self {
        Self {
            owner_id: None,
            description: None,
        }
    }
}

impl NewRecord for NewActiveScratchOrg {
    type Record = ActiveScratchOrg;
    const SUPPLIED_AT_SEND: &'static [ActiveScratchOrgField] = &[];
}

/// A field of `ActiveScratchOrg`, serialized as its API name.
///
/// Variant `n` is field `n` of [`ACTIVE_SCRATCH_ORG_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ActiveScratchOrgField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `OwnerId`.
    #[serde(rename = "OwnerId")]
    OwnerId,
    /// `IsDeleted`.
    #[serde(rename = "IsDeleted")]
    IsDeleted,
    /// `Name`.
    #[serde(rename = "Name")]
    Name,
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
    /// `LastViewedDate`.
    #[serde(rename = "LastViewedDate")]
    LastViewedDate,
    /// `LastReferencedDate`.
    #[serde(rename = "LastReferencedDate")]
    LastReferencedDate,
    /// `ScratchOrg`.
    #[serde(rename = "ScratchOrg")]
    ScratchOrg,
    /// `ScratchOrgInfoId`.
    #[serde(rename = "ScratchOrgInfoId")]
    ScratchOrgInfoId,
    /// `Description`.
    #[serde(rename = "Description")]
    Description,
    /// `Features`.
    #[serde(rename = "Features")]
    Features,
    /// `Edition`.
    #[serde(rename = "Edition")]
    Edition,
    /// `SignupTrialDays`.
    #[serde(rename = "SignupTrialDays")]
    SignupTrialDays,
    /// `ExpirationDate`.
    #[serde(rename = "ExpirationDate")]
    ExpirationDate,
    /// `SignupInstance`.
    #[serde(rename = "SignupInstance")]
    SignupInstance,
    /// `Namespace`.
    #[serde(rename = "Namespace")]
    Namespace,
    /// `SignupUsername`.
    #[serde(rename = "SignupUsername")]
    SignupUsername,
    /// `SignupEmail`.
    #[serde(rename = "SignupEmail")]
    SignupEmail,
    /// `OrgName`.
    #[serde(rename = "OrgName")]
    OrgName,
    /// `LastLoginDate`.
    #[serde(rename = "LastLoginDate")]
    LastLoginDate,
    /// `HasSampleData`.
    #[serde(rename = "HasSampleData")]
    HasSampleData,
    /// `Snapshot`.
    #[serde(rename = "Snapshot")]
    Snapshot,
}

impl RecordField for ActiveScratchOrgField {
    type Record = ActiveScratchOrg;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::OwnerId,
        Self::IsDeleted,
        Self::Name,
        Self::CreatedDate,
        Self::CreatedById,
        Self::LastModifiedDate,
        Self::LastModifiedById,
        Self::SystemModstamp,
        Self::LastViewedDate,
        Self::LastReferencedDate,
        Self::ScratchOrg,
        Self::ScratchOrgInfoId,
        Self::Description,
        Self::Features,
        Self::Edition,
        Self::SignupTrialDays,
        Self::ExpirationDate,
        Self::SignupInstance,
        Self::Namespace,
        Self::SignupUsername,
        Self::SignupEmail,
        Self::OrgName,
        Self::LastLoginDate,
        Self::HasSampleData,
        Self::Snapshot,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::OwnerId => &FIELDS[1],
            Self::IsDeleted => &FIELDS[2],
            Self::Name => &FIELDS[3],
            Self::CreatedDate => &FIELDS[4],
            Self::CreatedById => &FIELDS[5],
            Self::LastModifiedDate => &FIELDS[6],
            Self::LastModifiedById => &FIELDS[7],
            Self::SystemModstamp => &FIELDS[8],
            Self::LastViewedDate => &FIELDS[9],
            Self::LastReferencedDate => &FIELDS[10],
            Self::ScratchOrg => &FIELDS[11],
            Self::ScratchOrgInfoId => &FIELDS[12],
            Self::Description => &FIELDS[13],
            Self::Features => &FIELDS[14],
            Self::Edition => &FIELDS[15],
            Self::SignupTrialDays => &FIELDS[16],
            Self::ExpirationDate => &FIELDS[17],
            Self::SignupInstance => &FIELDS[18],
            Self::Namespace => &FIELDS[19],
            Self::SignupUsername => &FIELDS[20],
            Self::SignupEmail => &FIELDS[21],
            Self::OrgName => &FIELDS[22],
            Self::LastLoginDate => &FIELDS[23],
            Self::HasSampleData => &FIELDS[24],
            Self::Snapshot => &FIELDS[25],
        }
    }
}

/// A value of `ActiveScratchOrg.Edition`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ActiveScratchOrgEditionValue {
    /// `Partner Professional`.
    #[serde(rename = "Partner Professional")]
    PartnerProfessional,
    /// `Partner Developer`.
    #[serde(rename = "Partner Developer")]
    PartnerDeveloper,
    /// `Partner Enterprise`.
    #[serde(rename = "Partner Enterprise")]
    PartnerEnterprise,
    /// `Partner Group`.
    #[serde(rename = "Partner Group")]
    PartnerGroup,
    /// `Consulting`.
    #[serde(rename = "Consulting")]
    Consulting,
    /// `Developer`.
    #[serde(rename = "Developer")]
    Developer,
    /// `Group`.
    #[serde(rename = "Group")]
    Group,
    /// `Professional`.
    #[serde(rename = "Professional")]
    Professional,
    /// `Enterprise`.
    #[serde(rename = "Enterprise")]
    Enterprise,
    /// `Professional TSO`.
    #[serde(rename = "Professional TSO")]
    ProfessionalTSO,
    /// `Enterprise TSO`.
    #[serde(rename = "Enterprise TSO")]
    EnterpriseTSO,
    /// `Service Professional`.
    #[serde(rename = "Service Professional")]
    ServiceProfessional,
    /// `Sales Enterprise`.
    #[serde(rename = "Sales Enterprise")]
    SalesEnterprise,
}

impl ListedValue for ActiveScratchOrgEditionValue {
    const LISTED: &'static [Self] = &[
        Self::PartnerProfessional,
        Self::PartnerDeveloper,
        Self::PartnerEnterprise,
        Self::PartnerGroup,
        Self::Consulting,
        Self::Developer,
        Self::Group,
        Self::Professional,
        Self::Enterprise,
        Self::ProfessionalTSO,
        Self::EnterpriseTSO,
        Self::ServiceProfessional,
        Self::SalesEnterprise,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::PartnerProfessional => "Partner Professional",
            Self::PartnerDeveloper => "Partner Developer",
            Self::PartnerEnterprise => "Partner Enterprise",
            Self::PartnerGroup => "Partner Group",
            Self::Consulting => "Consulting",
            Self::Developer => "Developer",
            Self::Group => "Group",
            Self::Professional => "Professional",
            Self::Enterprise => "Enterprise",
            Self::ProfessionalTSO => "Professional TSO",
            Self::EnterpriseTSO => "Enterprise TSO",
            Self::ServiceProfessional => "Service Professional",
            Self::SalesEnterprise => "Sales Enterprise",
        }
    }
}

/// The facts of `ActiveScratchOrg`.
pub static ACTIVE_SCRATCH_ORG_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "ActiveScratchOrg",
    "ActiveScratchOrg",
    "sobjects::active_scratch_org",
    "sobject-active-scratch-org",
    SObjectApi::Rest,
)
.with_key_prefix(KeyPrefix::from_static("2AS"))
.with_createable(true)
.with_updateable(true)
.with_deletable(true)
.with_queryable(true)
.with_retrieveable(true)
.with_triggerable(true)
.with_replicateable(true)
.with_fields(&FIELDS)
.with_child_relationships(&CHILD_RELATIONSHIPS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 26] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new("OwnerId", "owner_id", FieldType::Reference, "tns:ID")
        .with_createable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["Group", "User"])
        .with_relationship_name("Owner")
        .with_polymorphic_foreign_key(true),
    SObjectFieldDescriptor::new("IsDeleted", "is_deleted", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_id_lookup(true)
        .with_length(255)
        .with_byte_length(765),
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
        "LastViewedDate",
        "last_viewed_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "LastReferencedDate",
        "last_referenced_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new("ScratchOrg", "scratch_org", FieldType::String, "xsd:string")
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(15)
        .with_byte_length(45),
    SObjectFieldDescriptor::new(
        "ScratchOrgInfoId",
        "scratch_org_info_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["ScratchOrgInfo"])
    .with_relationship_name("ScratchOrgInfo"),
    SObjectFieldDescriptor::new(
        "Description",
        "description",
        FieldType::TextArea,
        "xsd:string",
    )
    .with_extra_type_info("plaintextarea")
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_length(2000)
    .with_byte_length(6000),
    SObjectFieldDescriptor::new("Features", "features", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_length(10000)
        .with_byte_length(30000),
    SObjectFieldDescriptor::new("Edition", "edition", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_restricted_picklist(true)
        .with_picklist_values(&[
            "Partner Professional",
            "Partner Developer",
            "Partner Enterprise",
            "Partner Group",
            "Consulting",
            "Developer",
            "Group",
            "Professional",
            "Enterprise",
            "Professional TSO",
            "Enterprise TSO",
            "Service Professional",
            "Sales Enterprise",
        ]),
    SObjectFieldDescriptor::new(
        "SignupTrialDays",
        "signup_trial_days",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "ExpirationDate",
        "expiration_date",
        FieldType::Date,
        "xsd:date",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "SignupInstance",
        "signup_instance",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(8)
    .with_byte_length(24),
    SObjectFieldDescriptor::new("Namespace", "namespace", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(9)
        .with_byte_length(27),
    SObjectFieldDescriptor::new(
        "SignupUsername",
        "signup_username",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new(
        "SignupEmail",
        "signup_email",
        FieldType::Email,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new("OrgName", "org_name", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new(
        "LastLoginDate",
        "last_login_date",
        FieldType::Date,
        "xsd:date",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "HasSampleData",
        "has_sample_data",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new("Snapshot", "snapshot", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
];

/// The named child relationships, ordered by relationship name.
static CHILD_RELATIONSHIPS: [ChildRelationship; 10] = [
    ChildRelationship::new(
        "AttachedContentDocuments",
        "AttachedContentDocument",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("CombinedAttachments", "CombinedAttachment", "ParentId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "ContentDocumentLinks",
        "ContentDocumentLink",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "FeedSubscriptionsForEntity",
        "EntitySubscription",
        "ParentId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("Feeds", "ActiveScratchOrgFeed", "ParentId").with_cascade_delete(true),
    ChildRelationship::new("Histories", "ActiveScratchOrgHistory", "ActiveScratchOrgId")
        .with_cascade_delete(true),
    ChildRelationship::new("ParentEntities", "NetworkActivityAudit", "ParentEntityId"),
    ChildRelationship::new("ProcessInstances", "ProcessInstance", "TargetObjectId")
        .with_cascade_delete(true),
    ChildRelationship::new("ProcessSteps", "ProcessInstanceHistory", "TargetObjectId"),
    ChildRelationship::new("Shares", "ActiveScratchOrgShare", "ParentId").with_cascade_delete(true),
];

/// The typed references of [`ActiveScratchOrg`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(all(feature = "sobject-active-scratch-org", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(all(feature = "sobject-active-scratch-org", feature = "sobject-user"))]
    impl super::super::Reference for CreatedBy {
        type From = super::ActiveScratchOrg;
        type To = super::super::user::User;
        const FIELD: super::ActiveScratchOrgField = super::ActiveScratchOrgField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(all(feature = "sobject-active-scratch-org", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(all(feature = "sobject-active-scratch-org", feature = "sobject-user"))]
    impl super::super::Reference for LastModifiedBy {
        type From = super::ActiveScratchOrg;
        type To = super::super::user::User;
        const FIELD: super::ActiveScratchOrgField = super::ActiveScratchOrgField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }

    /// `ScratchOrgInfoId` to `ScratchOrgInfo`, followed in SOQL as `ScratchOrgInfo`.
    #[cfg(all(
        feature = "sobject-active-scratch-org",
        feature = "sobject-scratch-org-info"
    ))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ScratchOrgInfo;

    #[cfg(all(
        feature = "sobject-active-scratch-org",
        feature = "sobject-scratch-org-info"
    ))]
    impl super::super::Reference for ScratchOrgInfo {
        type From = super::ActiveScratchOrg;
        type To = super::super::scratch_org_info::ScratchOrgInfo;
        const FIELD: super::ActiveScratchOrgField = super::ActiveScratchOrgField::ScratchOrgInfoId;
        const RELATIONSHIP_NAME: &'static str = "ScratchOrgInfo";
    }
}
