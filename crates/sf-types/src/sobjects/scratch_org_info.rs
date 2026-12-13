//! The `ScratchOrgInfo` object, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`ScratchOrgInfo`] | the record, read from the server |
//! | [`ScratchOrgInfoWithoutSecrets`] | the record without its secret fields |
//! | [`NewScratchOrgInfo`] | the fields a create sends |
//! | [`ScratchOrgInfoField`] | one variant per field, with its facts |
//! | [`ScratchOrgInfoEditionValue`] | the values of `Edition` |
//! | [`ScratchOrgInfoLanguageValue`] | the values of `Language` |
//! | [`ScratchOrgInfoReleaseValue`] | the values of `Release` |
//! | [`ScratchOrgInfoStatusValue`] | the values of `Status` |
//! | [`ScratchOrgInfoSignupLanguageValue`] | the values of `SignupLanguage` |
//! | [`SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`], which a create sends;
//! the record holds a [`Picklist`] of it, which keeps any text read. A secret field is a
//! `secrecy::SecretString`, so [`ScratchOrgInfo`] is `Deserialize` only, with a redacted `Debug`;
//! [`ScratchOrgInfoWithoutSecrets`] is the full serde value (see [the secret
//! rule](super#a-field-that-holds-a-secret)). For an object with a createable secret field, such as
//! `PackageInstallRequest`, the `New<Object>` type leaves that field out and lists it in
//! [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type but the field enum is a
//! full serde value.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    ChildRelationship, DateTime, FieldType, ListedValue, NewRecord, Picklist, Record, RecordField,
    SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `ScratchOrgInfo` record (key prefix `2SR`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// It holds the secret `AuthCode` and so is `Deserialize` only, with a redacted `Debug`;
/// [`ScratchOrgInfoWithoutSecrets`] is the full serde value.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::scratch_org_info::ScratchOrgInfo;
///
/// let record: ScratchOrgInfo =
///     serde_json::from_str(r#"{"attributes": {"type": "ScratchOrgInfo"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Default, Deserialize)]
#[non_exhaustive]
pub struct ScratchOrgInfo {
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
    /// `Edition`: one of [`ScratchOrgInfoEditionValue`]. Set on create; not updateable.
    #[serde(rename = "Edition", default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<Picklist<ScratchOrgInfoEditionValue>>,
    /// `Username`: text of at most 80 characters. Set on create; not updateable.
    #[serde(rename = "Username", default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// `AdminEmail`: an email address. Set on create; not updateable.
    #[serde(
        rename = "AdminEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub admin_email: Option<String>,
    /// `OrgName`: text of at most 80 characters. Required on create; not updateable.
    #[serde(rename = "OrgName", default, skip_serializing_if = "Option::is_none")]
    pub org_name: Option<String>,
    /// `DurationDays`: a whole number. Set on create; not updateable.
    #[serde(
        rename = "DurationDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_days: Option<crate::values::DurationDays>,
    /// `ConnectedAppConsumerKey`: text of at most 120 characters. Required on create; not
    /// updateable.
    #[serde(
        rename = "ConnectedAppConsumerKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub connected_app_consumer_key: Option<String>,
    /// `ConnectedAppCallbackUrl`: long text of at most 2000 characters. Required on create; not
    /// updateable.
    #[serde(
        rename = "ConnectedAppCallbackUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub connected_app_callback_url: Option<String>,
    /// `Namespace`: text of at most 15 characters. Set on create; not updateable.
    #[serde(rename = "Namespace", default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `Features`: long text of at most 10000 characters. Set on create; not updateable.
    #[serde(rename = "Features", default, skip_serializing_if = "Option::is_none")]
    pub features: Option<crate::values::Features>,
    /// `Snapshot`: text of at most 15 characters. Set on create; not updateable.
    #[serde(rename = "Snapshot", default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    /// `Country`: text of at most 3 characters. Set on create; not updateable.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Language`: one of [`ScratchOrgInfoLanguageValue`]. Set on create; not updateable.
    #[serde(rename = "Language", default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Picklist<ScratchOrgInfoLanguageValue>>,
    /// `Package2AncestorIds`: long text of at most 2000 characters. Set on create; not updateable.
    #[serde(
        rename = "Package2AncestorIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub package_2_ancestor_ids: Option<String>,
    /// `SourceOrg`: text of at most 18 characters. Set on create; not updateable.
    #[serde(rename = "SourceOrg", default, skip_serializing_if = "Option::is_none")]
    pub source_org: Option<String>,
    /// `HasSampleData`: `true` or `false`. Set on create; not updateable.
    #[serde(
        rename = "HasSampleData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_sample_data: Option<bool>,
    /// `Release`: one of [`ScratchOrgInfoReleaseValue`]. Set on create; not updateable.
    #[serde(rename = "Release", default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Picklist<ScratchOrgInfoReleaseValue>>,
    /// `SignupUsername`: text of at most 80 characters. Set by Salesforce.
    #[serde(
        rename = "SignupUsername",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_username: Option<String>,
    /// `Status`: one of [`ScratchOrgInfoStatusValue`]. Set by Salesforce.
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Picklist<ScratchOrgInfoStatusValue>>,
    /// `ErrorCode`: text of at most 8 characters. Set by Salesforce.
    #[serde(rename = "ErrorCode", default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// `ScratchOrg`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "ScratchOrg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scratch_org: Option<String>,
    /// `SignupInstance`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "SignupInstance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_instance: Option<String>,
    /// `AuthCode`: a secret, which `Debug` never writes. Set by Salesforce.
    #[serde(rename = "AuthCode", default, skip_serializing_if = "Option::is_none")]
    pub auth_code: Option<secrecy::SecretString>,
    /// `SignupCountry`: text of at most 3 characters. Set by Salesforce.
    #[serde(
        rename = "SignupCountry",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_country: Option<String>,
    /// `SignupLanguage`: one of [`ScratchOrgInfoSignupLanguageValue`]. Set by Salesforce.
    #[serde(
        rename = "SignupLanguage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_language: Option<Picklist<ScratchOrgInfoSignupLanguageValue>>,
    /// `SignupEmail`: an email address. Set by Salesforce.
    #[serde(
        rename = "SignupEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_email: Option<String>,
    /// `SignupTrialDays`: a whole number. Set by Salesforce.
    #[serde(
        rename = "SignupTrialDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_trial_days: Option<i32>,
    /// `LoginUrl`: long text of at most 2000 characters. Set by Salesforce.
    #[serde(rename = "LoginUrl", default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<crate::values::Origin>,
    /// `Description`: long text of at most 2000 characters. Set on create; updateable.
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// `ExpirationDate`: a date. Set by Salesforce.
    #[serde(
        rename = "ExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration_date: Option<jiff::civil::Date>,
    /// `LastLoginDate`: a date. Set by Salesforce.
    #[serde(
        rename = "LastLoginDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_login_date: Option<jiff::civil::Date>,
    /// `DeletedBy`: text of at most 15 characters. Set by Salesforce.
    #[serde(rename = "DeletedBy", default, skip_serializing_if = "Option::is_none")]
    pub deleted_by: Option<String>,
    /// `DeletedDate`: a date. Set by Salesforce.
    #[serde(
        rename = "DeletedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub deleted_date: Option<jiff::civil::Date>,
}

impl Record for ScratchOrgInfo {
    const DESCRIPTOR: &'static SObjectDescriptor = &SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR;
    type Field = ScratchOrgInfoField;
    const FIELDS: &'static [ScratchOrgInfoField] = ScratchOrgInfoField::ALL;
}

/// A `ScratchOrgInfo` record without its secret `AuthCode`: a full serde value, which can be
/// written to a log or a response.
///
/// It reads the same reply as [`ScratchOrgInfo`] and skips the secret, so the secret never reaches
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct ScratchOrgInfoWithoutSecrets {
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
    /// `Edition`: one of [`ScratchOrgInfoEditionValue`]. Set on create; not updateable.
    #[serde(rename = "Edition", default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<Picklist<ScratchOrgInfoEditionValue>>,
    /// `Username`: text of at most 80 characters. Set on create; not updateable.
    #[serde(rename = "Username", default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// `AdminEmail`: an email address. Set on create; not updateable.
    #[serde(
        rename = "AdminEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub admin_email: Option<String>,
    /// `OrgName`: text of at most 80 characters. Required on create; not updateable.
    #[serde(rename = "OrgName", default, skip_serializing_if = "Option::is_none")]
    pub org_name: Option<String>,
    /// `DurationDays`: a whole number. Set on create; not updateable.
    #[serde(
        rename = "DurationDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_days: Option<crate::values::DurationDays>,
    /// `ConnectedAppConsumerKey`: text of at most 120 characters. Required on create; not
    /// updateable.
    #[serde(
        rename = "ConnectedAppConsumerKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub connected_app_consumer_key: Option<String>,
    /// `ConnectedAppCallbackUrl`: long text of at most 2000 characters. Required on create; not
    /// updateable.
    #[serde(
        rename = "ConnectedAppCallbackUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub connected_app_callback_url: Option<String>,
    /// `Namespace`: text of at most 15 characters. Set on create; not updateable.
    #[serde(rename = "Namespace", default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `Features`: long text of at most 10000 characters. Set on create; not updateable.
    #[serde(rename = "Features", default, skip_serializing_if = "Option::is_none")]
    pub features: Option<crate::values::Features>,
    /// `Snapshot`: text of at most 15 characters. Set on create; not updateable.
    #[serde(rename = "Snapshot", default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    /// `Country`: text of at most 3 characters. Set on create; not updateable.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Language`: one of [`ScratchOrgInfoLanguageValue`]. Set on create; not updateable.
    #[serde(rename = "Language", default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Picklist<ScratchOrgInfoLanguageValue>>,
    /// `Package2AncestorIds`: long text of at most 2000 characters. Set on create; not updateable.
    #[serde(
        rename = "Package2AncestorIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub package_2_ancestor_ids: Option<String>,
    /// `SourceOrg`: text of at most 18 characters. Set on create; not updateable.
    #[serde(rename = "SourceOrg", default, skip_serializing_if = "Option::is_none")]
    pub source_org: Option<String>,
    /// `HasSampleData`: `true` or `false`. Set on create; not updateable.
    #[serde(
        rename = "HasSampleData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_sample_data: Option<bool>,
    /// `Release`: one of [`ScratchOrgInfoReleaseValue`]. Set on create; not updateable.
    #[serde(rename = "Release", default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Picklist<ScratchOrgInfoReleaseValue>>,
    /// `SignupUsername`: text of at most 80 characters. Set by Salesforce.
    #[serde(
        rename = "SignupUsername",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_username: Option<String>,
    /// `Status`: one of [`ScratchOrgInfoStatusValue`]. Set by Salesforce.
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Picklist<ScratchOrgInfoStatusValue>>,
    /// `ErrorCode`: text of at most 8 characters. Set by Salesforce.
    #[serde(rename = "ErrorCode", default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// `ScratchOrg`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "ScratchOrg",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub scratch_org: Option<String>,
    /// `SignupInstance`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "SignupInstance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_instance: Option<String>,
    /// `SignupCountry`: text of at most 3 characters. Set by Salesforce.
    #[serde(
        rename = "SignupCountry",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_country: Option<String>,
    /// `SignupLanguage`: one of [`ScratchOrgInfoSignupLanguageValue`]. Set by Salesforce.
    #[serde(
        rename = "SignupLanguage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_language: Option<Picklist<ScratchOrgInfoSignupLanguageValue>>,
    /// `SignupEmail`: an email address. Set by Salesforce.
    #[serde(
        rename = "SignupEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_email: Option<String>,
    /// `SignupTrialDays`: a whole number. Set by Salesforce.
    #[serde(
        rename = "SignupTrialDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_trial_days: Option<i32>,
    /// `LoginUrl`: long text of at most 2000 characters. Set by Salesforce.
    #[serde(rename = "LoginUrl", default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<crate::values::Origin>,
    /// `Description`: long text of at most 2000 characters. Set on create; updateable.
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    /// `ExpirationDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "ExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration_date: Option<jiff::civil::Date>,
    /// `LastLoginDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "LastLoginDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_login_date: Option<jiff::civil::Date>,
    /// `DeletedBy`: text of at most 15 characters. Set by Salesforce.
    #[serde(rename = "DeletedBy", default, skip_serializing_if = "Option::is_none")]
    pub deleted_by: Option<String>,
    /// `DeletedDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "DeletedDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub deleted_date: Option<jiff::civil::Date>,
}

impl Record for ScratchOrgInfoWithoutSecrets {
    const DESCRIPTOR: &'static SObjectDescriptor = &SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR;
    type Field = ScratchOrgInfoField;
    const FIELDS: &'static [ScratchOrgInfoField] = &[
        ScratchOrgInfoField::Id,
        ScratchOrgInfoField::OwnerId,
        ScratchOrgInfoField::IsDeleted,
        ScratchOrgInfoField::Name,
        ScratchOrgInfoField::CreatedDate,
        ScratchOrgInfoField::CreatedById,
        ScratchOrgInfoField::LastModifiedDate,
        ScratchOrgInfoField::LastModifiedById,
        ScratchOrgInfoField::SystemModstamp,
        ScratchOrgInfoField::LastViewedDate,
        ScratchOrgInfoField::LastReferencedDate,
        ScratchOrgInfoField::Edition,
        ScratchOrgInfoField::Username,
        ScratchOrgInfoField::AdminEmail,
        ScratchOrgInfoField::OrgName,
        ScratchOrgInfoField::DurationDays,
        ScratchOrgInfoField::ConnectedAppConsumerKey,
        ScratchOrgInfoField::ConnectedAppCallbackUrl,
        ScratchOrgInfoField::Namespace,
        ScratchOrgInfoField::Features,
        ScratchOrgInfoField::Snapshot,
        ScratchOrgInfoField::Country,
        ScratchOrgInfoField::Language,
        ScratchOrgInfoField::Package2AncestorIds,
        ScratchOrgInfoField::SourceOrg,
        ScratchOrgInfoField::HasSampleData,
        ScratchOrgInfoField::Release,
        ScratchOrgInfoField::SignupUsername,
        ScratchOrgInfoField::Status,
        ScratchOrgInfoField::ErrorCode,
        ScratchOrgInfoField::ScratchOrg,
        ScratchOrgInfoField::SignupInstance,
        ScratchOrgInfoField::SignupCountry,
        ScratchOrgInfoField::SignupLanguage,
        ScratchOrgInfoField::SignupEmail,
        ScratchOrgInfoField::SignupTrialDays,
        ScratchOrgInfoField::LoginUrl,
        ScratchOrgInfoField::Description,
        ScratchOrgInfoField::ExpirationDate,
        ScratchOrgInfoField::LastLoginDate,
        ScratchOrgInfoField::DeletedBy,
        ScratchOrgInfoField::DeletedDate,
    ];
}

