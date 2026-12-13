//! The `SubscriberPackageVersion` object of the Tooling API, generated from its describe at API
//! version 68.0.
//!
//! [`SubscriberPackageVersion`] is the declared type
//! `packaging::packages::SubscriberPackageVersion`, re-exported here with the items written beside
//! it: one type per object. This module adds the field enum, the descriptor and `impl Record`.
//!
//! | Item | |
//! |---|---|
//! | [`SubscriberPackageVersion`] | the record, read from the server |
//! | [`SubscriberPackageVersionField`] | one variant per field, with its facts |
//! | [`SubscriberPackageVersionReleaseStateValue`] | the values of `ReleaseState` |
//! | [`SubscriberPackageVersionPackage2ContainerOptionsValue`] | the values of `Package2ContainerOptions` |
//! | [`SubscriberPackageVersionInstallValidationStatusValue`] | the values of `InstallValidationStatus` |
//! | [`SUBSCRIBER_PACKAGE_VERSION_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`](super::ListedValue),
//! which a create sends; the record holds a [`Picklist`](super::Picklist) of it, which keeps any
//! text read. The object has no secret field, so the module has no
//! `SubscriberPackageVersionWithoutSecrets`; see [the secret
//! rule](super#a-field-that-holds-a-secret) for its shape. The describe says
//! `SubscriberPackageVersion` is not createable, so the module has no `NewSubscriberPackageVersion`
//! type.

use serde::{Deserialize, Serialize};

use super::{
    FieldType, Record, RecordField, SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::KeyPrefix;

pub use crate::packaging::packages::{
    SubscriberPackageVersion, SubscriberPackageVersionInstallValidationStatusValue,
    SubscriberPackageVersionPackage2ContainerOptionsValue,
    SubscriberPackageVersionReleaseStateValue,
};

impl Record for SubscriberPackageVersion {
    const DESCRIPTOR: &'static SObjectDescriptor = &SUBSCRIBER_PACKAGE_VERSION_SOBJECT_DESCRIPTOR;
    type Field = SubscriberPackageVersionField;
    const FIELDS: &'static [SubscriberPackageVersionField] = SubscriberPackageVersionField::ALL;
}

/// A field of `SubscriberPackageVersion`, serialized as its API name.
///
/// Variant `n` is field `n` of [`SUBSCRIBER_PACKAGE_VERSION_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum SubscriberPackageVersionField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `SubscriberPackageId`.
    #[serde(rename = "SubscriberPackageId")]
    SubscriberPackageId,
    /// `Name`.
    #[serde(rename = "Name")]
    Name,
    /// `Description`.
    #[serde(rename = "Description")]
    Description,
    /// `PublisherName`.
    #[serde(rename = "PublisherName")]
    PublisherName,
    /// `MajorVersion`.
    #[serde(rename = "MajorVersion")]
    MajorVersion,
    /// `MinorVersion`.
    #[serde(rename = "MinorVersion")]
    MinorVersion,
    /// `PatchVersion`.
    #[serde(rename = "PatchVersion")]
    PatchVersion,
    /// `BuildNumber`.
    #[serde(rename = "BuildNumber")]
    BuildNumber,
    /// `ReleaseState`.
    #[serde(rename = "ReleaseState")]
    ReleaseState,
    /// `IsManaged`.
    #[serde(rename = "IsManaged")]
    IsManaged,
    /// `IsDeprecated`.
    #[serde(rename = "IsDeprecated")]
    IsDeprecated,
    /// `IsPasswordProtected`.
    #[serde(rename = "IsPasswordProtected")]
    IsPasswordProtected,
    /// `IsBeta`.
    #[serde(rename = "IsBeta")]
    IsBeta,
    /// `Package2ContainerOptions`.
    #[serde(rename = "Package2ContainerOptions")]
    Package2ContainerOptions,
    /// `IsSecurityReviewed`.
    #[serde(rename = "IsSecurityReviewed")]
    IsSecurityReviewed,
    /// `IsOrgDependent`.
    #[serde(rename = "IsOrgDependent")]
    IsOrgDependent,
    /// `AppExchangePackageName`.
    #[serde(rename = "AppExchangePackageName")]
    AppExchangePackageName,
    /// `AppExchangeDescription`.
    #[serde(rename = "AppExchangeDescription")]
    AppExchangeDescription,
    /// `AppExchangePublisherName`.
    #[serde(rename = "AppExchangePublisherName")]
    AppExchangePublisherName,
    /// `AppExchangeLogoUrl`.
    #[serde(rename = "AppExchangeLogoUrl")]
    AppExchangeLogoUrl,
    /// `ReleaseNotesUrl`.
    #[serde(rename = "ReleaseNotesUrl")]
    ReleaseNotesUrl,
    /// `PostInstallUrl`.
    #[serde(rename = "PostInstallUrl")]
    PostInstallUrl,
    /// `RemoteSiteSettings`.
    #[serde(rename = "RemoteSiteSettings")]
    RemoteSiteSettings,
    /// `CspTrustedSites`.
    #[serde(rename = "CspTrustedSites")]
    CspTrustedSites,
    /// `Profiles`.
    #[serde(rename = "Profiles")]
    Profiles,
    /// `Dependencies`.
    #[serde(rename = "Dependencies")]
    Dependencies,
    /// `InstallValidationStatus`.
    #[serde(rename = "InstallValidationStatus")]
    InstallValidationStatus,
}