/// The fields a create of a `ScratchOrgInfo` sends.
///
/// `OrgName`, `ConnectedAppConsumerKey` and `ConnectedAppCallbackUrl` must be given.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewScratchOrgInfo {
    /// `OwnerId`: a reference to `Group` or `User`.
    #[serde(rename = "OwnerId", default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<RecordId>,
    /// `Edition`: one of [`ScratchOrgInfoEditionValue`].
    #[serde(rename = "Edition", default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<ScratchOrgInfoEditionValue>,
    /// `Username`: text of at most 80 characters.
    #[serde(rename = "Username", default, skip_serializing_if = "Option::is_none")]
    pub username: Option<crate::values::Username>,
    /// `AdminEmail`: an email address.
    #[serde(
        rename = "AdminEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub admin_email: Option<String>,
    /// `OrgName`: text of at most 80 characters. Required.
    #[serde(rename = "OrgName")]
    pub org_name: crate::values::OrgName,
    /// `DurationDays`: a whole number.
    #[serde(
        rename = "DurationDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_days: Option<crate::values::DurationDays>,
    /// `ConnectedAppConsumerKey`: text of at most 120 characters. Required.
    #[serde(rename = "ConnectedAppConsumerKey")]
    pub connected_app_consumer_key: String,
    /// `ConnectedAppCallbackUrl`: long text of at most 2000 characters. Required.
    #[serde(rename = "ConnectedAppCallbackUrl")]
    pub connected_app_callback_url: String,
    /// `Namespace`: text of at most 15 characters.
    #[serde(rename = "Namespace", default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// `Features`: long text of at most 10000 characters.
    #[serde(rename = "Features", default, skip_serializing_if = "Option::is_none")]
    pub features: Option<crate::values::Features>,
    /// `Snapshot`: text of at most 15 characters.
    #[serde(rename = "Snapshot", default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    /// `Country`: text of at most 3 characters.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Language`: one of [`ScratchOrgInfoLanguageValue`].
    #[serde(rename = "Language", default, skip_serializing_if = "Option::is_none")]
    pub language: Option<ScratchOrgInfoLanguageValue>,
    /// `Package2AncestorIds`: long text of at most 2000 characters.
    #[serde(
        rename = "Package2AncestorIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub package_2_ancestor_ids: Option<String>,
    /// `SourceOrg`: text of at most 18 characters.
    #[serde(rename = "SourceOrg", default, skip_serializing_if = "Option::is_none")]
    pub source_org: Option<String>,
    /// `HasSampleData`: `true` or `false`.
    #[serde(
        rename = "HasSampleData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_sample_data: Option<bool>,
    /// `Release`: one of [`ScratchOrgInfoReleaseValue`].
    #[serde(rename = "Release", default, skip_serializing_if = "Option::is_none")]
    pub release: Option<ScratchOrgInfoReleaseValue>,
    /// `Description`: long text of at most 2000 characters.
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
}

impl NewScratchOrgInfo {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    pub fn new(
        org_name: crate::values::OrgName,
        connected_app_consumer_key: String,
        connected_app_callback_url: String,
    ) -> Self {
        Self {
            owner_id: None,
            edition: None,
            username: None,
            admin_email: None,
            org_name,
            duration_days: None,
            connected_app_consumer_key,
            connected_app_callback_url,
            namespace: None,
            features: None,
            snapshot: None,
            country: None,
            language: None,
            package_2_ancestor_ids: None,
            source_org: None,
            has_sample_data: None,
            release: None,
            description: None,
        }
    }
}

impl NewRecord for NewScratchOrgInfo {
    type Record = ScratchOrgInfo;
    const SUPPLIED_AT_SEND: &'static [ScratchOrgInfoField] = &[];
}

/// A field of `ScratchOrgInfo`, serialized as its API name.
///
/// Variant `n` is field `n` of [`SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoField {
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
    /// `Edition`.
    #[serde(rename = "Edition")]
    Edition,
    /// `Username`.
    #[serde(rename = "Username")]
    Username,
    /// `AdminEmail`.
    #[serde(rename = "AdminEmail")]
    AdminEmail,
    /// `OrgName`.
    #[serde(rename = "OrgName")]
    OrgName,
    /// `DurationDays`.
    #[serde(rename = "DurationDays")]
    DurationDays,
    /// `ConnectedAppConsumerKey`.
    #[serde(rename = "ConnectedAppConsumerKey")]
    ConnectedAppConsumerKey,
    /// `ConnectedAppCallbackUrl`.
    #[serde(rename = "ConnectedAppCallbackUrl")]
    ConnectedAppCallbackUrl,
    /// `Namespace`.
    #[serde(rename = "Namespace")]
    Namespace,
    /// `Features`.
    #[serde(rename = "Features")]
    Features,
    /// `Snapshot`.
    #[serde(rename = "Snapshot")]
    Snapshot,
    /// `Country`.
    #[serde(rename = "Country")]
    Country,
    /// `Language`.
    #[serde(rename = "Language")]
    Language,
    /// `Package2AncestorIds`.
    #[serde(rename = "Package2AncestorIds")]
    Package2AncestorIds,
    /// `SourceOrg`.
    #[serde(rename = "SourceOrg")]
    SourceOrg,
    /// `HasSampleData`.
    #[serde(rename = "HasSampleData")]
    HasSampleData,
    /// `Release`.
    #[serde(rename = "Release")]
    Release,
    /// `SignupUsername`.
    #[serde(rename = "SignupUsername")]
    SignupUsername,
    /// `Status`.
    #[serde(rename = "Status")]
    Status,
    /// `ErrorCode`.
    #[serde(rename = "ErrorCode")]
    ErrorCode,
    /// `ScratchOrg`.
    #[serde(rename = "ScratchOrg")]
    ScratchOrg,
    /// `SignupInstance`.
    #[serde(rename = "SignupInstance")]
    SignupInstance,
    /// `AuthCode`.
    #[serde(rename = "AuthCode")]
    AuthCode,
    /// `SignupCountry`.
    #[serde(rename = "SignupCountry")]
    SignupCountry,
    /// `SignupLanguage`.
    #[serde(rename = "SignupLanguage")]
    SignupLanguage,
    /// `SignupEmail`.
    #[serde(rename = "SignupEmail")]
    SignupEmail,
    /// `SignupTrialDays`.
    #[serde(rename = "SignupTrialDays")]
    SignupTrialDays,
    /// `LoginUrl`.
    #[serde(rename = "LoginUrl")]
    LoginUrl,
    /// `Description`.
    #[serde(rename = "Description")]
    Description,
    /// `ExpirationDate`.
    #[serde(rename = "ExpirationDate")]
    ExpirationDate,
    /// `LastLoginDate`.
    #[serde(rename = "LastLoginDate")]
    LastLoginDate,
    /// `DeletedBy`.
    #[serde(rename = "DeletedBy")]
    DeletedBy,
    /// `DeletedDate`.
    #[serde(rename = "DeletedDate")]
    DeletedDate,
}