impl RecordField for SubscriberPackageVersionField {
    type Record = SubscriberPackageVersion;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::SubscriberPackageId,
        Self::Name,
        Self::Description,
        Self::PublisherName,
        Self::MajorVersion,
        Self::MinorVersion,
        Self::PatchVersion,
        Self::BuildNumber,
        Self::ReleaseState,
        Self::IsManaged,
        Self::IsDeprecated,
        Self::IsPasswordProtected,
        Self::IsBeta,
        Self::Package2ContainerOptions,
        Self::IsSecurityReviewed,
        Self::IsOrgDependent,
        Self::AppExchangePackageName,
        Self::AppExchangeDescription,
        Self::AppExchangePublisherName,
        Self::AppExchangeLogoUrl,
        Self::ReleaseNotesUrl,
        Self::PostInstallUrl,
        Self::RemoteSiteSettings,
        Self::CspTrustedSites,
        Self::Profiles,
        Self::Dependencies,
        Self::InstallValidationStatus,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::SubscriberPackageId => &FIELDS[1],
            Self::Name => &FIELDS[2],
            Self::Description => &FIELDS[3],
            Self::PublisherName => &FIELDS[4],
            Self::MajorVersion => &FIELDS[5],
            Self::MinorVersion => &FIELDS[6],
            Self::PatchVersion => &FIELDS[7],
            Self::BuildNumber => &FIELDS[8],
            Self::ReleaseState => &FIELDS[9],
            Self::IsManaged => &FIELDS[10],
            Self::IsDeprecated => &FIELDS[11],
            Self::IsPasswordProtected => &FIELDS[12],
            Self::IsBeta => &FIELDS[13],
            Self::Package2ContainerOptions => &FIELDS[14],
            Self::IsSecurityReviewed => &FIELDS[15],
            Self::IsOrgDependent => &FIELDS[16],
            Self::AppExchangePackageName => &FIELDS[17],
            Self::AppExchangeDescription => &FIELDS[18],
            Self::AppExchangePublisherName => &FIELDS[19],
            Self::AppExchangeLogoUrl => &FIELDS[20],
            Self::ReleaseNotesUrl => &FIELDS[21],
            Self::PostInstallUrl => &FIELDS[22],
            Self::RemoteSiteSettings => &FIELDS[23],
            Self::CspTrustedSites => &FIELDS[24],
            Self::Profiles => &FIELDS[25],
            Self::Dependencies => &FIELDS[26],
            Self::InstallValidationStatus => &FIELDS[27],
        }
    }
}