impl RecordField for ScratchOrgInfoField {
    type Record = ScratchOrgInfo;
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
        Self::Edition,
        Self::Username,
        Self::AdminEmail,
        Self::OrgName,
        Self::DurationDays,
        Self::ConnectedAppConsumerKey,
        Self::ConnectedAppCallbackUrl,
        Self::Namespace,
        Self::Features,
        Self::Snapshot,
        Self::Country,
        Self::Language,
        Self::Package2AncestorIds,
        Self::SourceOrg,
        Self::HasSampleData,
        Self::Release,
        Self::SignupUsername,
        Self::Status,
        Self::ErrorCode,
        Self::ScratchOrg,
        Self::SignupInstance,
        Self::AuthCode,
        Self::SignupCountry,
        Self::SignupLanguage,
        Self::SignupEmail,
        Self::SignupTrialDays,
        Self::LoginUrl,
        Self::Description,
        Self::ExpirationDate,
        Self::LastLoginDate,
        Self::DeletedBy,
        Self::DeletedDate,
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
            Self::Edition => &FIELDS[11],
            Self::Username => &FIELDS[12],
            Self::AdminEmail => &FIELDS[13],
            Self::OrgName => &FIELDS[14],
            Self::DurationDays => &FIELDS[15],
            Self::ConnectedAppConsumerKey => &FIELDS[16],
            Self::ConnectedAppCallbackUrl => &FIELDS[17],
            Self::Namespace => &FIELDS[18],
            Self::Features => &FIELDS[19],
            Self::Snapshot => &FIELDS[20],
            Self::Country => &FIELDS[21],
            Self::Language => &FIELDS[22],
            Self::Package2AncestorIds => &FIELDS[23],
            Self::SourceOrg => &FIELDS[24],
            Self::HasSampleData => &FIELDS[25],
            Self::Release => &FIELDS[26],
            Self::SignupUsername => &FIELDS[27],
            Self::Status => &FIELDS[28],
            Self::ErrorCode => &FIELDS[29],
            Self::ScratchOrg => &FIELDS[30],
            Self::SignupInstance => &FIELDS[31],
            Self::AuthCode => &FIELDS[32],
            Self::SignupCountry => &FIELDS[33],
            Self::SignupLanguage => &FIELDS[34],
            Self::SignupEmail => &FIELDS[35],
            Self::SignupTrialDays => &FIELDS[36],
            Self::LoginUrl => &FIELDS[37],
            Self::Description => &FIELDS[38],
            Self::ExpirationDate => &FIELDS[39],
            Self::LastLoginDate => &FIELDS[40],
            Self::DeletedBy => &FIELDS[41],
            Self::DeletedDate => &FIELDS[42],
        }
    }
}

/// A value of `ScratchOrgInfo.Edition`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoEditionValue {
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

impl ListedValue for ScratchOrgInfoEditionValue {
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

/// A value of `ScratchOrgInfo.Language`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoLanguageValue {
    /// `en_US`.
    #[serde(rename = "en_US")]
    EnUS,
    /// `de`.
    #[serde(rename = "de")]
    De,
    /// `es`.
    #[serde(rename = "es")]
    Es,
    /// `fr`.
    #[serde(rename = "fr")]
    Fr,
    /// `it`.
    #[serde(rename = "it")]
    It,
    /// `ja`.
    #[serde(rename = "ja")]
    Ja,
    /// `sv`.
    #[serde(rename = "sv")]
    Sv,
    /// `ko`.
    #[serde(rename = "ko")]
    Ko,
    /// `zh_TW`.
    #[serde(rename = "zh_TW")]
    ZhTW,
    /// `zh_CN`.
    #[serde(rename = "zh_CN")]
    ZhCN,
    /// `pt_BR`.
    #[serde(rename = "pt_BR")]
    PtBR,
    /// `nl_NL`.
    #[serde(rename = "nl_NL")]
    NlNL,
    /// `da`.
    #[serde(rename = "da")]
    Da,
    /// `th`.
    #[serde(rename = "th")]
    Th,
    /// `fi`.
    #[serde(rename = "fi")]
    Fi,
    /// `ru`.
    #[serde(rename = "ru")]
    Ru,
    /// `es_MX`.
    #[serde(rename = "es_MX")]
    EsMX,
    /// `no`.
    #[serde(rename = "no")]
    No,
}