/// The facts of `SubscriberPackageVersion`.
pub static SUBSCRIBER_PACKAGE_VERSION_SOBJECT_DESCRIPTOR: SObjectDescriptor =
    SObjectDescriptor::new(
        "SubscriberPackageVersion",
        "SubscriberPackageVersion",
        "sobjects::subscriber_package_version",
        "sobject-subscriber-package-version",
        SObjectApi::Tooling,
    )
    .with_key_prefix(KeyPrefix::from_static("04t"))
    .with_queryable(true)
    .with_retrieveable(true)
    .with_fields(&FIELDS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 28] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new(
        "SubscriberPackageId",
        "subscriber_package_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["SubscriberPackage"]),
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string")
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(240)
        .with_byte_length(720),
    SObjectFieldDescriptor::new(
        "Description",
        "description",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_length(1000)
    .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "PublisherName",
        "publisher_name",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(240)
    .with_byte_length(720),
    SObjectFieldDescriptor::new("MajorVersion", "major_version", FieldType::Int, "xsd:int")
        .with_nillable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_digits(9),
    SObjectFieldDescriptor::new("MinorVersion", "minor_version", FieldType::Int, "xsd:int")
        .with_nillable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_digits(9),
    SObjectFieldDescriptor::new("PatchVersion", "patch_version", FieldType::Int, "xsd:int")
        .with_nillable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_digits(9),
    SObjectFieldDescriptor::new("BuildNumber", "build_number", FieldType::Int, "xsd:int")
        .with_nillable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_digits(9),
    SObjectFieldDescriptor::new(
        "ReleaseState",
        "release_state",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&["Beta", "Released"]),
    SObjectFieldDescriptor::new("IsManaged", "is_managed", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "IsDeprecated",
        "is_deprecated",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "IsPasswordProtected",
        "is_password_protected",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new("IsBeta", "is_beta", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "Package2ContainerOptions",
        "package_2_container_options",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&["Managed", "Unlocked", "Locked"]),
    SObjectFieldDescriptor::new(
        "IsSecurityReviewed",
        "is_security_reviewed",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "IsOrgDependent",
        "is_org_dependent",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "AppExchangePackageName",
        "app_exchange_package_name",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(240)
    .with_byte_length(720),
    SObjectFieldDescriptor::new(
        "AppExchangeDescription",
        "app_exchange_description",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_length(3000)
    .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "AppExchangePublisherName",
        "app_exchange_publisher_name",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(240)
    .with_byte_length(720),
    SObjectFieldDescriptor::new(
        "AppExchangeLogoUrl",
        "app_exchange_logo_url",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_length(3000)
    .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "ReleaseNotesUrl",
        "release_notes_url",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_length(3000)
    .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "PostInstallUrl",
        "post_install_url",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_length(3000)
    .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "RemoteSiteSettings",
        "remote_site_settings",
        FieldType::ComplexValue,
        "SubscriberPackageRemoteSiteSettings",
    )
    .with_nillable(true),
    SObjectFieldDescriptor::new(
        "CspTrustedSites",
        "csp_trusted_sites",
        FieldType::ComplexValue,
        "SubscriberPackageCspTrustedSites",
    )
    .with_nillable(true),
    SObjectFieldDescriptor::new(
        "Profiles",
        "profiles",
        FieldType::ComplexValue,
        "SubscriberPackageProfiles",
    )
    .with_nillable(true),
    SObjectFieldDescriptor::new(
        "Dependencies",
        "dependencies",
        FieldType::ComplexValue,
        "SubscriberPackageDependencies",
    )
    .with_nillable(true),
    SObjectFieldDescriptor::new(
        "InstallValidationStatus",
        "install_validation_status",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "NoErrorsDetected",
        "BetaInstallIntoProductionOrg",
        "CannotInstallEarlierVersion",
        "CannotUpgradeBeta",
        "CannotUpgradeUnmanaged",
        "DeprecatedInstallPackage",
        "ExtensionsOnLocalPackages",
        "PackageNotInstalled",
        "PackageHasInDevExtensions",
        "UnauthorizedConvertedPackageInstallation",
        "InstallIntoDevOrg",
        "NoAccess",
        "PackagingDisabled",
        "PackagingNoAccess",
        "PackageUnavailable",
        "UninstallInProgress",
        "UnknownError",
        "NamespaceCollision",
        "DisabledPackage",
        "PackageMigrationMismatchVersion",
        "PackageBlocked",
        "DataCloudPackageApiVersion",
        "DataCloudPackageInstall",
        "PackageUnavailableCrc",
        "PackageUnavailableZip",
    ]),
];