impl ListedValue for ScratchOrgInfoLanguageValue {
    const LISTED: &'static [Self] = &[
        Self::EnUS,
        Self::De,
        Self::Es,
        Self::Fr,
        Self::It,
        Self::Ja,
        Self::Sv,
        Self::Ko,
        Self::ZhTW,
        Self::ZhCN,
        Self::PtBR,
        Self::NlNL,
        Self::Da,
        Self::Th,
        Self::Fi,
        Self::Ru,
        Self::EsMX,
        Self::No,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::EnUS => "en_US",
            Self::De => "de",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::It => "it",
            Self::Ja => "ja",
            Self::Sv => "sv",
            Self::Ko => "ko",
            Self::ZhTW => "zh_TW",
            Self::ZhCN => "zh_CN",
            Self::PtBR => "pt_BR",
            Self::NlNL => "nl_NL",
            Self::Da => "da",
            Self::Th => "th",
            Self::Fi => "fi",
            Self::Ru => "ru",
            Self::EsMX => "es_MX",
            Self::No => "no",
        }
    }
}

/// A value of `ScratchOrgInfo.Release`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoReleaseValue {
    /// `Current`.
    #[serde(rename = "Current")]
    Current,
    /// `Preview`.
    #[serde(rename = "Preview")]
    Preview,
    /// `Previous`.
    #[serde(rename = "Previous")]
    Previous,
}

impl ListedValue for ScratchOrgInfoReleaseValue {
    const LISTED: &'static [Self] = &[Self::Current, Self::Preview, Self::Previous];

    fn as_str(self) -> &'static str {
        match self {
            Self::Current => "Current",
            Self::Preview => "Preview",
            Self::Previous => "Previous",
        }
    }
}

/// A value of `ScratchOrgInfo.Status`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoStatusValue {
    /// `New`.
    #[serde(rename = "New")]
    New,
    /// `Creating`.
    #[serde(rename = "Creating")]
    Creating,
    /// `Error`.
    #[serde(rename = "Error")]
    Error,
    /// `Active`.
    #[serde(rename = "Active")]
    Active,
    /// `Deleted`.
    #[serde(rename = "Deleted")]
    Deleted,
}

impl ListedValue for ScratchOrgInfoStatusValue {
    const LISTED: &'static [Self] = &[
        Self::New,
        Self::Creating,
        Self::Error,
        Self::Active,
        Self::Deleted,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Creating => "Creating",
            Self::Error => "Error",
            Self::Active => "Active",
            Self::Deleted => "Deleted",
        }
    }
}

/// A value of `ScratchOrgInfo.SignupLanguage`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgInfoSignupLanguageValue {
    /// `en_US`.
    #[serde(rename = "en_US")]
    EnUS,
    /// `de`.
    #[serde(rename = "de")]
    De,
    /// `es`.
    #[serde(rename = "es")]
    Es,
    /// `fr`.
    #[serde(rename = "fr")]
    Fr,
    /// `it`.
    #[serde(rename = "it")]
    It,
    /// `ja`.
    #[serde(rename = "ja")]
    Ja,
    /// `sv`.
    #[serde(rename = "sv")]
    Sv,
    /// `ko`.
    #[serde(rename = "ko")]
    Ko,
    /// `zh_TW`.
    #[serde(rename = "zh_TW")]
    ZhTW,
    /// `zh_CN`.
    #[serde(rename = "zh_CN")]
    ZhCN,
    /// `pt_BR`.
    #[serde(rename = "pt_BR")]
    PtBR,
    /// `nl_NL`.
    #[serde(rename = "nl_NL")]
    NlNL,
    /// `da`.
    #[serde(rename = "da")]
    Da,
    /// `th`.
    #[serde(rename = "th")]
    Th,
    /// `fi`.
    #[serde(rename = "fi")]
    Fi,
    /// `ru`.
    #[serde(rename = "ru")]
    Ru,
    /// `es_MX`.
    #[serde(rename = "es_MX")]
    EsMX,
    /// `no`.
    #[serde(rename = "no")]
    No,
}

impl ListedValue for ScratchOrgInfoSignupLanguageValue {
    const LISTED: &'static [Self] = &[
        Self::EnUS,
        Self::De,
        Self::Es,
        Self::Fr,
        Self::It,
        Self::Ja,
        Self::Sv,
        Self::Ko,
        Self::ZhTW,
        Self::ZhCN,
        Self::PtBR,
        Self::NlNL,
        Self::Da,
        Self::Th,
        Self::Fi,
        Self::Ru,
        Self::EsMX,
        Self::No,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::EnUS => "en_US",
            Self::De => "de",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::It => "it",
            Self::Ja => "ja",
            Self::Sv => "sv",
            Self::Ko => "ko",
            Self::ZhTW => "zh_TW",
            Self::ZhCN => "zh_CN",
            Self::PtBR => "pt_BR",
            Self::NlNL => "nl_NL",
            Self::Da => "da",
            Self::Th => "th",
            Self::Fi => "fi",
            Self::Ru => "ru",
            Self::EsMX => "es_MX",
            Self::No => "no",
        }
    }
}

/// The facts of `ScratchOrgInfo`.
pub static SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "ScratchOrgInfo",
    "ScratchOrgInfo",
    "sobjects::scratch_org_info",
    "sobject-scratch-org-info",
    SObjectApi::Rest,
)
.with_key_prefix(KeyPrefix::from_static("2SR"))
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
static FIELDS: [SObjectFieldDescriptor; 43] = [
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
    SObjectFieldDescriptor::new("Edition", "edition", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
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
    SObjectFieldDescriptor::new("Username", "username", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("AdminEmail", "admin_email", FieldType::Email, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("OrgName", "org_name", FieldType::String, "xsd:string")
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("DurationDays", "duration_days", FieldType::Int, "xsd:int")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_digits(9),
    SObjectFieldDescriptor::new(
        "ConnectedAppConsumerKey",
        "connected_app_consumer_key",
        FieldType::String,
        "xsd:string",
    )
    .with_createable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(120)
    .with_byte_length(360),
    SObjectFieldDescriptor::new(
        "ConnectedAppCallbackUrl",
        "connected_app_callback_url",
        FieldType::TextArea,
        "xsd:string",
    )
    .with_extra_type_info("plaintextarea")
    .with_createable(true)
    .with_length(2000)
    .with_byte_length(6000),
    SObjectFieldDescriptor::new("Namespace", "namespace", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(15)
        .with_byte_length(45),
    SObjectFieldDescriptor::new("Features", "features", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_createable(true)
        .with_length(10000)
        .with_byte_length(30000),
    SObjectFieldDescriptor::new("Snapshot", "snapshot", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(15)
        .with_byte_length(45),
    SObjectFieldDescriptor::new("Country", "country", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(3)
        .with_byte_length(9),
    SObjectFieldDescriptor::new("Language", "language", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_restricted_picklist(true)
        .with_picklist_values(&[
            "en_US", "de", "es", "fr", "it", "ja", "sv", "ko", "zh_TW", "zh_CN", "pt_BR", "nl_NL",
            "da", "th", "fi", "ru", "es_MX", "no",
        ]),
    SObjectFieldDescriptor::new(
        "Package2AncestorIds",
        "package_2_ancestor_ids",
        FieldType::TextArea,
        "xsd:string",
    )
    .with_extra_type_info("plaintextarea")
    .with_nillable(true)
    .with_createable(true)
    .with_length(2000)
    .with_byte_length(6000),
    SObjectFieldDescriptor::new("SourceOrg", "source_org", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(54),
    SObjectFieldDescriptor::new(
        "HasSampleData",
        "has_sample_data",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new("Release", "release", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_restricted_picklist(true)
        .with_picklist_values(&["Current", "Preview", "Previous"]),
    SObjectFieldDescriptor::new(
        "SignupUsername",
        "signup_username",
        FieldType::String,
        "xsd:string",
    )
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new("Status", "status", FieldType::Picklist, "xsd:string")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_restricted_picklist(true)
        .with_picklist_values(&["New", "Creating", "Error", "Active", "Deleted"]),
    SObjectFieldDescriptor::new("ErrorCode", "error_code", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(8)
        .with_byte_length(24),
    SObjectFieldDescriptor::new("ScratchOrg", "scratch_org", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(15)
        .with_byte_length(45),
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
    .with_length(15)
    .with_byte_length(45),
    SObjectFieldDescriptor::new("AuthCode", "auth_code", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(120)
        .with_byte_length(360)
        .with_secret(true),
    SObjectFieldDescriptor::new(
        "SignupCountry",
        "signup_country",
        FieldType::String,
        "xsd:string",
    )
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(3)
    .with_byte_length(9),
    SObjectFieldDescriptor::new(
        "SignupLanguage",
        "signup_language",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(255)
    .with_byte_length(765)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "en_US", "de", "es", "fr", "it", "ja", "sv", "ko", "zh_TW", "zh_CN", "pt_BR", "nl_NL",
        "da", "th", "fi", "ru", "es_MX", "no",
    ]),
    SObjectFieldDescriptor::new(
        "SignupEmail",
        "signup_email",
        FieldType::Email,
        "xsd:string",
    )
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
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
    SObjectFieldDescriptor::new("LoginUrl", "login_url", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_length(2000)
        .with_byte_length(6000),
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
        "LastLoginDate",
        "last_login_date",
        FieldType::Date,
        "xsd:date",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new("DeletedBy", "deleted_by", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(15)
        .with_byte_length(45),
    SObjectFieldDescriptor::new("DeletedDate", "deleted_date", FieldType::Date, "xsd:date")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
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
    ChildRelationship::new("Feeds", "ScratchOrgInfoFeed", "ParentId").with_cascade_delete(true),
    ChildRelationship::new("Histories", "ScratchOrgInfoHistory", "ScratchOrgInfoId")
        .with_cascade_delete(true),
    ChildRelationship::new("ParentEntities", "NetworkActivityAudit", "ParentEntityId"),
    ChildRelationship::new("ProcessInstances", "ProcessInstance", "TargetObjectId")
        .with_cascade_delete(true),
    ChildRelationship::new("ProcessSteps", "ProcessInstanceHistory", "TargetObjectId"),
    ChildRelationship::new("Shares", "ScratchOrgInfoShare", "ParentId").with_cascade_delete(true),
];

/// The typed references of [`ScratchOrgInfo`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(all(feature = "sobject-scratch-org-info", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(all(feature = "sobject-scratch-org-info", feature = "sobject-user"))]
    impl super::super::Reference for CreatedBy {
        type From = super::ScratchOrgInfo;
        type To = super::super::user::User;
        const FIELD: super::ScratchOrgInfoField = super::ScratchOrgInfoField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(all(feature = "sobject-scratch-org-info", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(all(feature = "sobject-scratch-org-info", feature = "sobject-user"))]
    impl super::super::Reference for LastModifiedBy {
        type From = super::ScratchOrgInfo;
        type To = super::super::user::User;
        const FIELD: super::ScratchOrgInfoField = super::ScratchOrgInfoField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }
}
