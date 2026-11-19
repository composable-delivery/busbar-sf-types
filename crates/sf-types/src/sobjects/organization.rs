//! The `Organization` object, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`Organization`] | the record, read from the server |
//! | [`OrganizationField`] | one variant per field, with its facts |
//! | [`OrganizationGeocodeAccuracyValue`] | the values of `GeocodeAccuracy` |
//! | [`OrganizationDefaultLocaleSidKeyValue`] | the values of `DefaultLocaleSidKey` |
//! | [`OrganizationTimeZoneSidKeyValue`] | the values of `TimeZoneSidKey` |
//! | [`OrganizationLanguageLocaleKeyValue`] | the values of `LanguageLocaleKey` |
//! | [`OrganizationDefaultAccountAccessValue`] | the values of `DefaultAccountAccess` |
//! | [`OrganizationDefaultContactAccessValue`] | the values of `DefaultContactAccess` |
//! | [`OrganizationDefaultOpportunityAccessValue`] | the values of `DefaultOpportunityAccess` |
//! | [`OrganizationDefaultLeadAccessValue`] | the values of `DefaultLeadAccess` |
//! | [`OrganizationDefaultCaseAccessValue`] | the values of `DefaultCaseAccess` |
//! | [`OrganizationDefaultCalendarAccessValue`] | the values of `DefaultCalendarAccess` |
//! | [`OrganizationDefaultPricebookAccessValue`] | the values of `DefaultPricebookAccess` |
//! | [`OrganizationDefaultCampaignAccessValue`] | the values of `DefaultCampaignAccess` |
//! | [`OrganizationUiSkinValue`] | the values of `UiSkin` |
//! | [`OrganizationOrganizationTypeValue`] | the values of `OrganizationType` |
//! | [`ORGANIZATION_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`], which a create sends;
//! the record holds a [`Picklist`] of it, which keeps any text read. The object has no secret
//! field, so the module has no `OrganizationWithoutSecrets`; see [the secret
//! rule](super#a-field-that-holds-a-secret) for its shape. The describe says `Organization` is not
//! createable, so the module has no `NewOrganization` type.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    Address, ChildRelationship, DateTime, FieldType, ListedValue, Picklist, Record, RecordField,
    SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `Organization` record (key prefix `00D`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::organization::Organization;
///
/// let record: Organization =
///     serde_json::from_str(r#"{"attributes": {"type": "Organization"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct Organization {
    /// `Id`: the record's ID. Set by Salesforce.
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// `Name`: text of at most 80 characters. Set by Salesforce on create; updateable.
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `Division`: text of at most 80 characters. Set by Salesforce on create; updateable.
    #[serde(rename = "Division", default, skip_serializing_if = "Option::is_none")]
    pub division: Option<String>,
    /// `Street`: long text of at most 255 characters. Set by Salesforce on create; updateable.
    #[serde(rename = "Street", default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// `City`: text of at most 40 characters. Set by Salesforce on create; updateable.
    #[serde(rename = "City", default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// `State`: text of at most 80 characters. Set by Salesforce on create; updateable.
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `PostalCode`: text of at most 20 characters. Set by Salesforce on create; updateable.
    #[serde(
        rename = "PostalCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub postal_code: Option<String>,
    /// `Country`: text of at most 80 characters. Set by Salesforce.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Latitude`: a number. Set by Salesforce on create; updateable.
    #[serde(rename = "Latitude", default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// `Longitude`: a number. Set by Salesforce on create; updateable.
    #[serde(rename = "Longitude", default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    /// `GeocodeAccuracy`: one of [`OrganizationGeocodeAccuracyValue`]. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "GeocodeAccuracy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub geocode_accuracy: Option<Picklist<OrganizationGeocodeAccuracyValue>>,
    /// `Address`: an address. Set by Salesforce.
    #[serde(rename = "Address", default, skip_serializing_if = "Option::is_none")]
    pub address: Option<Address>,
    /// `Phone`: a phone number. Set by Salesforce on create; updateable.
    #[serde(rename = "Phone", default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// `Fax`: a phone number. Set by Salesforce on create; updateable.
    #[serde(rename = "Fax", default, skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    /// `PrimaryContact`: text of at most 80 characters. Set by Salesforce on create; updateable.
    #[serde(
        rename = "PrimaryContact",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub primary_contact: Option<String>,
    /// `DefaultLocaleSidKey`: one of [`OrganizationDefaultLocaleSidKeyValue`]. Set by Salesforce on
    /// create; updateable.
    #[serde(
        rename = "DefaultLocaleSidKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_locale_sid_key: Option<Picklist<OrganizationDefaultLocaleSidKeyValue>>,
    /// `TimeZoneSidKey`: one of [`OrganizationTimeZoneSidKeyValue`]. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "TimeZoneSidKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub time_zone_sid_key: Option<Picklist<OrganizationTimeZoneSidKeyValue>>,
    /// `DefaultCurrencyIsoCode`: a whole number. Set by Salesforce.
    #[serde(
        rename = "DefaultCurrencyIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_currency_iso_code: Option<i32>,
    /// `LanguageLocaleKey`: one of [`OrganizationLanguageLocaleKeyValue`]. Set by Salesforce on
    /// create; updateable.
    #[serde(
        rename = "LanguageLocaleKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub language_locale_key: Option<Picklist<OrganizationLanguageLocaleKeyValue>>,
    /// `ReceivesInfoEmails`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "ReceivesInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_info_emails: Option<bool>,
    /// `ReceivesAdminInfoEmails`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "ReceivesAdminInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_admin_info_emails: Option<bool>,
    /// `PreferencesRequireOpportunityProducts`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesRequireOpportunityProducts",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_require_opportunity_products: Option<bool>,
    /// `PreferencesTransactionSecurityPolicy`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesTransactionSecurityPolicy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_transaction_security_policy: Option<bool>,
    /// `PreferencesConsentManagementEnabled`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesConsentManagementEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_consent_management_enabled: Option<bool>,
    /// `PreferencesAutoSelectIndividualOnMerge`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesAutoSelectIndividualOnMerge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_auto_select_individual_on_merge: Option<bool>,
    /// `PreferencesLightningLoginEnabled`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesLightningLoginEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_lightning_login_enabled: Option<bool>,
    /// `PreferencesOnlyLLPermUserAllowed`: `true` or `false`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "PreferencesOnlyLLPermUserAllowed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub preferences_only_ll_perm_user_allowed: Option<bool>,
    /// `FiscalYearStartMonth`: a whole number. Set by Salesforce.
    #[serde(
        rename = "FiscalYearStartMonth",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fiscal_year_start_month: Option<i32>,
    /// `UsesStartDateAsFiscalYearName`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "UsesStartDateAsFiscalYearName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub uses_start_date_as_fiscal_year_name: Option<bool>,
    /// `DefaultAccountAccess`: one of [`OrganizationDefaultAccountAccessValue`]. Set by Salesforce.
    #[serde(
        rename = "DefaultAccountAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_account_access: Option<Picklist<OrganizationDefaultAccountAccessValue>>,
    /// `DefaultContactAccess`: one of [`OrganizationDefaultContactAccessValue`]. Set by Salesforce.
    #[serde(
        rename = "DefaultContactAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_contact_access: Option<Picklist<OrganizationDefaultContactAccessValue>>,
    /// `DefaultOpportunityAccess`: one of [`OrganizationDefaultOpportunityAccessValue`]. Set by
    /// Salesforce.
    #[serde(
        rename = "DefaultOpportunityAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_opportunity_access: Option<Picklist<OrganizationDefaultOpportunityAccessValue>>,
    /// `DefaultLeadAccess`: one of [`OrganizationDefaultLeadAccessValue`]. Set by Salesforce.
    #[serde(
        rename = "DefaultLeadAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_lead_access: Option<Picklist<OrganizationDefaultLeadAccessValue>>,
    /// `DefaultCaseAccess`: one of [`OrganizationDefaultCaseAccessValue`]. Set by Salesforce.
    #[serde(
        rename = "DefaultCaseAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_case_access: Option<Picklist<OrganizationDefaultCaseAccessValue>>,
    /// `DefaultCalendarAccess`: one of [`OrganizationDefaultCalendarAccessValue`]. Set by
    /// Salesforce.
    #[serde(
        rename = "DefaultCalendarAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_calendar_access: Option<Picklist<OrganizationDefaultCalendarAccessValue>>,
    /// `DefaultPricebookAccess`: one of [`OrganizationDefaultPricebookAccessValue`]. Set by
    /// Salesforce.
    #[serde(
        rename = "DefaultPricebookAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_pricebook_access: Option<Picklist<OrganizationDefaultPricebookAccessValue>>,
    /// `DefaultCampaignAccess`: one of [`OrganizationDefaultCampaignAccessValue`]. Set by
    /// Salesforce.
    #[serde(
        rename = "DefaultCampaignAccess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_campaign_access: Option<Picklist<OrganizationDefaultCampaignAccessValue>>,
    /// `HomepageHtml`: long text of at most 32000 characters. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "HomepageHtml",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub homepage_html: Option<String>,
    /// `SystemModstamp`: an instant. Set by Salesforce.
    #[serde(
        rename = "SystemModstamp",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub system_modstamp: Option<DateTime>,
    /// `ComplianceBccEmail`: an email address. Set by Salesforce.
    #[serde(
        rename = "ComplianceBccEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub compliance_bcc_email: Option<String>,
    /// `UiSkin`: one of [`OrganizationUiSkinValue`]. Set by Salesforce on create; updateable.
    #[serde(rename = "UiSkin", default, skip_serializing_if = "Option::is_none")]
    pub ui_skin: Option<Picklist<OrganizationUiSkinValue>>,
    /// `SignupCountryIsoCode`: text of at most 2 characters. Set by Salesforce.
    #[serde(
        rename = "SignupCountryIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub signup_country_iso_code: Option<String>,
    /// `TrialExpirationDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "TrialExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trial_expiration_date: Option<DateTime>,
    /// `NumKnowledgeService`: a whole number. Set by Salesforce.
    #[serde(
        rename = "NumKnowledgeService",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub num_knowledge_service: Option<i32>,
    /// `OrganizationType`: one of [`OrganizationOrganizationTypeValue`]. Set by Salesforce.
    #[serde(
        rename = "OrganizationType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub organization_type: Option<Picklist<OrganizationOrganizationTypeValue>>,
    /// `NamespacePrefix`: text of at most 15 characters. Set by Salesforce.
    #[serde(
        rename = "NamespacePrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub namespace_prefix: Option<String>,
    /// `InstanceName`: text of at most 40 characters. Set by Salesforce.
    #[serde(
        rename = "InstanceName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub instance_name: Option<String>,
    /// `IsSandbox`: `true` or `false`. Set by Salesforce.
    #[serde(rename = "IsSandbox", default, skip_serializing_if = "Option::is_none")]
    pub is_sandbox: Option<bool>,
    /// `UsesWebToLead`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "UsesWebToLead",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub uses_web_to_lead: Option<bool>,
    /// `WebToLeadDefaultOwnerId`: a reference to `Group` or `User`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "WebToLeadDefaultOwnerId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_lead_default_owner_id: Option<RecordId>,
    /// `WebToLeadDefaultCreatorId`: a reference to `User`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "WebToLeadDefaultCreatorId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_lead_default_creator_id: Option<RecordId>,
    /// `WebToLeadEmailTemplateId`: a reference to `EmailTemplate`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "WebToLeadEmailTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_lead_email_template_id: Option<RecordId>,
    /// `DailyWebToLeadLimit`: a whole number. Set by Salesforce.
    #[serde(
        rename = "DailyWebToLeadLimit",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_web_to_lead_limit: Option<i32>,
    /// `DailyWebToLeadCount`: a whole number. Set by Salesforce.
    #[serde(
        rename = "DailyWebToLeadCount",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_web_to_lead_count: Option<i32>,
    /// `LastWebToLeadDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastWebToLeadDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_web_to_lead_date: Option<DateTime>,
    /// `UsesWebToCase`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "UsesWebToCase",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub uses_web_to_case: Option<bool>,
    /// `WebToCaseDefaultOwnerId`: a reference to `Group` or `User`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "WebToCaseDefaultOwnerId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_default_owner_id: Option<RecordId>,
    /// `WebToCaseDefaultCreatorId`: a reference to `User`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "WebToCaseDefaultCreatorId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_default_creator_id: Option<RecordId>,
    /// `WebToCaseEmailTemplateId`: a reference to `EmailTemplate`. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "WebToCaseEmailTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_email_template_id: Option<RecordId>,
    /// `WebToCaseAssignedEmailTemplateId`: a reference to `EmailTemplate`. Set by Salesforce on
    /// create; updateable.
    #[serde(
        rename = "WebToCaseAssignedEmailTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_assigned_email_template_id: Option<RecordId>,
    /// `WebToCaseCreatedEmailTemplateId`: a reference to `EmailTemplate`. Set by Salesforce on
    /// create; updateable.
    #[serde(
        rename = "WebToCaseCreatedEmailTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_created_email_template_id: Option<RecordId>,
    /// `WebToCaseDefaultOrigin`: text of at most 40 characters. Set by Salesforce on create;
    /// updateable.
    #[serde(
        rename = "WebToCaseDefaultOrigin",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub web_to_case_default_origin: Option<String>,
    /// `DailyWebToCaseLimit`: a whole number. Set by Salesforce.
    #[serde(
        rename = "DailyWebToCaseLimit",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_web_to_case_limit: Option<i32>,
    /// `DailyWebToCaseCount`: a whole number. Set by Salesforce.
    #[serde(
        rename = "DailyWebToCaseCount",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_web_to_case_count: Option<i32>,
    /// `LastWebToCaseDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastWebToCaseDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_web_to_case_date: Option<DateTime>,
    /// `MonthlyPageViewsUsed`: a whole number. Set by Salesforce.
    #[serde(
        rename = "MonthlyPageViewsUsed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_page_views_used: Option<i32>,
    /// `MonthlyPageViewsEntitlement`: a whole number. Set by Salesforce.
    #[serde(
        rename = "MonthlyPageViewsEntitlement",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_page_views_entitlement: Option<i32>,
    /// `IsReadOnly`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "IsReadOnly",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_read_only: Option<bool>,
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
}

impl Record for Organization {
    const DESCRIPTOR: &'static SObjectDescriptor = &ORGANIZATION_SOBJECT_DESCRIPTOR;
    type Field = OrganizationField;
    const FIELDS: &'static [OrganizationField] = OrganizationField::ALL;
}

/// A field of `Organization`, serialized as its API name.
///
/// Variant `n` is field `n` of [`ORGANIZATION_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `Name`.
    #[serde(rename = "Name")]
    Name,
    /// `Division`.
    #[serde(rename = "Division")]
    Division,
    /// `Street`.
    #[serde(rename = "Street")]
    Street,
    /// `City`.
    #[serde(rename = "City")]
    City,
    /// `State`.
    #[serde(rename = "State")]
    State,
    /// `PostalCode`.
    #[serde(rename = "PostalCode")]
    PostalCode,
    /// `Country`.
    #[serde(rename = "Country")]
    Country,
    /// `Latitude`.
    #[serde(rename = "Latitude")]
    Latitude,
    /// `Longitude`.
    #[serde(rename = "Longitude")]
    Longitude,
    /// `GeocodeAccuracy`.
    #[serde(rename = "GeocodeAccuracy")]
    GeocodeAccuracy,
    /// `Address`.
    #[serde(rename = "Address")]
    Address,
    /// `Phone`.
    #[serde(rename = "Phone")]
    Phone,
    /// `Fax`.
    #[serde(rename = "Fax")]
    Fax,
    /// `PrimaryContact`.
    #[serde(rename = "PrimaryContact")]
    PrimaryContact,
    /// `DefaultLocaleSidKey`.
    #[serde(rename = "DefaultLocaleSidKey")]
    DefaultLocaleSidKey,
    /// `TimeZoneSidKey`.
    #[serde(rename = "TimeZoneSidKey")]
    TimeZoneSidKey,
    /// `DefaultCurrencyIsoCode`.
    #[serde(rename = "DefaultCurrencyIsoCode")]
    DefaultCurrencyIsoCode,
    /// `LanguageLocaleKey`.
    #[serde(rename = "LanguageLocaleKey")]
    LanguageLocaleKey,
    /// `ReceivesInfoEmails`.
    #[serde(rename = "ReceivesInfoEmails")]
    ReceivesInfoEmails,
    /// `ReceivesAdminInfoEmails`.
    #[serde(rename = "ReceivesAdminInfoEmails")]
    ReceivesAdminInfoEmails,
    /// `PreferencesRequireOpportunityProducts`.
    #[serde(rename = "PreferencesRequireOpportunityProducts")]
    PreferencesRequireOpportunityProducts,
    /// `PreferencesTransactionSecurityPolicy`.
    #[serde(rename = "PreferencesTransactionSecurityPolicy")]
    PreferencesTransactionSecurityPolicy,
    /// `PreferencesConsentManagementEnabled`.
    #[serde(rename = "PreferencesConsentManagementEnabled")]
    PreferencesConsentManagementEnabled,
    /// `PreferencesAutoSelectIndividualOnMerge`.
    #[serde(rename = "PreferencesAutoSelectIndividualOnMerge")]
    PreferencesAutoSelectIndividualOnMerge,
    /// `PreferencesLightningLoginEnabled`.
    #[serde(rename = "PreferencesLightningLoginEnabled")]
    PreferencesLightningLoginEnabled,
    /// `PreferencesOnlyLLPermUserAllowed`.
    #[serde(rename = "PreferencesOnlyLLPermUserAllowed")]
    PreferencesOnlyLLPermUserAllowed,
    /// `FiscalYearStartMonth`.
    #[serde(rename = "FiscalYearStartMonth")]
    FiscalYearStartMonth,
    /// `UsesStartDateAsFiscalYearName`.
    #[serde(rename = "UsesStartDateAsFiscalYearName")]
    UsesStartDateAsFiscalYearName,
    /// `DefaultAccountAccess`.
    #[serde(rename = "DefaultAccountAccess")]
    DefaultAccountAccess,
    /// `DefaultContactAccess`.
    #[serde(rename = "DefaultContactAccess")]
    DefaultContactAccess,
    /// `DefaultOpportunityAccess`.
    #[serde(rename = "DefaultOpportunityAccess")]
    DefaultOpportunityAccess,
    /// `DefaultLeadAccess`.
    #[serde(rename = "DefaultLeadAccess")]
    DefaultLeadAccess,
    /// `DefaultCaseAccess`.
    #[serde(rename = "DefaultCaseAccess")]
    DefaultCaseAccess,
    /// `DefaultCalendarAccess`.
    #[serde(rename = "DefaultCalendarAccess")]
    DefaultCalendarAccess,
    /// `DefaultPricebookAccess`.
    #[serde(rename = "DefaultPricebookAccess")]
    DefaultPricebookAccess,
    /// `DefaultCampaignAccess`.
    #[serde(rename = "DefaultCampaignAccess")]
    DefaultCampaignAccess,
    /// `HomepageHtml`.
    #[serde(rename = "HomepageHtml")]
    HomepageHtml,
    /// `SystemModstamp`.
    #[serde(rename = "SystemModstamp")]
    SystemModstamp,
    /// `ComplianceBccEmail`.
    #[serde(rename = "ComplianceBccEmail")]
    ComplianceBccEmail,
    /// `UiSkin`.
    #[serde(rename = "UiSkin")]
    UiSkin,
    /// `SignupCountryIsoCode`.
    #[serde(rename = "SignupCountryIsoCode")]
    SignupCountryIsoCode,
    /// `TrialExpirationDate`.
    #[serde(rename = "TrialExpirationDate")]
    TrialExpirationDate,
    /// `NumKnowledgeService`.
    #[serde(rename = "NumKnowledgeService")]
    NumKnowledgeService,
    /// `OrganizationType`.
    #[serde(rename = "OrganizationType")]
    OrganizationType,
    /// `NamespacePrefix`.
    #[serde(rename = "NamespacePrefix")]
    NamespacePrefix,
    /// `InstanceName`.
    #[serde(rename = "InstanceName")]
    InstanceName,
    /// `IsSandbox`.
    #[serde(rename = "IsSandbox")]
    IsSandbox,
    /// `UsesWebToLead`.
    #[serde(rename = "UsesWebToLead")]
    UsesWebToLead,
    /// `WebToLeadDefaultOwnerId`.
    #[serde(rename = "WebToLeadDefaultOwnerId")]
    WebToLeadDefaultOwnerId,
    /// `WebToLeadDefaultCreatorId`.
    #[serde(rename = "WebToLeadDefaultCreatorId")]
    WebToLeadDefaultCreatorId,
    /// `WebToLeadEmailTemplateId`.
    #[serde(rename = "WebToLeadEmailTemplateId")]
    WebToLeadEmailTemplateId,
    /// `DailyWebToLeadLimit`.
    #[serde(rename = "DailyWebToLeadLimit")]
    DailyWebToLeadLimit,
    /// `DailyWebToLeadCount`.
    #[serde(rename = "DailyWebToLeadCount")]
    DailyWebToLeadCount,
    /// `LastWebToLeadDate`.
    #[serde(rename = "LastWebToLeadDate")]
    LastWebToLeadDate,
    /// `UsesWebToCase`.
    #[serde(rename = "UsesWebToCase")]
    UsesWebToCase,
    /// `WebToCaseDefaultOwnerId`.
    #[serde(rename = "WebToCaseDefaultOwnerId")]
    WebToCaseDefaultOwnerId,
    /// `WebToCaseDefaultCreatorId`.
    #[serde(rename = "WebToCaseDefaultCreatorId")]
    WebToCaseDefaultCreatorId,
    /// `WebToCaseEmailTemplateId`.
    #[serde(rename = "WebToCaseEmailTemplateId")]
    WebToCaseEmailTemplateId,
    /// `WebToCaseAssignedEmailTemplateId`.
    #[serde(rename = "WebToCaseAssignedEmailTemplateId")]
    WebToCaseAssignedEmailTemplateId,
    /// `WebToCaseCreatedEmailTemplateId`.
    #[serde(rename = "WebToCaseCreatedEmailTemplateId")]
    WebToCaseCreatedEmailTemplateId,
    /// `WebToCaseDefaultOrigin`.
    #[serde(rename = "WebToCaseDefaultOrigin")]
    WebToCaseDefaultOrigin,
    /// `DailyWebToCaseLimit`.
    #[serde(rename = "DailyWebToCaseLimit")]
    DailyWebToCaseLimit,
    /// `DailyWebToCaseCount`.
    #[serde(rename = "DailyWebToCaseCount")]
    DailyWebToCaseCount,
    /// `LastWebToCaseDate`.
    #[serde(rename = "LastWebToCaseDate")]
    LastWebToCaseDate,
    /// `MonthlyPageViewsUsed`.
    #[serde(rename = "MonthlyPageViewsUsed")]
    MonthlyPageViewsUsed,
    /// `MonthlyPageViewsEntitlement`.
    #[serde(rename = "MonthlyPageViewsEntitlement")]
    MonthlyPageViewsEntitlement,
    /// `IsReadOnly`.
    #[serde(rename = "IsReadOnly")]
    IsReadOnly,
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
}

impl RecordField for OrganizationField {
    type Record = Organization;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::Name,
        Self::Division,
        Self::Street,
        Self::City,
        Self::State,
        Self::PostalCode,
        Self::Country,
        Self::Latitude,
        Self::Longitude,
        Self::GeocodeAccuracy,
        Self::Address,
        Self::Phone,
        Self::Fax,
        Self::PrimaryContact,
        Self::DefaultLocaleSidKey,
        Self::TimeZoneSidKey,
        Self::DefaultCurrencyIsoCode,
        Self::LanguageLocaleKey,
        Self::ReceivesInfoEmails,
        Self::ReceivesAdminInfoEmails,
        Self::PreferencesRequireOpportunityProducts,
        Self::PreferencesTransactionSecurityPolicy,
        Self::PreferencesConsentManagementEnabled,
        Self::PreferencesAutoSelectIndividualOnMerge,
        Self::PreferencesLightningLoginEnabled,
        Self::PreferencesOnlyLLPermUserAllowed,
        Self::FiscalYearStartMonth,
        Self::UsesStartDateAsFiscalYearName,
        Self::DefaultAccountAccess,
        Self::DefaultContactAccess,
        Self::DefaultOpportunityAccess,
        Self::DefaultLeadAccess,
        Self::DefaultCaseAccess,
        Self::DefaultCalendarAccess,
        Self::DefaultPricebookAccess,
        Self::DefaultCampaignAccess,
        Self::HomepageHtml,
        Self::SystemModstamp,
        Self::ComplianceBccEmail,
        Self::UiSkin,
        Self::SignupCountryIsoCode,
        Self::TrialExpirationDate,
        Self::NumKnowledgeService,
        Self::OrganizationType,
        Self::NamespacePrefix,
        Self::InstanceName,
        Self::IsSandbox,
        Self::UsesWebToLead,
        Self::WebToLeadDefaultOwnerId,
        Self::WebToLeadDefaultCreatorId,
        Self::WebToLeadEmailTemplateId,
        Self::DailyWebToLeadLimit,
        Self::DailyWebToLeadCount,
        Self::LastWebToLeadDate,
        Self::UsesWebToCase,
        Self::WebToCaseDefaultOwnerId,
        Self::WebToCaseDefaultCreatorId,
        Self::WebToCaseEmailTemplateId,
        Self::WebToCaseAssignedEmailTemplateId,
        Self::WebToCaseCreatedEmailTemplateId,
        Self::WebToCaseDefaultOrigin,
        Self::DailyWebToCaseLimit,
        Self::DailyWebToCaseCount,
        Self::LastWebToCaseDate,
        Self::MonthlyPageViewsUsed,
        Self::MonthlyPageViewsEntitlement,
        Self::IsReadOnly,
        Self::CreatedDate,
        Self::CreatedById,
        Self::LastModifiedDate,
        Self::LastModifiedById,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::Name => &FIELDS[1],
            Self::Division => &FIELDS[2],
            Self::Street => &FIELDS[3],
            Self::City => &FIELDS[4],
            Self::State => &FIELDS[5],
            Self::PostalCode => &FIELDS[6],
            Self::Country => &FIELDS[7],
            Self::Latitude => &FIELDS[8],
            Self::Longitude => &FIELDS[9],
            Self::GeocodeAccuracy => &FIELDS[10],
            Self::Address => &FIELDS[11],
            Self::Phone => &FIELDS[12],
            Self::Fax => &FIELDS[13],
            Self::PrimaryContact => &FIELDS[14],
            Self::DefaultLocaleSidKey => &FIELDS[15],
            Self::TimeZoneSidKey => &FIELDS[16],
            Self::DefaultCurrencyIsoCode => &FIELDS[17],
            Self::LanguageLocaleKey => &FIELDS[18],
            Self::ReceivesInfoEmails => &FIELDS[19],
            Self::ReceivesAdminInfoEmails => &FIELDS[20],
            Self::PreferencesRequireOpportunityProducts => &FIELDS[21],
            Self::PreferencesTransactionSecurityPolicy => &FIELDS[22],
            Self::PreferencesConsentManagementEnabled => &FIELDS[23],
            Self::PreferencesAutoSelectIndividualOnMerge => &FIELDS[24],
            Self::PreferencesLightningLoginEnabled => &FIELDS[25],
            Self::PreferencesOnlyLLPermUserAllowed => &FIELDS[26],
            Self::FiscalYearStartMonth => &FIELDS[27],
            Self::UsesStartDateAsFiscalYearName => &FIELDS[28],
            Self::DefaultAccountAccess => &FIELDS[29],
            Self::DefaultContactAccess => &FIELDS[30],
            Self::DefaultOpportunityAccess => &FIELDS[31],
            Self::DefaultLeadAccess => &FIELDS[32],
            Self::DefaultCaseAccess => &FIELDS[33],
            Self::DefaultCalendarAccess => &FIELDS[34],
            Self::DefaultPricebookAccess => &FIELDS[35],
            Self::DefaultCampaignAccess => &FIELDS[36],
            Self::HomepageHtml => &FIELDS[37],
            Self::SystemModstamp => &FIELDS[38],
            Self::ComplianceBccEmail => &FIELDS[39],
            Self::UiSkin => &FIELDS[40],
            Self::SignupCountryIsoCode => &FIELDS[41],
            Self::TrialExpirationDate => &FIELDS[42],
            Self::NumKnowledgeService => &FIELDS[43],
            Self::OrganizationType => &FIELDS[44],
            Self::NamespacePrefix => &FIELDS[45],
            Self::InstanceName => &FIELDS[46],
            Self::IsSandbox => &FIELDS[47],
            Self::UsesWebToLead => &FIELDS[48],
            Self::WebToLeadDefaultOwnerId => &FIELDS[49],
            Self::WebToLeadDefaultCreatorId => &FIELDS[50],
            Self::WebToLeadEmailTemplateId => &FIELDS[51],
            Self::DailyWebToLeadLimit => &FIELDS[52],
            Self::DailyWebToLeadCount => &FIELDS[53],
            Self::LastWebToLeadDate => &FIELDS[54],
            Self::UsesWebToCase => &FIELDS[55],
            Self::WebToCaseDefaultOwnerId => &FIELDS[56],
            Self::WebToCaseDefaultCreatorId => &FIELDS[57],
            Self::WebToCaseEmailTemplateId => &FIELDS[58],
            Self::WebToCaseAssignedEmailTemplateId => &FIELDS[59],
            Self::WebToCaseCreatedEmailTemplateId => &FIELDS[60],
            Self::WebToCaseDefaultOrigin => &FIELDS[61],
            Self::DailyWebToCaseLimit => &FIELDS[62],
            Self::DailyWebToCaseCount => &FIELDS[63],
            Self::LastWebToCaseDate => &FIELDS[64],
            Self::MonthlyPageViewsUsed => &FIELDS[65],
            Self::MonthlyPageViewsEntitlement => &FIELDS[66],
            Self::IsReadOnly => &FIELDS[67],
            Self::CreatedDate => &FIELDS[68],
            Self::CreatedById => &FIELDS[69],
            Self::LastModifiedDate => &FIELDS[70],
            Self::LastModifiedById => &FIELDS[71],
        }
    }
}

/// A value of `Organization.GeocodeAccuracy`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationGeocodeAccuracyValue {
    /// `Address`.
    #[serde(rename = "Address")]
    Address,
    /// `NearAddress`.
    #[serde(rename = "NearAddress")]
    NearAddress,
    /// `Block`.
    #[serde(rename = "Block")]
    Block,
    /// `Street`.
    #[serde(rename = "Street")]
    Street,
    /// `ExtendedZip`.
    #[serde(rename = "ExtendedZip")]
    ExtendedZip,
    /// `Zip`.
    #[serde(rename = "Zip")]
    Zip,
    /// `Neighborhood`.
    #[serde(rename = "Neighborhood")]
    Neighborhood,
    /// `City`.
    #[serde(rename = "City")]
    City,
    /// `County`.
    #[serde(rename = "County")]
    County,
    /// `State`.
    #[serde(rename = "State")]
    State,
    /// `Unknown`.
    #[serde(rename = "Unknown")]
    Unknown,
}

impl ListedValue for OrganizationGeocodeAccuracyValue {
    const LISTED: &'static [Self] = &[
        Self::Address,
        Self::NearAddress,
        Self::Block,
        Self::Street,
        Self::ExtendedZip,
        Self::Zip,
        Self::Neighborhood,
        Self::City,
        Self::County,
        Self::State,
        Self::Unknown,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Address => "Address",
            Self::NearAddress => "NearAddress",
            Self::Block => "Block",
            Self::Street => "Street",
            Self::ExtendedZip => "ExtendedZip",
            Self::Zip => "Zip",
            Self::Neighborhood => "Neighborhood",
            Self::City => "City",
            Self::County => "County",
            Self::State => "State",
            Self::Unknown => "Unknown",
        }
    }
}

/// A value of `Organization.DefaultLocaleSidKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultLocaleSidKeyValue {
    /// `af`.
    #[serde(rename = "af")]
    Af,
    /// `af_ZA`.
    #[serde(rename = "af_ZA")]
    AfZA,
    /// `sq`.
    #[serde(rename = "sq")]
    Sq,
    /// `sq_AL`.
    #[serde(rename = "sq_AL")]
    SqAL,
    /// `am`.
    #[serde(rename = "am")]
    Am,
    /// `am_ET`.
    #[serde(rename = "am_ET")]
    AmET,
    /// `ar`.
    #[serde(rename = "ar")]
    Ar,
    /// `ar_DZ`.
    #[serde(rename = "ar_DZ")]
    ArDZ,
    /// `ar_BH`.
    #[serde(rename = "ar_BH")]
    ArBH,
    /// `ar_EG`.
    #[serde(rename = "ar_EG")]
    ArEG,
    /// `ar_IQ`.
    #[serde(rename = "ar_IQ")]
    ArIQ,
    /// `ar_JO`.
    #[serde(rename = "ar_JO")]
    ArJO,
    /// `ar_KW`.
    #[serde(rename = "ar_KW")]
    ArKW,
    /// `ar_LB`.
    #[serde(rename = "ar_LB")]
    ArLB,
    /// `ar_LY`.
    #[serde(rename = "ar_LY")]
    ArLY,
    /// `ar_MA`.
    #[serde(rename = "ar_MA")]
    ArMA,
    /// `ar_OM`.
    #[serde(rename = "ar_OM")]
    ArOM,
    /// `ar_QA`.
    #[serde(rename = "ar_QA")]
    ArQA,
    /// `ar_SA`.
    #[serde(rename = "ar_SA")]
    ArSA,
    /// `ar_SD`.
    #[serde(rename = "ar_SD")]
    ArSD,
    /// `ar_TN`.
    #[serde(rename = "ar_TN")]
    ArTN,
    /// `ar_AE`.
    #[serde(rename = "ar_AE")]
    ArAE,
    /// `ar_YE`.
    #[serde(rename = "ar_YE")]
    ArYE,
    /// `hy`.
    #[serde(rename = "hy")]
    Hy,
    /// `hy_AM`.
    #[serde(rename = "hy_AM")]
    HyAM,
    /// `az_AZ`.
    #[serde(rename = "az_AZ")]
    AzAZ,
    /// `bn`.
    #[serde(rename = "bn")]
    Bn,
    /// `bn_BD`.
    #[serde(rename = "bn_BD")]
    BnBD,
    /// `bn_IN`.
    #[serde(rename = "bn_IN")]
    BnIN,
    /// `eu`.
    #[serde(rename = "eu")]
    Eu,
    /// `eu_ES`.
    #[serde(rename = "eu_ES")]
    EuES,
    /// `be_BY`.
    #[serde(rename = "be_BY")]
    BeBY,
    /// `bs`.
    #[serde(rename = "bs")]
    Bs,
    /// `bs_BA`.
    #[serde(rename = "bs_BA")]
    BsBA,
    /// `bg`.
    #[serde(rename = "bg")]
    Bg,
    /// `bg_BG`.
    #[serde(rename = "bg_BG")]
    BgBG,
    /// `my`.
    #[serde(rename = "my")]
    My,
    /// `my_MM`.
    #[serde(rename = "my_MM")]
    MyMM,
    /// `cac`.
    #[serde(rename = "cac")]
    Cac,
    /// `cak`.
    #[serde(rename = "cak")]
    Cak,
    /// `ca`.
    #[serde(rename = "ca")]
    Ca,
    /// `ca_ES_EURO`.
    #[serde(rename = "ca_ES_EURO")]
    CaESEURO,
    /// `ca_ES`.
    #[serde(rename = "ca_ES")]
    CaES,
    /// `zh`.
    #[serde(rename = "zh")]
    Zh,
    /// `zh_CN_PINYIN`.
    #[serde(rename = "zh_CN_PINYIN")]
    ZhCNPINYIN,
    /// `zh_CN_STROKE`.
    #[serde(rename = "zh_CN_STROKE")]
    ZhCNSTROKE,
    /// `zh_CN`.
    #[serde(rename = "zh_CN")]
    ZhCN,
    /// `zh_HK_STROKE`.
    #[serde(rename = "zh_HK_STROKE")]
    ZhHKSTROKE,
    /// `zh_HK`.
    #[serde(rename = "zh_HK")]
    ZhHK,
    /// `zh_MO`.
    #[serde(rename = "zh_MO")]
    ZhMO,
    /// `zh_MY`.
    #[serde(rename = "zh_MY")]
    ZhMY,
    /// `zh_SG`.
    #[serde(rename = "zh_SG")]
    ZhSG,
    /// `zh_TW_STROKE`.
    #[serde(rename = "zh_TW_STROKE")]
    ZhTWSTROKE,
    /// `zh_TW`.
    #[serde(rename = "zh_TW")]
    ZhTW,
    /// `hr`.
    #[serde(rename = "hr")]
    Hr,
    /// `hr_HR`.
    #[serde(rename = "hr_HR")]
    HrHR,
    /// `cs`.
    #[serde(rename = "cs")]
    Cs,
    /// `cs_CZ`.
    #[serde(rename = "cs_CZ")]
    CsCZ,
    /// `da`.
    #[serde(rename = "da")]
    Da,
    /// `da_DK`.
    #[serde(rename = "da_DK")]
    DaDK,
    /// `nl`.
    #[serde(rename = "nl")]
    Nl,
    /// `nl_AW`.
    #[serde(rename = "nl_AW")]
    NlAW,
    /// `nl_BE`.
    #[serde(rename = "nl_BE")]
    NlBE,
    /// `nl_NL`.
    #[serde(rename = "nl_NL")]
    NlNL,
    /// `nl_SR`.
    #[serde(rename = "nl_SR")]
    NlSR,
    /// `dz_BT`.
    #[serde(rename = "dz_BT")]
    DzBT,
    /// `en_AL`.
    #[serde(rename = "en_AL")]
    EnAL,
    /// `en_AD`.
    #[serde(rename = "en_AD")]
    EnAD,
    /// `en_AG`.
    #[serde(rename = "en_AG")]
    EnAG,
    /// `en_AU`.
    #[serde(rename = "en_AU")]
    EnAU,
    /// `en_AT`.
    #[serde(rename = "en_AT")]
    EnAT,
    /// `en_BS`.
    #[serde(rename = "en_BS")]
    EnBS,
    /// `en_BB`.
    #[serde(rename = "en_BB")]
    EnBB,
    /// `en_BE`.
    #[serde(rename = "en_BE")]
    EnBE,
    /// `en_BZ`.
    #[serde(rename = "en_BZ")]
    EnBZ,
    /// `en_BM`.
    #[serde(rename = "en_BM")]
    EnBM,
    /// `en_BA`.
    #[serde(rename = "en_BA")]
    EnBA,
    /// `en_BW`.
    #[serde(rename = "en_BW")]
    EnBW,
    /// `en_BR`.
    #[serde(rename = "en_BR")]
    EnBR,
    /// `en_BG`.
    #[serde(rename = "en_BG")]
    EnBG,
    /// `en_CM`.
    #[serde(rename = "en_CM")]
    EnCM,
    /// `en_CA`.
    #[serde(rename = "en_CA")]
    EnCA,
    /// `en_KY`.
    #[serde(rename = "en_KY")]
    EnKY,
    /// `en_HR`.
    #[serde(rename = "en_HR")]
    EnHR,
    /// `en_CY`.
    #[serde(rename = "en_CY")]
    EnCY,
    /// `en_CZ`.
    #[serde(rename = "en_CZ")]
    EnCZ,
    /// `en_DK`.
    #[serde(rename = "en_DK")]
    EnDK,
    /// `en_DM`.
    #[serde(rename = "en_DM")]
    EnDM,
    /// `en_ER`.
    #[serde(rename = "en_ER")]
    EnER,
    /// `en_EE`.
    #[serde(rename = "en_EE")]
    EnEE,
    /// `en_SZ`.
    #[serde(rename = "en_SZ")]
    EnSZ,
    /// `en_FK`.
    #[serde(rename = "en_FK")]
    EnFK,
    /// `en_FJ`.
    #[serde(rename = "en_FJ")]
    EnFJ,
    /// `en_FI`.
    #[serde(rename = "en_FI")]
    EnFI,
    /// `en_FR`.
    #[serde(rename = "en_FR")]
    EnFR,
    /// `en_GM`.
    #[serde(rename = "en_GM")]
    EnGM,
    /// `en_DE`.
    #[serde(rename = "en_DE")]
    EnDE,
    /// `en_GH`.
    #[serde(rename = "en_GH")]
    EnGH,
    /// `en_GI`.
    #[serde(rename = "en_GI")]
    EnGI,
    /// `en_GR`.
    #[serde(rename = "en_GR")]
    EnGR,
    /// `en_GD`.
    #[serde(rename = "en_GD")]
    EnGD,
    /// `en_GY`.
    #[serde(rename = "en_GY")]
    EnGY,
    /// `en_HK`.
    #[serde(rename = "en_HK")]
    EnHK,
    /// `en_HU`.
    #[serde(rename = "en_HU")]
    EnHU,
    /// `en_IS`.
    #[serde(rename = "en_IS")]
    EnIS,
    /// `en_IN`.
    #[serde(rename = "en_IN")]
    EnIN,
    /// `en_ID`.
    #[serde(rename = "en_ID")]
    EnID,
    /// `en_IE_EURO`.
    #[serde(rename = "en_IE_EURO")]
    EnIEEURO,
    /// `en_IE`.
    #[serde(rename = "en_IE")]
    EnIE,
    /// `en_IL`.
    #[serde(rename = "en_IL")]
    EnIL,
    /// `en_IT`.
    #[serde(rename = "en_IT")]
    EnIT,
    /// `en_JM`.
    #[serde(rename = "en_JM")]
    EnJM,
    /// `en_JP`.
    #[serde(rename = "en_JP")]
    EnJP,
    /// `en_KE`.
    #[serde(rename = "en_KE")]
    EnKE,
    /// `en_LV`.
    #[serde(rename = "en_LV")]
    EnLV,
    /// `en_LR`.
    #[serde(rename = "en_LR")]
    EnLR,
    /// `en_LI`.
    #[serde(rename = "en_LI")]
    EnLI,
    /// `en_LT`.
    #[serde(rename = "en_LT")]
    EnLT,
    /// `en_LU`.
    #[serde(rename = "en_LU")]
    EnLU,
    /// `en_MG`.
    #[serde(rename = "en_MG")]
    EnMG,
    /// `en_MW`.
    #[serde(rename = "en_MW")]
    EnMW,
    /// `en_MY`.
    #[serde(rename = "en_MY")]
    EnMY,
    /// `en_MT`.
    #[serde(rename = "en_MT")]
    EnMT,
    /// `en_MU`.
    #[serde(rename = "en_MU")]
    EnMU,
    /// `en_MX`.
    #[serde(rename = "en_MX")]
    EnMX,
    /// `en_MC`.
    #[serde(rename = "en_MC")]
    EnMC,
    /// `en_ME`.
    #[serde(rename = "en_ME")]
    EnME,
    /// `en_NA`.
    #[serde(rename = "en_NA")]
    EnNA,
    /// `en_NL`.
    #[serde(rename = "en_NL")]
    EnNL,
    /// `en_NZ`.
    #[serde(rename = "en_NZ")]
    EnNZ,
    /// `en_NG`.
    #[serde(rename = "en_NG")]
    EnNG,
    /// `en_MK`.
    #[serde(rename = "en_MK")]
    EnMK,
    /// `en_NO`.
    #[serde(rename = "en_NO")]
    EnNO,
    /// `en_PK`.
    #[serde(rename = "en_PK")]
    EnPK,
    /// `en_PG`.
    #[serde(rename = "en_PG")]
    EnPG,
    /// `en_PH`.
    #[serde(rename = "en_PH")]
    EnPH,
    /// `en_PL`.
    #[serde(rename = "en_PL")]
    EnPL,
    /// `en_PT`.
    #[serde(rename = "en_PT")]
    EnPT,
    /// `en_RO`.
    #[serde(rename = "en_RO")]
    EnRO,
    /// `en_RW`.
    #[serde(rename = "en_RW")]
    EnRW,
    /// `en_WS`.
    #[serde(rename = "en_WS")]
    EnWS,
    /// `en_SA`.
    #[serde(rename = "en_SA")]
    EnSA,
    /// `en_RS`.
    #[serde(rename = "en_RS")]
    EnRS,
    /// `en_SC`.
    #[serde(rename = "en_SC")]
    EnSC,
    /// `en_SL`.
    #[serde(rename = "en_SL")]
    EnSL,
    /// `en_SG`.
    #[serde(rename = "en_SG")]
    EnSG,
    /// `en_SX`.
    #[serde(rename = "en_SX")]
    EnSX,
    /// `en_SK`.
    #[serde(rename = "en_SK")]
    EnSK,
    /// `en_SI`.
    #[serde(rename = "en_SI")]
    EnSI,
    /// `en_SB`.
    #[serde(rename = "en_SB")]
    EnSB,
    /// `en_ZA`.
    #[serde(rename = "en_ZA")]
    EnZA,
    /// `en_KR`.
    #[serde(rename = "en_KR")]
    EnKR,
    /// `en_ES`.
    #[serde(rename = "en_ES")]
    EnES,
    /// `en_SH`.
    #[serde(rename = "en_SH")]
    EnSH,
    /// `en_KN`.
    #[serde(rename = "en_KN")]
    EnKN,
    /// `en_LC`.
    #[serde(rename = "en_LC")]
    EnLC,
    /// `en_VC`.
    #[serde(rename = "en_VC")]
    EnVC,
    /// `en_SE`.
    #[serde(rename = "en_SE")]
    EnSE,
    /// `en_CH`.
    #[serde(rename = "en_CH")]
    EnCH,
    /// `en_TW`.
    #[serde(rename = "en_TW")]
    EnTW,
    /// `en_TZ`.
    #[serde(rename = "en_TZ")]
    EnTZ,
    /// `en_TH`.
    #[serde(rename = "en_TH")]
    EnTH,
    /// `en_TO`.
    #[serde(rename = "en_TO")]
    EnTO,
    /// `en_TT`.
    #[serde(rename = "en_TT")]
    EnTT,
    /// `en_TR`.
    #[serde(rename = "en_TR")]
    EnTR,
    /// `en_UG`.
    #[serde(rename = "en_UG")]
    EnUG,
    /// `en_AE`.
    #[serde(rename = "en_AE")]
    EnAE,
    /// `en_GB`.
    #[serde(rename = "en_GB")]
    EnGB,
    /// `en_US`.
    #[serde(rename = "en_US")]
    EnUS,
    /// `en_VU`.
    #[serde(rename = "en_VU")]
    EnVU,
    /// `et`.
    #[serde(rename = "et")]
    Et,
    /// `et_EE`.
    #[serde(rename = "et_EE")]
    EtEE,
    /// `fi`.
    #[serde(rename = "fi")]
    Fi,
    /// `fi_FI_EURO`.
    #[serde(rename = "fi_FI_EURO")]
    FiFIEURO,
    /// `fi_FI`.
    #[serde(rename = "fi_FI")]
    FiFI,
    /// `fr`.
    #[serde(rename = "fr")]
    Fr,
    /// `fr_BE`.
    #[serde(rename = "fr_BE")]
    FrBE,
    /// `fr_CA`.
    #[serde(rename = "fr_CA")]
    FrCA,
    /// `fr_KM`.
    #[serde(rename = "fr_KM")]
    FrKM,
    /// `fr_FR_EURO`.
    #[serde(rename = "fr_FR_EURO")]
    FrFREURO,
    /// `fr_FR`.
    #[serde(rename = "fr_FR")]
    FrFR,
    /// `fr_GN`.
    #[serde(rename = "fr_GN")]
    FrGN,
    /// `fr_HT`.
    #[serde(rename = "fr_HT")]
    FrHT,
    /// `fr_LU`.
    #[serde(rename = "fr_LU")]
    FrLU,
    /// `fr_MR`.
    #[serde(rename = "fr_MR")]
    FrMR,
    /// `fr_MC`.
    #[serde(rename = "fr_MC")]
    FrMC,
    /// `fr_MA`.
    #[serde(rename = "fr_MA")]
    FrMA,
    /// `fr_CH`.
    #[serde(rename = "fr_CH")]
    FrCH,
    /// `fr_WF`.
    #[serde(rename = "fr_WF")]
    FrWF,
    /// `ka`.
    #[serde(rename = "ka")]
    Ka,
    /// `ka_GE`.
    #[serde(rename = "ka_GE")]
    KaGE,
    /// `de`.
    #[serde(rename = "de")]
    De,
    /// `de_AT_EURO`.
    #[serde(rename = "de_AT_EURO")]
    DeATEURO,
    /// `de_AT`.
    #[serde(rename = "de_AT")]
    DeAT,
    /// `de_BE`.
    #[serde(rename = "de_BE")]
    DeBE,
    /// `de_DE_EURO`.
    #[serde(rename = "de_DE_EURO")]
    DeDEEURO,
    /// `de_DE`.
    #[serde(rename = "de_DE")]
    DeDE,
    /// `de_LI`.
    #[serde(rename = "de_LI")]
    DeLI,
    /// `de_LU_EURO`.
    #[serde(rename = "de_LU_EURO")]
    DeLUEURO,
    /// `de_LU`.
    #[serde(rename = "de_LU")]
    DeLU,
    /// `de_CH`.
    #[serde(rename = "de_CH")]
    DeCH,
    /// `el`.
    #[serde(rename = "el")]
    El,
    /// `el_CY`.
    #[serde(rename = "el_CY")]
    ElCY,
    /// `el_GR`.
    #[serde(rename = "el_GR")]
    ElGR,
    /// `gu`.
    #[serde(rename = "gu")]
    Gu,
    /// `gu_IN`.
    #[serde(rename = "gu_IN")]
    GuIN,
    /// `ht`.
    #[serde(rename = "ht")]
    Ht,
    /// `ht_HT`.
    #[serde(rename = "ht_HT")]
    HtHT,
    /// `ht_US`.
    #[serde(rename = "ht_US")]
    HtUS,
    /// `haw`.
    #[serde(rename = "haw")]
    Haw,
    /// `haw_US`.
    #[serde(rename = "haw_US")]
    HawUS,
    /// `iw`.
    #[serde(rename = "iw")]
    Iw,
    /// `iw_IL`.
    #[serde(rename = "iw_IL")]
    IwIL,
    /// `hi`.
    #[serde(rename = "hi")]
    Hi,
    /// `hi_IN`.
    #[serde(rename = "hi_IN")]
    HiIN,
    /// `hmn`.
    #[serde(rename = "hmn")]
    Hmn,
    /// `hmn_US`.
    #[serde(rename = "hmn_US")]
    HmnUS,
    /// `hu`.
    #[serde(rename = "hu")]
    Hu,
    /// `hu_HU`.
    #[serde(rename = "hu_HU")]
    HuHU,
    /// `is`.
    #[serde(rename = "is")]
    Is,
    /// `is_IS`.
    #[serde(rename = "is_IS")]
    IsIS,
    /// `in`.
    #[serde(rename = "in")]
    In,
    /// `in_ID`.
    #[serde(rename = "in_ID")]
    InID,
    /// `ga`.
    #[serde(rename = "ga")]
    Ga,
    /// `ga_IE`.
    #[serde(rename = "ga_IE")]
    GaIE,
    /// `it`.
    #[serde(rename = "it")]
    It,
    /// `it_IT`.
    #[serde(rename = "it_IT")]
    ItIT,
    /// `it_CH`.
    #[serde(rename = "it_CH")]
    ItCH,
    /// `ja`.
    #[serde(rename = "ja")]
    Ja,
    /// `ja_JP`.
    #[serde(rename = "ja_JP")]
    JaJP,
    /// `kl`.
    #[serde(rename = "kl")]
    Kl,
    /// `kl_GL`.
    #[serde(rename = "kl_GL")]
    KlGL,
    /// `kn`.
    #[serde(rename = "kn")]
    Kn,
    /// `kn_IN`.
    #[serde(rename = "kn_IN")]
    KnIN,
    /// `kk`.
    #[serde(rename = "kk")]
    Kk,
    /// `kk_KZ`.
    #[serde(rename = "kk_KZ")]
    KkKZ,
    /// `km`.
    #[serde(rename = "km")]
    Km,
    /// `km_KH`.
    #[serde(rename = "km_KH")]
    KmKH,
    /// `ko`.
    #[serde(rename = "ko")]
    Ko,
    /// `ko_KR`.
    #[serde(rename = "ko_KR")]
    KoKR,
    /// `ky_KG`.
    #[serde(rename = "ky_KG")]
    KyKG,
    /// `quc`.
    #[serde(rename = "quc")]
    Quc,
    /// `lo_LA`.
    #[serde(rename = "lo_LA")]
    LoLA,
    /// `lv`.
    #[serde(rename = "lv")]
    Lv,
    /// `lv_LV`.
    #[serde(rename = "lv_LV")]
    LvLV,
    /// `lt`.
    #[serde(rename = "lt")]
    Lt,
    /// `lt_LT`.
    #[serde(rename = "lt_LT")]
    LtLT,
    /// `lu_CD`.
    #[serde(rename = "lu_CD")]
    LuCD,
    /// `lb`.
    #[serde(rename = "lb")]
    Lb,
    /// `lb_LU`.
    #[serde(rename = "lb_LU")]
    LbLU,
    /// `mk`.
    #[serde(rename = "mk")]
    Mk,
    /// `mk_MK`.
    #[serde(rename = "mk_MK")]
    MkMK,
    /// `ms`.
    #[serde(rename = "ms")]
    Ms,
    /// `ms_BN`.
    #[serde(rename = "ms_BN")]
    MsBN,
    /// `ms_MY`.
    #[serde(rename = "ms_MY")]
    MsMY,
    /// `ml`.
    #[serde(rename = "ml")]
    Ml,
    /// `ml_IN`.
    #[serde(rename = "ml_IN")]
    MlIN,
    /// `mt`.
    #[serde(rename = "mt")]
    Mt,
    /// `mt_MT`.
    #[serde(rename = "mt_MT")]
    MtMT,
    /// `mr`.
    #[serde(rename = "mr")]
    Mr,
    /// `mr_IN`.
    #[serde(rename = "mr_IN")]
    MrIN,
    /// `sh_ME`.
    #[serde(rename = "sh_ME")]
    ShME,
    /// `ne_NP`.
    #[serde(rename = "ne_NP")]
    NeNP,
    /// `no`.
    #[serde(rename = "no")]
    No,
    /// `no_NO`.
    #[serde(rename = "no_NO")]
    NoNO,
    /// `ps_AF`.
    #[serde(rename = "ps_AF")]
    PsAF,
    /// `fa`.
    #[serde(rename = "fa")]
    Fa,
    /// `pl`.
    #[serde(rename = "pl")]
    Pl,
    /// `pl_PL`.
    #[serde(rename = "pl_PL")]
    PlPL,
    /// `pt`.
    #[serde(rename = "pt")]
    Pt,
    /// `pt_AO`.
    #[serde(rename = "pt_AO")]
    PtAO,
    /// `pt_BR`.
    #[serde(rename = "pt_BR")]
    PtBR,
    /// `pt_CV`.
    #[serde(rename = "pt_CV")]
    PtCV,
    /// `pt_MZ`.
    #[serde(rename = "pt_MZ")]
    PtMZ,
    /// `pt_PT`.
    #[serde(rename = "pt_PT")]
    PtPT,
    /// `pt_ST`.
    #[serde(rename = "pt_ST")]
    PtST,
    /// `pa`.
    #[serde(rename = "pa")]
    Pa,
    /// `pa_IN`.
    #[serde(rename = "pa_IN")]
    PaIN,
    /// `ro`.
    #[serde(rename = "ro")]
    Ro,
    /// `ro_MD`.
    #[serde(rename = "ro_MD")]
    RoMD,
    /// `ro_RO`.
    #[serde(rename = "ro_RO")]
    RoRO,
    /// `rm`.
    #[serde(rename = "rm")]
    Rm,
    /// `rm_CH`.
    #[serde(rename = "rm_CH")]
    RmCH,
    /// `rn_BI`.
    #[serde(rename = "rn_BI")]
    RnBI,
    /// `ru`.
    #[serde(rename = "ru")]
    Ru,
    /// `ru_AM`.
    #[serde(rename = "ru_AM")]
    RuAM,
    /// `ru_BY`.
    #[serde(rename = "ru_BY")]
    RuBY,
    /// `ru_KZ`.
    #[serde(rename = "ru_KZ")]
    RuKZ,
    /// `ru_KG`.
    #[serde(rename = "ru_KG")]
    RuKG,
    /// `ru_LT`.
    #[serde(rename = "ru_LT")]
    RuLT,
    /// `ru_MD`.
    #[serde(rename = "ru_MD")]
    RuMD,
    /// `ru_PL`.
    #[serde(rename = "ru_PL")]
    RuPL,
    /// `ru_RU`.
    #[serde(rename = "ru_RU")]
    RuRU,
    /// `ru_UA`.
    #[serde(rename = "ru_UA")]
    RuUA,
    /// `sm`.
    #[serde(rename = "sm")]
    Sm,
    /// `sm_WS`.
    #[serde(rename = "sm_WS")]
    SmWS,
    /// `sm_US`.
    #[serde(rename = "sm_US")]
    SmUS,
    /// `sr`.
    #[serde(rename = "sr")]
    Sr,
    /// `sr_BA`.
    #[serde(rename = "sr_BA")]
    SrBA,
    /// `sr_CS`.
    #[serde(rename = "sr_CS")]
    SrCS,
    /// `sh`.
    #[serde(rename = "sh")]
    Sh,
    /// `sh_BA`.
    #[serde(rename = "sh_BA")]
    ShBA,
    /// `sh_CS`.
    #[serde(rename = "sh_CS")]
    ShCS,
    /// `sr_RS`.
    #[serde(rename = "sr_RS")]
    SrRS,
    /// `sk`.
    #[serde(rename = "sk")]
    Sk,
    /// `sk_SK`.
    #[serde(rename = "sk_SK")]
    SkSK,
    /// `sl`.
    #[serde(rename = "sl")]
    Sl,
    /// `sl_SI`.
    #[serde(rename = "sl_SI")]
    SlSI,
    /// `so_DJ`.
    #[serde(rename = "so_DJ")]
    SoDJ,
    /// `so_SO`.
    #[serde(rename = "so_SO")]
    SoSO,
    /// `es`.
    #[serde(rename = "es")]
    Es,
    /// `es_AD`.
    #[serde(rename = "es_AD")]
    EsAD,
    /// `es_AR`.
    #[serde(rename = "es_AR")]
    EsAR,
    /// `es_BO`.
    #[serde(rename = "es_BO")]
    EsBO,
    /// `es_CL`.
    #[serde(rename = "es_CL")]
    EsCL,
    /// `es_CO`.
    #[serde(rename = "es_CO")]
    EsCO,
    /// `es_CR`.
    #[serde(rename = "es_CR")]
    EsCR,
    /// `es_DO`.
    #[serde(rename = "es_DO")]
    EsDO,
    /// `es_EC`.
    #[serde(rename = "es_EC")]
    EsEC,
    /// `es_SV`.
    #[serde(rename = "es_SV")]
    EsSV,
    /// `es_GT`.
    #[serde(rename = "es_GT")]
    EsGT,
    /// `es_HN`.
    #[serde(rename = "es_HN")]
    EsHN,
    /// `es_MX`.
    #[serde(rename = "es_MX")]
    EsMX,
    /// `es_NI`.
    #[serde(rename = "es_NI")]
    EsNI,
    /// `es_PA`.
    #[serde(rename = "es_PA")]
    EsPA,
    /// `es_PY`.
    #[serde(rename = "es_PY")]
    EsPY,
    /// `es_PE`.
    #[serde(rename = "es_PE")]
    EsPE,
    /// `es_PR`.
    #[serde(rename = "es_PR")]
    EsPR,
    /// `es_ES_EURO`.
    #[serde(rename = "es_ES_EURO")]
    EsESEURO,
    /// `es_ES`.
    #[serde(rename = "es_ES")]
    EsES,
    /// `es_US`.
    #[serde(rename = "es_US")]
    EsUS,
    /// `es_UY`.
    #[serde(rename = "es_UY")]
    EsUY,
    /// `es_VE`.
    #[serde(rename = "es_VE")]
    EsVE,
    /// `sw`.
    #[serde(rename = "sw")]
    Sw,
    /// `sw_KE`.
    #[serde(rename = "sw_KE")]
    SwKE,
    /// `sv`.
    #[serde(rename = "sv")]
    Sv,
    /// `sv_FI`.
    #[serde(rename = "sv_FI")]
    SvFI,
    /// `sv_SE`.
    #[serde(rename = "sv_SE")]
    SvSE,
    /// `tl`.
    #[serde(rename = "tl")]
    Tl,
    /// `tl_PH`.
    #[serde(rename = "tl_PH")]
    TlPH,
    /// `tg_TJ`.
    #[serde(rename = "tg_TJ")]
    TgTJ,
    /// `ta`.
    #[serde(rename = "ta")]
    Ta,
    /// `ta_IN`.
    #[serde(rename = "ta_IN")]
    TaIN,
    /// `ta_LK`.
    #[serde(rename = "ta_LK")]
    TaLK,
    /// `te`.
    #[serde(rename = "te")]
    Te,
    /// `te_IN`.
    #[serde(rename = "te_IN")]
    TeIN,
    /// `mi`.
    #[serde(rename = "mi")]
    Mi,
    /// `mi_NZ`.
    #[serde(rename = "mi_NZ")]
    MiNZ,
    /// `th`.
    #[serde(rename = "th")]
    Th,
    /// `th_TH`.
    #[serde(rename = "th_TH")]
    ThTH,
    /// `ti_ET`.
    #[serde(rename = "ti_ET")]
    TiET,
    /// `tr`.
    #[serde(rename = "tr")]
    Tr,
    /// `tr_TR`.
    #[serde(rename = "tr_TR")]
    TrTR,
    /// `uk`.
    #[serde(rename = "uk")]
    Uk,
    /// `uk_UA`.
    #[serde(rename = "uk_UA")]
    UkUA,
    /// `ur`.
    #[serde(rename = "ur")]
    Ur,
    /// `ur_PK`.
    #[serde(rename = "ur_PK")]
    UrPK,
    /// `uz_LATN_UZ`.
    #[serde(rename = "uz_LATN_UZ")]
    UzLATNUZ,
    /// `vi`.
    #[serde(rename = "vi")]
    Vi,
    /// `vi_VN`.
    #[serde(rename = "vi_VN")]
    ViVN,
    /// `cy`.
    #[serde(rename = "cy")]
    Cy,
    /// `cy_GB`.
    #[serde(rename = "cy_GB")]
    CyGB,
    /// `xh`.
    #[serde(rename = "xh")]
    Xh,
    /// `xh_ZA`.
    #[serde(rename = "xh_ZA")]
    XhZA,
    /// `ji`.
    #[serde(rename = "ji")]
    Ji,
    /// `ji_US`.
    #[serde(rename = "ji_US")]
    JiUS,
    /// `yo_BJ`.
    #[serde(rename = "yo_BJ")]
    YoBJ,
    /// `zu`.
    #[serde(rename = "zu")]
    Zu,
    /// `zu_ZA`.
    #[serde(rename = "zu_ZA")]
    ZuZA,
}

impl ListedValue for OrganizationDefaultLocaleSidKeyValue {
    const LISTED: &'static [Self] = &[
        Self::Af,
        Self::AfZA,
        Self::Sq,
        Self::SqAL,
        Self::Am,
        Self::AmET,
        Self::Ar,
        Self::ArDZ,
        Self::ArBH,
        Self::ArEG,
        Self::ArIQ,
        Self::ArJO,
        Self::ArKW,
        Self::ArLB,
        Self::ArLY,
        Self::ArMA,
        Self::ArOM,
        Self::ArQA,
        Self::ArSA,
        Self::ArSD,
        Self::ArTN,
        Self::ArAE,
        Self::ArYE,
        Self::Hy,
        Self::HyAM,
        Self::AzAZ,
        Self::Bn,
        Self::BnBD,
        Self::BnIN,
        Self::Eu,
        Self::EuES,
        Self::BeBY,
        Self::Bs,
        Self::BsBA,
        Self::Bg,
        Self::BgBG,
        Self::My,
        Self::MyMM,
        Self::Cac,
        Self::Cak,
        Self::Ca,
        Self::CaESEURO,
        Self::CaES,
        Self::Zh,
        Self::ZhCNPINYIN,
        Self::ZhCNSTROKE,
        Self::ZhCN,
        Self::ZhHKSTROKE,
        Self::ZhHK,
        Self::ZhMO,
        Self::ZhMY,
        Self::ZhSG,
        Self::ZhTWSTROKE,
        Self::ZhTW,
        Self::Hr,
        Self::HrHR,
        Self::Cs,
        Self::CsCZ,
        Self::Da,
        Self::DaDK,
        Self::Nl,
        Self::NlAW,
        Self::NlBE,
        Self::NlNL,
        Self::NlSR,
        Self::DzBT,
        Self::EnAL,
        Self::EnAD,
        Self::EnAG,
        Self::EnAU,
        Self::EnAT,
        Self::EnBS,
        Self::EnBB,
        Self::EnBE,
        Self::EnBZ,
        Self::EnBM,
        Self::EnBA,
        Self::EnBW,
        Self::EnBR,
        Self::EnBG,
        Self::EnCM,
        Self::EnCA,
        Self::EnKY,
        Self::EnHR,
        Self::EnCY,
        Self::EnCZ,
        Self::EnDK,
        Self::EnDM,
        Self::EnER,
        Self::EnEE,
        Self::EnSZ,
        Self::EnFK,
        Self::EnFJ,
        Self::EnFI,
        Self::EnFR,
        Self::EnGM,
        Self::EnDE,
        Self::EnGH,
        Self::EnGI,
        Self::EnGR,
        Self::EnGD,
        Self::EnGY,
        Self::EnHK,
        Self::EnHU,
        Self::EnIS,
        Self::EnIN,
        Self::EnID,
        Self::EnIEEURO,
        Self::EnIE,
        Self::EnIL,
        Self::EnIT,
        Self::EnJM,
        Self::EnJP,
        Self::EnKE,
        Self::EnLV,
        Self::EnLR,
        Self::EnLI,
        Self::EnLT,
        Self::EnLU,
        Self::EnMG,
        Self::EnMW,
        Self::EnMY,
        Self::EnMT,
        Self::EnMU,
        Self::EnMX,
        Self::EnMC,
        Self::EnME,
        Self::EnNA,
        Self::EnNL,
        Self::EnNZ,
        Self::EnNG,
        Self::EnMK,
        Self::EnNO,
        Self::EnPK,
        Self::EnPG,
        Self::EnPH,
        Self::EnPL,
        Self::EnPT,
        Self::EnRO,
        Self::EnRW,
        Self::EnWS,
        Self::EnSA,
        Self::EnRS,
        Self::EnSC,
        Self::EnSL,
        Self::EnSG,
        Self::EnSX,
        Self::EnSK,
        Self::EnSI,
        Self::EnSB,
        Self::EnZA,
        Self::EnKR,
        Self::EnES,
        Self::EnSH,
        Self::EnKN,
        Self::EnLC,
        Self::EnVC,
        Self::EnSE,
        Self::EnCH,
        Self::EnTW,
        Self::EnTZ,
        Self::EnTH,
        Self::EnTO,
        Self::EnTT,
        Self::EnTR,
        Self::EnUG,
        Self::EnAE,
        Self::EnGB,
        Self::EnUS,
        Self::EnVU,
        Self::Et,
        Self::EtEE,
        Self::Fi,
        Self::FiFIEURO,
        Self::FiFI,
        Self::Fr,
        Self::FrBE,
        Self::FrCA,
        Self::FrKM,
        Self::FrFREURO,
        Self::FrFR,
        Self::FrGN,
        Self::FrHT,
        Self::FrLU,
        Self::FrMR,
        Self::FrMC,
        Self::FrMA,
        Self::FrCH,
        Self::FrWF,
        Self::Ka,
        Self::KaGE,
        Self::De,
        Self::DeATEURO,
        Self::DeAT,
        Self::DeBE,
        Self::DeDEEURO,
        Self::DeDE,
        Self::DeLI,
        Self::DeLUEURO,
        Self::DeLU,
        Self::DeCH,
        Self::El,
        Self::ElCY,
        Self::ElGR,
        Self::Gu,
        Self::GuIN,
        Self::Ht,
        Self::HtHT,
        Self::HtUS,
        Self::Haw,
        Self::HawUS,
        Self::Iw,
        Self::IwIL,
        Self::Hi,
        Self::HiIN,
        Self::Hmn,
        Self::HmnUS,
        Self::Hu,
        Self::HuHU,
        Self::Is,
        Self::IsIS,
        Self::In,
        Self::InID,
        Self::Ga,
        Self::GaIE,
        Self::It,
        Self::ItIT,
        Self::ItCH,
        Self::Ja,
        Self::JaJP,
        Self::Kl,
        Self::KlGL,
        Self::Kn,
        Self::KnIN,
        Self::Kk,
        Self::KkKZ,
        Self::Km,
        Self::KmKH,
        Self::Ko,
        Self::KoKR,
        Self::KyKG,
        Self::Quc,
        Self::LoLA,
        Self::Lv,
        Self::LvLV,
        Self::Lt,
        Self::LtLT,
        Self::LuCD,
        Self::Lb,
        Self::LbLU,
        Self::Mk,
        Self::MkMK,
        Self::Ms,
        Self::MsBN,
        Self::MsMY,
        Self::Ml,
        Self::MlIN,
        Self::Mt,
        Self::MtMT,
        Self::Mr,
        Self::MrIN,
        Self::ShME,
        Self::NeNP,
        Self::No,
        Self::NoNO,
        Self::PsAF,
        Self::Fa,
        Self::Pl,
        Self::PlPL,
        Self::Pt,
        Self::PtAO,
        Self::PtBR,
        Self::PtCV,
        Self::PtMZ,
        Self::PtPT,
        Self::PtST,
        Self::Pa,
        Self::PaIN,
        Self::Ro,
        Self::RoMD,
        Self::RoRO,
        Self::Rm,
        Self::RmCH,
        Self::RnBI,
        Self::Ru,
        Self::RuAM,
        Self::RuBY,
        Self::RuKZ,
        Self::RuKG,
        Self::RuLT,
        Self::RuMD,
        Self::RuPL,
        Self::RuRU,
        Self::RuUA,
        Self::Sm,
        Self::SmWS,
        Self::SmUS,
        Self::Sr,
        Self::SrBA,
        Self::SrCS,
        Self::Sh,
        Self::ShBA,
        Self::ShCS,
        Self::SrRS,
        Self::Sk,
        Self::SkSK,
        Self::Sl,
        Self::SlSI,
        Self::SoDJ,
        Self::SoSO,
        Self::Es,
        Self::EsAD,
        Self::EsAR,
        Self::EsBO,
        Self::EsCL,
        Self::EsCO,
        Self::EsCR,
        Self::EsDO,
        Self::EsEC,
        Self::EsSV,
        Self::EsGT,
        Self::EsHN,
        Self::EsMX,
        Self::EsNI,
        Self::EsPA,
        Self::EsPY,
        Self::EsPE,
        Self::EsPR,
        Self::EsESEURO,
        Self::EsES,
        Self::EsUS,
        Self::EsUY,
        Self::EsVE,
        Self::Sw,
        Self::SwKE,
        Self::Sv,
        Self::SvFI,
        Self::SvSE,
        Self::Tl,
        Self::TlPH,
        Self::TgTJ,
        Self::Ta,
        Self::TaIN,
        Self::TaLK,
        Self::Te,
        Self::TeIN,
        Self::Mi,
        Self::MiNZ,
        Self::Th,
        Self::ThTH,
        Self::TiET,
        Self::Tr,
        Self::TrTR,
        Self::Uk,
        Self::UkUA,
        Self::Ur,
        Self::UrPK,
        Self::UzLATNUZ,
        Self::Vi,
        Self::ViVN,
        Self::Cy,
        Self::CyGB,
        Self::Xh,
        Self::XhZA,
        Self::Ji,
        Self::JiUS,
        Self::YoBJ,
        Self::Zu,
        Self::ZuZA,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Af => "af",
            Self::AfZA => "af_ZA",
            Self::Sq => "sq",
            Self::SqAL => "sq_AL",
            Self::Am => "am",
            Self::AmET => "am_ET",
            Self::Ar => "ar",
            Self::ArDZ => "ar_DZ",
            Self::ArBH => "ar_BH",
            Self::ArEG => "ar_EG",
            Self::ArIQ => "ar_IQ",
            Self::ArJO => "ar_JO",
            Self::ArKW => "ar_KW",
            Self::ArLB => "ar_LB",
            Self::ArLY => "ar_LY",
            Self::ArMA => "ar_MA",
            Self::ArOM => "ar_OM",
            Self::ArQA => "ar_QA",
            Self::ArSA => "ar_SA",
            Self::ArSD => "ar_SD",
            Self::ArTN => "ar_TN",
            Self::ArAE => "ar_AE",
            Self::ArYE => "ar_YE",
            Self::Hy => "hy",
            Self::HyAM => "hy_AM",
            Self::AzAZ => "az_AZ",
            Self::Bn => "bn",
            Self::BnBD => "bn_BD",
            Self::BnIN => "bn_IN",
            Self::Eu => "eu",
            Self::EuES => "eu_ES",
            Self::BeBY => "be_BY",
            Self::Bs => "bs",
            Self::BsBA => "bs_BA",
            Self::Bg => "bg",
            Self::BgBG => "bg_BG",
            Self::My => "my",
            Self::MyMM => "my_MM",
            Self::Cac => "cac",
            Self::Cak => "cak",
            Self::Ca => "ca",
            Self::CaESEURO => "ca_ES_EURO",
            Self::CaES => "ca_ES",
            Self::Zh => "zh",
            Self::ZhCNPINYIN => "zh_CN_PINYIN",
            Self::ZhCNSTROKE => "zh_CN_STROKE",
            Self::ZhCN => "zh_CN",
            Self::ZhHKSTROKE => "zh_HK_STROKE",
            Self::ZhHK => "zh_HK",
            Self::ZhMO => "zh_MO",
            Self::ZhMY => "zh_MY",
            Self::ZhSG => "zh_SG",
            Self::ZhTWSTROKE => "zh_TW_STROKE",
            Self::ZhTW => "zh_TW",
            Self::Hr => "hr",
            Self::HrHR => "hr_HR",
            Self::Cs => "cs",
            Self::CsCZ => "cs_CZ",
            Self::Da => "da",
            Self::DaDK => "da_DK",
            Self::Nl => "nl",
            Self::NlAW => "nl_AW",
            Self::NlBE => "nl_BE",
            Self::NlNL => "nl_NL",
            Self::NlSR => "nl_SR",
            Self::DzBT => "dz_BT",
            Self::EnAL => "en_AL",
            Self::EnAD => "en_AD",
            Self::EnAG => "en_AG",
            Self::EnAU => "en_AU",
            Self::EnAT => "en_AT",
            Self::EnBS => "en_BS",
            Self::EnBB => "en_BB",
            Self::EnBE => "en_BE",
            Self::EnBZ => "en_BZ",
            Self::EnBM => "en_BM",
            Self::EnBA => "en_BA",
            Self::EnBW => "en_BW",
            Self::EnBR => "en_BR",
            Self::EnBG => "en_BG",
            Self::EnCM => "en_CM",
            Self::EnCA => "en_CA",
            Self::EnKY => "en_KY",
            Self::EnHR => "en_HR",
            Self::EnCY => "en_CY",
            Self::EnCZ => "en_CZ",
            Self::EnDK => "en_DK",
            Self::EnDM => "en_DM",
            Self::EnER => "en_ER",
            Self::EnEE => "en_EE",
            Self::EnSZ => "en_SZ",
            Self::EnFK => "en_FK",
            Self::EnFJ => "en_FJ",
            Self::EnFI => "en_FI",
            Self::EnFR => "en_FR",
            Self::EnGM => "en_GM",
            Self::EnDE => "en_DE",
            Self::EnGH => "en_GH",
            Self::EnGI => "en_GI",
            Self::EnGR => "en_GR",
            Self::EnGD => "en_GD",
            Self::EnGY => "en_GY",
            Self::EnHK => "en_HK",
            Self::EnHU => "en_HU",
            Self::EnIS => "en_IS",
            Self::EnIN => "en_IN",
            Self::EnID => "en_ID",
            Self::EnIEEURO => "en_IE_EURO",
            Self::EnIE => "en_IE",
            Self::EnIL => "en_IL",
            Self::EnIT => "en_IT",
            Self::EnJM => "en_JM",
            Self::EnJP => "en_JP",
            Self::EnKE => "en_KE",
            Self::EnLV => "en_LV",
            Self::EnLR => "en_LR",
            Self::EnLI => "en_LI",
            Self::EnLT => "en_LT",
            Self::EnLU => "en_LU",
            Self::EnMG => "en_MG",
            Self::EnMW => "en_MW",
            Self::EnMY => "en_MY",
            Self::EnMT => "en_MT",
            Self::EnMU => "en_MU",
            Self::EnMX => "en_MX",
            Self::EnMC => "en_MC",
            Self::EnME => "en_ME",
            Self::EnNA => "en_NA",
            Self::EnNL => "en_NL",
            Self::EnNZ => "en_NZ",
            Self::EnNG => "en_NG",
            Self::EnMK => "en_MK",
            Self::EnNO => "en_NO",
            Self::EnPK => "en_PK",
            Self::EnPG => "en_PG",
            Self::EnPH => "en_PH",
            Self::EnPL => "en_PL",
            Self::EnPT => "en_PT",
            Self::EnRO => "en_RO",
            Self::EnRW => "en_RW",
            Self::EnWS => "en_WS",
            Self::EnSA => "en_SA",
            Self::EnRS => "en_RS",
            Self::EnSC => "en_SC",
            Self::EnSL => "en_SL",
            Self::EnSG => "en_SG",
            Self::EnSX => "en_SX",
            Self::EnSK => "en_SK",
            Self::EnSI => "en_SI",
            Self::EnSB => "en_SB",
            Self::EnZA => "en_ZA",
            Self::EnKR => "en_KR",
            Self::EnES => "en_ES",
            Self::EnSH => "en_SH",
            Self::EnKN => "en_KN",
            Self::EnLC => "en_LC",
            Self::EnVC => "en_VC",
            Self::EnSE => "en_SE",
            Self::EnCH => "en_CH",
            Self::EnTW => "en_TW",
            Self::EnTZ => "en_TZ",
            Self::EnTH => "en_TH",
            Self::EnTO => "en_TO",
            Self::EnTT => "en_TT",
            Self::EnTR => "en_TR",
            Self::EnUG => "en_UG",
            Self::EnAE => "en_AE",
            Self::EnGB => "en_GB",
            Self::EnUS => "en_US",
            Self::EnVU => "en_VU",
            Self::Et => "et",
            Self::EtEE => "et_EE",
            Self::Fi => "fi",
            Self::FiFIEURO => "fi_FI_EURO",
            Self::FiFI => "fi_FI",
            Self::Fr => "fr",
            Self::FrBE => "fr_BE",
            Self::FrCA => "fr_CA",
            Self::FrKM => "fr_KM",
            Self::FrFREURO => "fr_FR_EURO",
            Self::FrFR => "fr_FR",
            Self::FrGN => "fr_GN",
            Self::FrHT => "fr_HT",
            Self::FrLU => "fr_LU",
            Self::FrMR => "fr_MR",
            Self::FrMC => "fr_MC",
            Self::FrMA => "fr_MA",
            Self::FrCH => "fr_CH",
            Self::FrWF => "fr_WF",
            Self::Ka => "ka",
            Self::KaGE => "ka_GE",
            Self::De => "de",
            Self::DeATEURO => "de_AT_EURO",
            Self::DeAT => "de_AT",
            Self::DeBE => "de_BE",
            Self::DeDEEURO => "de_DE_EURO",
            Self::DeDE => "de_DE",
            Self::DeLI => "de_LI",
            Self::DeLUEURO => "de_LU_EURO",
            Self::DeLU => "de_LU",
            Self::DeCH => "de_CH",
            Self::El => "el",
            Self::ElCY => "el_CY",
            Self::ElGR => "el_GR",
            Self::Gu => "gu",
            Self::GuIN => "gu_IN",
            Self::Ht => "ht",
            Self::HtHT => "ht_HT",
            Self::HtUS => "ht_US",
            Self::Haw => "haw",
            Self::HawUS => "haw_US",
            Self::Iw => "iw",
            Self::IwIL => "iw_IL",
            Self::Hi => "hi",
            Self::HiIN => "hi_IN",
            Self::Hmn => "hmn",
            Self::HmnUS => "hmn_US",
            Self::Hu => "hu",
            Self::HuHU => "hu_HU",
            Self::Is => "is",
            Self::IsIS => "is_IS",
            Self::In => "in",
            Self::InID => "in_ID",
            Self::Ga => "ga",
            Self::GaIE => "ga_IE",
            Self::It => "it",
            Self::ItIT => "it_IT",
            Self::ItCH => "it_CH",
            Self::Ja => "ja",
            Self::JaJP => "ja_JP",
            Self::Kl => "kl",
            Self::KlGL => "kl_GL",
            Self::Kn => "kn",
            Self::KnIN => "kn_IN",
            Self::Kk => "kk",
            Self::KkKZ => "kk_KZ",
            Self::Km => "km",
            Self::KmKH => "km_KH",
            Self::Ko => "ko",
            Self::KoKR => "ko_KR",
            Self::KyKG => "ky_KG",
            Self::Quc => "quc",
            Self::LoLA => "lo_LA",
            Self::Lv => "lv",
            Self::LvLV => "lv_LV",
            Self::Lt => "lt",
            Self::LtLT => "lt_LT",
            Self::LuCD => "lu_CD",
            Self::Lb => "lb",
            Self::LbLU => "lb_LU",
            Self::Mk => "mk",
            Self::MkMK => "mk_MK",
            Self::Ms => "ms",
            Self::MsBN => "ms_BN",
            Self::MsMY => "ms_MY",
            Self::Ml => "ml",
            Self::MlIN => "ml_IN",
            Self::Mt => "mt",
            Self::MtMT => "mt_MT",
            Self::Mr => "mr",
            Self::MrIN => "mr_IN",
            Self::ShME => "sh_ME",
            Self::NeNP => "ne_NP",
            Self::No => "no",
            Self::NoNO => "no_NO",
            Self::PsAF => "ps_AF",
            Self::Fa => "fa",
            Self::Pl => "pl",
            Self::PlPL => "pl_PL",
            Self::Pt => "pt",
            Self::PtAO => "pt_AO",
            Self::PtBR => "pt_BR",
            Self::PtCV => "pt_CV",
            Self::PtMZ => "pt_MZ",
            Self::PtPT => "pt_PT",
            Self::PtST => "pt_ST",
            Self::Pa => "pa",
            Self::PaIN => "pa_IN",
            Self::Ro => "ro",
            Self::RoMD => "ro_MD",
            Self::RoRO => "ro_RO",
            Self::Rm => "rm",
            Self::RmCH => "rm_CH",
            Self::RnBI => "rn_BI",
            Self::Ru => "ru",
            Self::RuAM => "ru_AM",
            Self::RuBY => "ru_BY",
            Self::RuKZ => "ru_KZ",
            Self::RuKG => "ru_KG",
            Self::RuLT => "ru_LT",
            Self::RuMD => "ru_MD",
            Self::RuPL => "ru_PL",
            Self::RuRU => "ru_RU",
            Self::RuUA => "ru_UA",
            Self::Sm => "sm",
            Self::SmWS => "sm_WS",
            Self::SmUS => "sm_US",
            Self::Sr => "sr",
            Self::SrBA => "sr_BA",
            Self::SrCS => "sr_CS",
            Self::Sh => "sh",
            Self::ShBA => "sh_BA",
            Self::ShCS => "sh_CS",
            Self::SrRS => "sr_RS",
            Self::Sk => "sk",
            Self::SkSK => "sk_SK",
            Self::Sl => "sl",
            Self::SlSI => "sl_SI",
            Self::SoDJ => "so_DJ",
            Self::SoSO => "so_SO",
            Self::Es => "es",
            Self::EsAD => "es_AD",
            Self::EsAR => "es_AR",
            Self::EsBO => "es_BO",
            Self::EsCL => "es_CL",
            Self::EsCO => "es_CO",
            Self::EsCR => "es_CR",
            Self::EsDO => "es_DO",
            Self::EsEC => "es_EC",
            Self::EsSV => "es_SV",
            Self::EsGT => "es_GT",
            Self::EsHN => "es_HN",
            Self::EsMX => "es_MX",
            Self::EsNI => "es_NI",
            Self::EsPA => "es_PA",
            Self::EsPY => "es_PY",
            Self::EsPE => "es_PE",
            Self::EsPR => "es_PR",
            Self::EsESEURO => "es_ES_EURO",
            Self::EsES => "es_ES",
            Self::EsUS => "es_US",
            Self::EsUY => "es_UY",
            Self::EsVE => "es_VE",
            Self::Sw => "sw",
            Self::SwKE => "sw_KE",
            Self::Sv => "sv",
            Self::SvFI => "sv_FI",
            Self::SvSE => "sv_SE",
            Self::Tl => "tl",
            Self::TlPH => "tl_PH",
            Self::TgTJ => "tg_TJ",
            Self::Ta => "ta",
            Self::TaIN => "ta_IN",
            Self::TaLK => "ta_LK",
            Self::Te => "te",
            Self::TeIN => "te_IN",
            Self::Mi => "mi",
            Self::MiNZ => "mi_NZ",
            Self::Th => "th",
            Self::ThTH => "th_TH",
            Self::TiET => "ti_ET",
            Self::Tr => "tr",
            Self::TrTR => "tr_TR",
            Self::Uk => "uk",
            Self::UkUA => "uk_UA",
            Self::Ur => "ur",
            Self::UrPK => "ur_PK",
            Self::UzLATNUZ => "uz_LATN_UZ",
            Self::Vi => "vi",
            Self::ViVN => "vi_VN",
            Self::Cy => "cy",
            Self::CyGB => "cy_GB",
            Self::Xh => "xh",
            Self::XhZA => "xh_ZA",
            Self::Ji => "ji",
            Self::JiUS => "ji_US",
            Self::YoBJ => "yo_BJ",
            Self::Zu => "zu",
            Self::ZuZA => "zu_ZA",
        }
    }
}

/// A value of `Organization.TimeZoneSidKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationTimeZoneSidKeyValue {
    /// `Pacific/Kiritimati`.
    #[serde(rename = "Pacific/Kiritimati")]
    PacificKiritimati,
    /// `Pacific/Chatham`.
    #[serde(rename = "Pacific/Chatham")]
    PacificChatham,
    /// `Antarctica/McMurdo`.
    #[serde(rename = "Antarctica/McMurdo")]
    AntarcticaMcMurdo,
    /// `Pacific/Apia`.
    #[serde(rename = "Pacific/Apia")]
    PacificApia,
    /// `Pacific/Auckland`.
    #[serde(rename = "Pacific/Auckland")]
    PacificAuckland,
    /// `Pacific/Fakaofo`.
    #[serde(rename = "Pacific/Fakaofo")]
    PacificFakaofo,
    /// `Pacific/Kanton`.
    #[serde(rename = "Pacific/Kanton")]
    PacificKanton,
    /// `Pacific/Tongatapu`.
    #[serde(rename = "Pacific/Tongatapu")]
    PacificTongatapu,
    /// `Asia/Anadyr`.
    #[serde(rename = "Asia/Anadyr")]
    AsiaAnadyr,
    /// `Asia/Kamchatka`.
    #[serde(rename = "Asia/Kamchatka")]
    AsiaKamchatka,
    /// `Pacific/Fiji`.
    #[serde(rename = "Pacific/Fiji")]
    PacificFiji,
    /// `Pacific/Funafuti`.
    #[serde(rename = "Pacific/Funafuti")]
    PacificFunafuti,
    /// `Pacific/Kwajalein`.
    #[serde(rename = "Pacific/Kwajalein")]
    PacificKwajalein,
    /// `Pacific/Majuro`.
    #[serde(rename = "Pacific/Majuro")]
    PacificMajuro,
    /// `Pacific/Nauru`.
    #[serde(rename = "Pacific/Nauru")]
    PacificNauru,
    /// `Pacific/Norfolk`.
    #[serde(rename = "Pacific/Norfolk")]
    PacificNorfolk,
    /// `Pacific/Tarawa`.
    #[serde(rename = "Pacific/Tarawa")]
    PacificTarawa,
    /// `Pacific/Wake`.
    #[serde(rename = "Pacific/Wake")]
    PacificWake,
    /// `Pacific/Wallis`.
    #[serde(rename = "Pacific/Wallis")]
    PacificWallis,
    /// `Antarctica/Macquarie`.
    #[serde(rename = "Antarctica/Macquarie")]
    AntarcticaMacquarie,
    /// `Asia/Magadan`.
    #[serde(rename = "Asia/Magadan")]
    AsiaMagadan,
    /// `Asia/Sakhalin`.
    #[serde(rename = "Asia/Sakhalin")]
    AsiaSakhalin,
    /// `Asia/Srednekolymsk`.
    #[serde(rename = "Asia/Srednekolymsk")]
    AsiaSrednekolymsk,
    /// `Australia/Currie`.
    #[serde(rename = "Australia/Currie")]
    AustraliaCurrie,
    /// `Australia/Hobart`.
    #[serde(rename = "Australia/Hobart")]
    AustraliaHobart,
    /// `Australia/Lord_Howe`.
    #[serde(rename = "Australia/Lord_Howe")]
    AustraliaLordHowe,
    /// `Australia/Melbourne`.
    #[serde(rename = "Australia/Melbourne")]
    AustraliaMelbourne,
    /// `Australia/Sydney`.
    #[serde(rename = "Australia/Sydney")]
    AustraliaSydney,
    /// `Pacific/Bougainville`.
    #[serde(rename = "Pacific/Bougainville")]
    PacificBougainville,
    /// `Pacific/Efate`.
    #[serde(rename = "Pacific/Efate")]
    PacificEfate,
    /// `Pacific/Guadalcanal`.
    #[serde(rename = "Pacific/Guadalcanal")]
    PacificGuadalcanal,
    /// `Pacific/Kosrae`.
    #[serde(rename = "Pacific/Kosrae")]
    PacificKosrae,
    /// `Pacific/Noumea`.
    #[serde(rename = "Pacific/Noumea")]
    PacificNoumea,
    /// `Pacific/Pohnpei`.
    #[serde(rename = "Pacific/Pohnpei")]
    PacificPohnpei,
    /// `Australia/Adelaide`.
    #[serde(rename = "Australia/Adelaide")]
    AustraliaAdelaide,
    /// `Australia/Broken_Hill`.
    #[serde(rename = "Australia/Broken_Hill")]
    AustraliaBrokenHill,
    /// `Antarctica/DumontDUrville`.
    #[serde(rename = "Antarctica/DumontDUrville")]
    AntarcticaDumontDUrville,
    /// `Asia/Ust-Nera`.
    #[serde(rename = "Asia/Ust-Nera")]
    AsiaUstNera,
    /// `Asia/Vladivostok`.
    #[serde(rename = "Asia/Vladivostok")]
    AsiaVladivostok,
    /// `Australia/Brisbane`.
    #[serde(rename = "Australia/Brisbane")]
    AustraliaBrisbane,
    /// `Australia/Lindeman`.
    #[serde(rename = "Australia/Lindeman")]
    AustraliaLindeman,
    /// `Pacific/Guam`.
    #[serde(rename = "Pacific/Guam")]
    PacificGuam,
    /// `Pacific/Port_Moresby`.
    #[serde(rename = "Pacific/Port_Moresby")]
    PacificPortMoresby,
    /// `Pacific/Saipan`.
    #[serde(rename = "Pacific/Saipan")]
    PacificSaipan,
    /// `Pacific/Truk`.
    #[serde(rename = "Pacific/Truk")]
    PacificTruk,
    /// `Australia/Darwin`.
    #[serde(rename = "Australia/Darwin")]
    AustraliaDarwin,
    /// `Asia/Chita`.
    #[serde(rename = "Asia/Chita")]
    AsiaChita,
    /// `Asia/Dili`.
    #[serde(rename = "Asia/Dili")]
    AsiaDili,
    /// `Asia/Jayapura`.
    #[serde(rename = "Asia/Jayapura")]
    AsiaJayapura,
    /// `Asia/Khandyga`.
    #[serde(rename = "Asia/Khandyga")]
    AsiaKhandyga,
    /// `Asia/Seoul`.
    #[serde(rename = "Asia/Seoul")]
    AsiaSeoul,
    /// `Asia/Tokyo`.
    #[serde(rename = "Asia/Tokyo")]
    AsiaTokyo,
    /// `Asia/Yakutsk`.
    #[serde(rename = "Asia/Yakutsk")]
    AsiaYakutsk,
    /// `Pacific/Palau`.
    #[serde(rename = "Pacific/Palau")]
    PacificPalau,
    /// `Australia/Eucla`.
    #[serde(rename = "Australia/Eucla")]
    AustraliaEucla,
    /// `Antarctica/Casey`.
    #[serde(rename = "Antarctica/Casey")]
    AntarcticaCasey,
    /// `Asia/Brunei`.
    #[serde(rename = "Asia/Brunei")]
    AsiaBrunei,
    /// `Asia/Choibalsan`.
    #[serde(rename = "Asia/Choibalsan")]
    AsiaChoibalsan,
    /// `Asia/Hong_Kong`.
    #[serde(rename = "Asia/Hong_Kong")]
    AsiaHongKong,
    /// `Asia/Irkutsk`.
    #[serde(rename = "Asia/Irkutsk")]
    AsiaIrkutsk,
    /// `Asia/Kuala_Lumpur`.
    #[serde(rename = "Asia/Kuala_Lumpur")]
    AsiaKualaLumpur,
    /// `Asia/Kuching`.
    #[serde(rename = "Asia/Kuching")]
    AsiaKuching,
    /// `Asia/Macau`.
    #[serde(rename = "Asia/Macau")]
    AsiaMacau,
    /// `Asia/Makassar`.
    #[serde(rename = "Asia/Makassar")]
    AsiaMakassar,
    /// `Asia/Manila`.
    #[serde(rename = "Asia/Manila")]
    AsiaManila,
    /// `Asia/Shanghai`.
    #[serde(rename = "Asia/Shanghai")]
    AsiaShanghai,
    /// `Asia/Singapore`.
    #[serde(rename = "Asia/Singapore")]
    AsiaSingapore,
    /// `Asia/Taipei`.
    #[serde(rename = "Asia/Taipei")]
    AsiaTaipei,
    /// `Asia/Ulaanbaatar`.
    #[serde(rename = "Asia/Ulaanbaatar")]
    AsiaUlaanbaatar,
    /// `Australia/Perth`.
    #[serde(rename = "Australia/Perth")]
    AustraliaPerth,
    /// `Antarctica/Davis`.
    #[serde(rename = "Antarctica/Davis")]
    AntarcticaDavis,
    /// `Asia/Bangkok`.
    #[serde(rename = "Asia/Bangkok")]
    AsiaBangkok,
    /// `Asia/Barnaul`.
    #[serde(rename = "Asia/Barnaul")]
    AsiaBarnaul,
    /// `Asia/Ho_Chi_Minh`.
    #[serde(rename = "Asia/Ho_Chi_Minh")]
    AsiaHoChiMinh,
    /// `Asia/Hovd`.
    #[serde(rename = "Asia/Hovd")]
    AsiaHovd,
    /// `Asia/Jakarta`.
    #[serde(rename = "Asia/Jakarta")]
    AsiaJakarta,
    /// `Asia/Krasnoyarsk`.
    #[serde(rename = "Asia/Krasnoyarsk")]
    AsiaKrasnoyarsk,
    /// `Asia/Novokuznetsk`.
    #[serde(rename = "Asia/Novokuznetsk")]
    AsiaNovokuznetsk,
    /// `Asia/Novosibirsk`.
    #[serde(rename = "Asia/Novosibirsk")]
    AsiaNovosibirsk,
    /// `Asia/Phnom_Penh`.
    #[serde(rename = "Asia/Phnom_Penh")]
    AsiaPhnomPenh,
    /// `Asia/Pontianak`.
    #[serde(rename = "Asia/Pontianak")]
    AsiaPontianak,
    /// `Asia/Tomsk`.
    #[serde(rename = "Asia/Tomsk")]
    AsiaTomsk,
    /// `Asia/Vientiane`.
    #[serde(rename = "Asia/Vientiane")]
    AsiaVientiane,
    /// `Indian/Christmas`.
    #[serde(rename = "Indian/Christmas")]
    IndianChristmas,
    /// `Asia/Yangon`.
    #[serde(rename = "Asia/Yangon")]
    AsiaYangon,
    /// `Indian/Cocos`.
    #[serde(rename = "Indian/Cocos")]
    IndianCocos,
    /// `Asia/Bishkek`.
    #[serde(rename = "Asia/Bishkek")]
    AsiaBishkek,
    /// `Asia/Dhaka`.
    #[serde(rename = "Asia/Dhaka")]
    AsiaDhaka,
    /// `Asia/Omsk`.
    #[serde(rename = "Asia/Omsk")]
    AsiaOmsk,
    /// `Asia/Thimphu`.
    #[serde(rename = "Asia/Thimphu")]
    AsiaThimphu,
    /// `Asia/Urumqi`.
    #[serde(rename = "Asia/Urumqi")]
    AsiaUrumqi,
    /// `Indian/Chagos`.
    #[serde(rename = "Indian/Chagos")]
    IndianChagos,
    /// `Asia/Kathmandu`.
    #[serde(rename = "Asia/Kathmandu")]
    AsiaKathmandu,
    /// `Asia/Colombo`.
    #[serde(rename = "Asia/Colombo")]
    AsiaColombo,
    /// `Asia/Kolkata`.
    #[serde(rename = "Asia/Kolkata")]
    AsiaKolkata,
    /// `Antarctica/Mawson`.
    #[serde(rename = "Antarctica/Mawson")]
    AntarcticaMawson,
    /// `Antarctica/Vostok`.
    #[serde(rename = "Antarctica/Vostok")]
    AntarcticaVostok,
    /// `Asia/Almaty`.
    #[serde(rename = "Asia/Almaty")]
    AsiaAlmaty,
    /// `Asia/Aqtau`.
    #[serde(rename = "Asia/Aqtau")]
    AsiaAqtau,
    /// `Asia/Aqtobe`.
    #[serde(rename = "Asia/Aqtobe")]
    AsiaAqtobe,
    /// `Asia/Ashgabat`.
    #[serde(rename = "Asia/Ashgabat")]
    AsiaAshgabat,
    /// `Asia/Atyrau`.
    #[serde(rename = "Asia/Atyrau")]
    AsiaAtyrau,
    /// `Asia/Dushanbe`.
    #[serde(rename = "Asia/Dushanbe")]
    AsiaDushanbe,
    /// `Asia/Karachi`.
    #[serde(rename = "Asia/Karachi")]
    AsiaKarachi,
    /// `Asia/Oral`.
    #[serde(rename = "Asia/Oral")]
    AsiaOral,
    /// `Asia/Qostanay`.
    #[serde(rename = "Asia/Qostanay")]
    AsiaQostanay,
    /// `Asia/Qyzylorda`.
    #[serde(rename = "Asia/Qyzylorda")]
    AsiaQyzylorda,
    /// `Asia/Samarkand`.
    #[serde(rename = "Asia/Samarkand")]
    AsiaSamarkand,
    /// `Asia/Tashkent`.
    #[serde(rename = "Asia/Tashkent")]
    AsiaTashkent,
    /// `Asia/Yekaterinburg`.
    #[serde(rename = "Asia/Yekaterinburg")]
    AsiaYekaterinburg,
    /// `Indian/Kerguelen`.
    #[serde(rename = "Indian/Kerguelen")]
    IndianKerguelen,
    /// `Indian/Maldives`.
    #[serde(rename = "Indian/Maldives")]
    IndianMaldives,
    /// `Asia/Kabul`.
    #[serde(rename = "Asia/Kabul")]
    AsiaKabul,
    /// `Asia/Baku`.
    #[serde(rename = "Asia/Baku")]
    AsiaBaku,
    /// `Asia/Dubai`.
    #[serde(rename = "Asia/Dubai")]
    AsiaDubai,
    /// `Asia/Muscat`.
    #[serde(rename = "Asia/Muscat")]
    AsiaMuscat,
    /// `Asia/Tbilisi`.
    #[serde(rename = "Asia/Tbilisi")]
    AsiaTbilisi,
    /// `Asia/Yerevan`.
    #[serde(rename = "Asia/Yerevan")]
    AsiaYerevan,
    /// `Europe/Astrakhan`.
    #[serde(rename = "Europe/Astrakhan")]
    EuropeAstrakhan,
    /// `Europe/Samara`.
    #[serde(rename = "Europe/Samara")]
    EuropeSamara,
    /// `Europe/Saratov`.
    #[serde(rename = "Europe/Saratov")]
    EuropeSaratov,
    /// `Europe/Ulyanovsk`.
    #[serde(rename = "Europe/Ulyanovsk")]
    EuropeUlyanovsk,
    /// `Indian/Mahe`.
    #[serde(rename = "Indian/Mahe")]
    IndianMahe,
    /// `Indian/Mauritius`.
    #[serde(rename = "Indian/Mauritius")]
    IndianMauritius,
    /// `Indian/Reunion`.
    #[serde(rename = "Indian/Reunion")]
    IndianReunion,
    /// `Africa/Addis_Ababa`.
    #[serde(rename = "Africa/Addis_Ababa")]
    AfricaAddisAbaba,
    /// `Africa/Asmera`.
    #[serde(rename = "Africa/Asmera")]
    AfricaAsmera,
    /// `Africa/Dar_es_Salaam`.
    #[serde(rename = "Africa/Dar_es_Salaam")]
    AfricaDarEsSalaam,
    /// `Africa/Djibouti`.
    #[serde(rename = "Africa/Djibouti")]
    AfricaDjibouti,
    /// `Africa/Kampala`.
    #[serde(rename = "Africa/Kampala")]
    AfricaKampala,
    /// `Africa/Mogadishu`.
    #[serde(rename = "Africa/Mogadishu")]
    AfricaMogadishu,
    /// `Africa/Nairobi`.
    #[serde(rename = "Africa/Nairobi")]
    AfricaNairobi,
    /// `Antarctica/Syowa`.
    #[serde(rename = "Antarctica/Syowa")]
    AntarcticaSyowa,
    /// `Asia/Aden`.
    #[serde(rename = "Asia/Aden")]
    AsiaAden,
    /// `Asia/Amman`.
    #[serde(rename = "Asia/Amman")]
    AsiaAmman,
    /// `Asia/Baghdad`.
    #[serde(rename = "Asia/Baghdad")]
    AsiaBaghdad,
    /// `Asia/Bahrain`.
    #[serde(rename = "Asia/Bahrain")]
    AsiaBahrain,
    /// `Asia/Kuwait`.
    #[serde(rename = "Asia/Kuwait")]
    AsiaKuwait,
    /// `Asia/Qatar`.
    #[serde(rename = "Asia/Qatar")]
    AsiaQatar,
    /// `Asia/Riyadh`.
    #[serde(rename = "Asia/Riyadh")]
    AsiaRiyadh,
    /// `Europe/Istanbul`.
    #[serde(rename = "Europe/Istanbul")]
    EuropeIstanbul,
    /// `Europe/Kirov`.
    #[serde(rename = "Europe/Kirov")]
    EuropeKirov,
    /// `Europe/Minsk`.
    #[serde(rename = "Europe/Minsk")]
    EuropeMinsk,
    /// `Europe/Moscow`.
    #[serde(rename = "Europe/Moscow")]
    EuropeMoscow,
    /// `Europe/Volgograd`.
    #[serde(rename = "Europe/Volgograd")]
    EuropeVolgograd,
    /// `Indian/Antananarivo`.
    #[serde(rename = "Indian/Antananarivo")]
    IndianAntananarivo,
    /// `Indian/Comoro`.
    #[serde(rename = "Indian/Comoro")]
    IndianComoro,
    /// `Indian/Mayotte`.
    #[serde(rename = "Indian/Mayotte")]
    IndianMayotte,
    /// `Africa/Blantyre`.
    #[serde(rename = "Africa/Blantyre")]
    AfricaBlantyre,
    /// `Africa/Bujumbura`.
    #[serde(rename = "Africa/Bujumbura")]
    AfricaBujumbura,
    /// `Africa/Cairo`.
    #[serde(rename = "Africa/Cairo")]
    AfricaCairo,
    /// `Africa/Gaborone`.
    #[serde(rename = "Africa/Gaborone")]
    AfricaGaborone,
    /// `Africa/Harare`.
    #[serde(rename = "Africa/Harare")]
    AfricaHarare,
    /// `Africa/Johannesburg`.
    #[serde(rename = "Africa/Johannesburg")]
    AfricaJohannesburg,
    /// `Africa/Juba`.
    #[serde(rename = "Africa/Juba")]
    AfricaJuba,
    /// `Africa/Khartoum`.
    #[serde(rename = "Africa/Khartoum")]
    AfricaKhartoum,
    /// `Africa/Kigali`.
    #[serde(rename = "Africa/Kigali")]
    AfricaKigali,
    /// `Africa/Lubumbashi`.
    #[serde(rename = "Africa/Lubumbashi")]
    AfricaLubumbashi,
    /// `Africa/Lusaka`.
    #[serde(rename = "Africa/Lusaka")]
    AfricaLusaka,
    /// `Africa/Maputo`.
    #[serde(rename = "Africa/Maputo")]
    AfricaMaputo,
    /// `Africa/Maseru`.
    #[serde(rename = "Africa/Maseru")]
    AfricaMaseru,
    /// `Africa/Mbabane`.
    #[serde(rename = "Africa/Mbabane")]
    AfricaMbabane,
    /// `Africa/Tripoli`.
    #[serde(rename = "Africa/Tripoli")]
    AfricaTripoli,
    /// `Africa/Windhoek`.
    #[serde(rename = "Africa/Windhoek")]
    AfricaWindhoek,
    /// `Asia/Beirut`.
    #[serde(rename = "Asia/Beirut")]
    AsiaBeirut,
    /// `Asia/Famagusta`.
    #[serde(rename = "Asia/Famagusta")]
    AsiaFamagusta,
    /// `Asia/Gaza`.
    #[serde(rename = "Asia/Gaza")]
    AsiaGaza,
    /// `Asia/Hebron`.
    #[serde(rename = "Asia/Hebron")]
    AsiaHebron,
    /// `Asia/Jerusalem`.
    #[serde(rename = "Asia/Jerusalem")]
    AsiaJerusalem,
    /// `Asia/Nicosia`.
    #[serde(rename = "Asia/Nicosia")]
    AsiaNicosia,
    /// `Europe/Athens`.
    #[serde(rename = "Europe/Athens")]
    EuropeAthens,
    /// `Europe/Bucharest`.
    #[serde(rename = "Europe/Bucharest")]
    EuropeBucharest,
    /// `Europe/Chisinau`.
    #[serde(rename = "Europe/Chisinau")]
    EuropeChisinau,
    /// `Europe/Helsinki`.
    #[serde(rename = "Europe/Helsinki")]
    EuropeHelsinki,
    /// `Europe/Kaliningrad`.
    #[serde(rename = "Europe/Kaliningrad")]
    EuropeKaliningrad,
    /// `Europe/Kyiv`.
    #[serde(rename = "Europe/Kyiv")]
    EuropeKyiv,
    /// `Europe/Mariehamn`.
    #[serde(rename = "Europe/Mariehamn")]
    EuropeMariehamn,
    /// `Europe/Riga`.
    #[serde(rename = "Europe/Riga")]
    EuropeRiga,
    /// `Europe/Sofia`.
    #[serde(rename = "Europe/Sofia")]
    EuropeSofia,
    /// `Europe/Tallinn`.
    #[serde(rename = "Europe/Tallinn")]
    EuropeTallinn,
    /// `Europe/Uzhgorod`.
    #[serde(rename = "Europe/Uzhgorod")]
    EuropeUzhgorod,
    /// `Europe/Vilnius`.
    #[serde(rename = "Europe/Vilnius")]
    EuropeVilnius,
    /// `Europe/Zaporozhye`.
    #[serde(rename = "Europe/Zaporozhye")]
    EuropeZaporozhye,
    /// `Africa/Algiers`.
    #[serde(rename = "Africa/Algiers")]
    AfricaAlgiers,
    /// `Africa/Bangui`.
    #[serde(rename = "Africa/Bangui")]
    AfricaBangui,
    /// `Africa/Brazzaville`.
    #[serde(rename = "Africa/Brazzaville")]
    AfricaBrazzaville,
    /// `Africa/Ceuta`.
    #[serde(rename = "Africa/Ceuta")]
    AfricaCeuta,
    /// `Africa/Douala`.
    #[serde(rename = "Africa/Douala")]
    AfricaDouala,
    /// `Africa/Kinshasa`.
    #[serde(rename = "Africa/Kinshasa")]
    AfricaKinshasa,
    /// `Africa/Lagos`.
    #[serde(rename = "Africa/Lagos")]
    AfricaLagos,
    /// `Africa/Libreville`.
    #[serde(rename = "Africa/Libreville")]
    AfricaLibreville,
    /// `Africa/Luanda`.
    #[serde(rename = "Africa/Luanda")]
    AfricaLuanda,
    /// `Africa/Malabo`.
    #[serde(rename = "Africa/Malabo")]
    AfricaMalabo,
    /// `Africa/Ndjamena`.
    #[serde(rename = "Africa/Ndjamena")]
    AfricaNdjamena,
    /// `Africa/Niamey`.
    #[serde(rename = "Africa/Niamey")]
    AfricaNiamey,
    /// `Africa/Porto-Novo`.
    #[serde(rename = "Africa/Porto-Novo")]
    AfricaPortoNovo,
    /// `Africa/Tunis`.
    #[serde(rename = "Africa/Tunis")]
    AfricaTunis,
    /// `Arctic/Longyearbyen`.
    #[serde(rename = "Arctic/Longyearbyen")]
    ArcticLongyearbyen,
    /// `Europe/Amsterdam`.
    #[serde(rename = "Europe/Amsterdam")]
    EuropeAmsterdam,
    /// `Europe/Andorra`.
    #[serde(rename = "Europe/Andorra")]
    EuropeAndorra,
    /// `Europe/Belgrade`.
    #[serde(rename = "Europe/Belgrade")]
    EuropeBelgrade,
    /// `Europe/Berlin`.
    #[serde(rename = "Europe/Berlin")]
    EuropeBerlin,
    /// `Europe/Bratislava`.
    #[serde(rename = "Europe/Bratislava")]
    EuropeBratislava,
    /// `Europe/Brussels`.
    #[serde(rename = "Europe/Brussels")]
    EuropeBrussels,
    /// `Europe/Budapest`.
    #[serde(rename = "Europe/Budapest")]
    EuropeBudapest,
    /// `Europe/Busingen`.
    #[serde(rename = "Europe/Busingen")]
    EuropeBusingen,
    /// `Europe/Copenhagen`.
    #[serde(rename = "Europe/Copenhagen")]
    EuropeCopenhagen,
    /// `Europe/Gibraltar`.
    #[serde(rename = "Europe/Gibraltar")]
    EuropeGibraltar,
    /// `Europe/Ljubljana`.
    #[serde(rename = "Europe/Ljubljana")]
    EuropeLjubljana,
    /// `Europe/Luxembourg`.
    #[serde(rename = "Europe/Luxembourg")]
    EuropeLuxembourg,
    /// `Europe/Madrid`.
    #[serde(rename = "Europe/Madrid")]
    EuropeMadrid,
    /// `Europe/Malta`.
    #[serde(rename = "Europe/Malta")]
    EuropeMalta,
    /// `Europe/Monaco`.
    #[serde(rename = "Europe/Monaco")]
    EuropeMonaco,
    /// `Europe/Oslo`.
    #[serde(rename = "Europe/Oslo")]
    EuropeOslo,
    /// `Europe/Paris`.
    #[serde(rename = "Europe/Paris")]
    EuropeParis,
    /// `Europe/Podgorica`.
    #[serde(rename = "Europe/Podgorica")]
    EuropePodgorica,
    /// `Europe/Prague`.
    #[serde(rename = "Europe/Prague")]
    EuropePrague,
    /// `Europe/Rome`.
    #[serde(rename = "Europe/Rome")]
    EuropeRome,
    /// `Europe/San_Marino`.
    #[serde(rename = "Europe/San_Marino")]
    EuropeSanMarino,
    /// `Europe/Sarajevo`.
    #[serde(rename = "Europe/Sarajevo")]
    EuropeSarajevo,
    /// `Europe/Skopje`.
    #[serde(rename = "Europe/Skopje")]
    EuropeSkopje,
    /// `Europe/Stockholm`.
    #[serde(rename = "Europe/Stockholm")]
    EuropeStockholm,
    /// `Europe/Tirane`.
    #[serde(rename = "Europe/Tirane")]
    EuropeTirane,
    /// `Europe/Vaduz`.
    #[serde(rename = "Europe/Vaduz")]
    EuropeVaduz,
    /// `Europe/Vatican`.
    #[serde(rename = "Europe/Vatican")]
    EuropeVatican,
    /// `Europe/Vienna`.
    #[serde(rename = "Europe/Vienna")]
    EuropeVienna,
    /// `Europe/Warsaw`.
    #[serde(rename = "Europe/Warsaw")]
    EuropeWarsaw,
    /// `Europe/Zagreb`.
    #[serde(rename = "Europe/Zagreb")]
    EuropeZagreb,
    /// `Europe/Zurich`.
    #[serde(rename = "Europe/Zurich")]
    EuropeZurich,
    /// `Africa/Abidjan`.
    #[serde(rename = "Africa/Abidjan")]
    AfricaAbidjan,
    /// `Africa/Accra`.
    #[serde(rename = "Africa/Accra")]
    AfricaAccra,
    /// `Africa/Bamako`.
    #[serde(rename = "Africa/Bamako")]
    AfricaBamako,
    /// `Africa/Banjul`.
    #[serde(rename = "Africa/Banjul")]
    AfricaBanjul,
    /// `Africa/Bissau`.
    #[serde(rename = "Africa/Bissau")]
    AfricaBissau,
    /// `Africa/Casablanca`.
    #[serde(rename = "Africa/Casablanca")]
    AfricaCasablanca,
    /// `Africa/Conakry`.
    #[serde(rename = "Africa/Conakry")]
    AfricaConakry,
    /// `Africa/Dakar`.
    #[serde(rename = "Africa/Dakar")]
    AfricaDakar,
    /// `Africa/El_Aaiun`.
    #[serde(rename = "Africa/El_Aaiun")]
    AfricaElAaiun,
    /// `Africa/Freetown`.
    #[serde(rename = "Africa/Freetown")]
    AfricaFreetown,
    /// `Africa/Lome`.
    #[serde(rename = "Africa/Lome")]
    AfricaLome,
    /// `Africa/Monrovia`.
    #[serde(rename = "Africa/Monrovia")]
    AfricaMonrovia,
    /// `Africa/Nouakchott`.
    #[serde(rename = "Africa/Nouakchott")]
    AfricaNouakchott,
    /// `Africa/Ouagadougou`.
    #[serde(rename = "Africa/Ouagadougou")]
    AfricaOuagadougou,
    /// `Africa/Sao_Tome`.
    #[serde(rename = "Africa/Sao_Tome")]
    AfricaSaoTome,
    /// `America/Danmarkshavn`.
    #[serde(rename = "America/Danmarkshavn")]
    AmericaDanmarkshavn,
    /// `Antarctica/Troll`.
    #[serde(rename = "Antarctica/Troll")]
    AntarcticaTroll,
    /// `Atlantic/Canary`.
    #[serde(rename = "Atlantic/Canary")]
    AtlanticCanary,
    /// `Atlantic/Faroe`.
    #[serde(rename = "Atlantic/Faroe")]
    AtlanticFaroe,
    /// `Atlantic/Madeira`.
    #[serde(rename = "Atlantic/Madeira")]
    AtlanticMadeira,
    /// `Atlantic/Reykjavik`.
    #[serde(rename = "Atlantic/Reykjavik")]
    AtlanticReykjavik,
    /// `Atlantic/St_Helena`.
    #[serde(rename = "Atlantic/St_Helena")]
    AtlanticStHelena,
    /// `Europe/Dublin`.
    #[serde(rename = "Europe/Dublin")]
    EuropeDublin,
    /// `Europe/Guernsey`.
    #[serde(rename = "Europe/Guernsey")]
    EuropeGuernsey,
    /// `Europe/Isle_of_Man`.
    #[serde(rename = "Europe/Isle_of_Man")]
    EuropeIsleOfMan,
    /// `Europe/Jersey`.
    #[serde(rename = "Europe/Jersey")]
    EuropeJersey,
    /// `Europe/Lisbon`.
    #[serde(rename = "Europe/Lisbon")]
    EuropeLisbon,
    /// `Europe/London`.
    #[serde(rename = "Europe/London")]
    EuropeLondon,
    /// `GMT`.
    #[serde(rename = "GMT")]
    GMT,
    /// `Atlantic/Azores`.
    #[serde(rename = "Atlantic/Azores")]
    AtlanticAzores,
    /// `Atlantic/Cape_Verde`.
    #[serde(rename = "Atlantic/Cape_Verde")]
    AtlanticCapeVerde,
    /// `America/Noronha`.
    #[serde(rename = "America/Noronha")]
    AmericaNoronha,
    /// `America/Nuuk`.
    #[serde(rename = "America/Nuuk")]
    AmericaNuuk,
    /// `America/Scoresbysund`.
    #[serde(rename = "America/Scoresbysund")]
    AmericaScoresbysund,
    /// `Atlantic/South_Georgia`.
    #[serde(rename = "Atlantic/South_Georgia")]
    AtlanticSouthGeorgia,
    /// `America/Araguaina`.
    #[serde(rename = "America/Araguaina")]
    AmericaAraguaina,
    /// `America/Argentina/Buenos_Aires`.
    #[serde(rename = "America/Argentina/Buenos_Aires")]
    AmericaArgentinaBuenosAires,
    /// `America/Argentina/Catamarca`.
    #[serde(rename = "America/Argentina/Catamarca")]
    AmericaArgentinaCatamarca,
    /// `America/Argentina/Cordoba`.
    #[serde(rename = "America/Argentina/Cordoba")]
    AmericaArgentinaCordoba,
    /// `America/Argentina/Jujuy`.
    #[serde(rename = "America/Argentina/Jujuy")]
    AmericaArgentinaJujuy,
    /// `America/Argentina/La_Rioja`.
    #[serde(rename = "America/Argentina/La_Rioja")]
    AmericaArgentinaLaRioja,
    /// `America/Argentina/Mendoza`.
    #[serde(rename = "America/Argentina/Mendoza")]
    AmericaArgentinaMendoza,
    /// `America/Argentina/Rio_Gallegos`.
    #[serde(rename = "America/Argentina/Rio_Gallegos")]
    AmericaArgentinaRioGallegos,
    /// `America/Argentina/Salta`.
    #[serde(rename = "America/Argentina/Salta")]
    AmericaArgentinaSalta,
    /// `America/Argentina/San_Juan`.
    #[serde(rename = "America/Argentina/San_Juan")]
    AmericaArgentinaSanJuan,
    /// `America/Argentina/San_Luis`.
    #[serde(rename = "America/Argentina/San_Luis")]
    AmericaArgentinaSanLuis,
    /// `America/Argentina/Tucuman`.
    #[serde(rename = "America/Argentina/Tucuman")]
    AmericaArgentinaTucuman,
    /// `America/Argentina/Ushuaia`.
    #[serde(rename = "America/Argentina/Ushuaia")]
    AmericaArgentinaUshuaia,
    /// `America/Asuncion`.
    #[serde(rename = "America/Asuncion")]
    AmericaAsuncion,
    /// `America/Bahia`.
    #[serde(rename = "America/Bahia")]
    AmericaBahia,
    /// `America/Belem`.
    #[serde(rename = "America/Belem")]
    AmericaBelem,
    /// `America/Cayenne`.
    #[serde(rename = "America/Cayenne")]
    AmericaCayenne,
    /// `America/Coyhaique`.
    #[serde(rename = "America/Coyhaique")]
    AmericaCoyhaique,
    /// `America/Fortaleza`.
    #[serde(rename = "America/Fortaleza")]
    AmericaFortaleza,
    /// `America/Maceio`.
    #[serde(rename = "America/Maceio")]
    AmericaMaceio,
    /// `America/Miquelon`.
    #[serde(rename = "America/Miquelon")]
    AmericaMiquelon,
    /// `America/Montevideo`.
    #[serde(rename = "America/Montevideo")]
    AmericaMontevideo,
    /// `America/Paramaribo`.
    #[serde(rename = "America/Paramaribo")]
    AmericaParamaribo,
    /// `America/Punta_Arenas`.
    #[serde(rename = "America/Punta_Arenas")]
    AmericaPuntaArenas,
    /// `America/Recife`.
    #[serde(rename = "America/Recife")]
    AmericaRecife,
    /// `America/Santarem`.
    #[serde(rename = "America/Santarem")]
    AmericaSantarem,
    /// `America/Santiago`.
    #[serde(rename = "America/Santiago")]
    AmericaSantiago,
    /// `America/Sao_Paulo`.
    #[serde(rename = "America/Sao_Paulo")]
    AmericaSaoPaulo,
    /// `Antarctica/Palmer`.
    #[serde(rename = "Antarctica/Palmer")]
    AntarcticaPalmer,
    /// `Antarctica/Rothera`.
    #[serde(rename = "Antarctica/Rothera")]
    AntarcticaRothera,
    /// `Atlantic/Stanley`.
    #[serde(rename = "Atlantic/Stanley")]
    AtlanticStanley,
    /// `America/St_Johns`.
    #[serde(rename = "America/St_Johns")]
    AmericaStJohns,
    /// `America/Anguilla`.
    #[serde(rename = "America/Anguilla")]
    AmericaAnguilla,
    /// `America/Antigua`.
    #[serde(rename = "America/Antigua")]
    AmericaAntigua,
    /// `America/Aruba`.
    #[serde(rename = "America/Aruba")]
    AmericaAruba,
    /// `America/Barbados`.
    #[serde(rename = "America/Barbados")]
    AmericaBarbados,
    /// `America/Blanc-Sablon`.
    #[serde(rename = "America/Blanc-Sablon")]
    AmericaBlancSablon,
    /// `America/Boa_Vista`.
    #[serde(rename = "America/Boa_Vista")]
    AmericaBoaVista,
    /// `America/Campo_Grande`.
    #[serde(rename = "America/Campo_Grande")]
    AmericaCampoGrande,
    /// `America/Caracas`.
    #[serde(rename = "America/Caracas")]
    AmericaCaracas,
    /// `America/Cuiaba`.
    #[serde(rename = "America/Cuiaba")]
    AmericaCuiaba,
    /// `America/Curacao`.
    #[serde(rename = "America/Curacao")]
    AmericaCuracao,
    /// `America/Dominica`.
    #[serde(rename = "America/Dominica")]
    AmericaDominica,
    /// `America/Glace_Bay`.
    #[serde(rename = "America/Glace_Bay")]
    AmericaGlaceBay,
    /// `America/Goose_Bay`.
    #[serde(rename = "America/Goose_Bay")]
    AmericaGooseBay,
    /// `America/Grenada`.
    #[serde(rename = "America/Grenada")]
    AmericaGrenada,
    /// `America/Guadeloupe`.
    #[serde(rename = "America/Guadeloupe")]
    AmericaGuadeloupe,
    /// `America/Guyana`.
    #[serde(rename = "America/Guyana")]
    AmericaGuyana,
    /// `America/Halifax`.
    #[serde(rename = "America/Halifax")]
    AmericaHalifax,
    /// `America/Kralendijk`.
    #[serde(rename = "America/Kralendijk")]
    AmericaKralendijk,
    /// `America/La_Paz`.
    #[serde(rename = "America/La_Paz")]
    AmericaLaPaz,
    /// `America/Lower_Princes`.
    #[serde(rename = "America/Lower_Princes")]
    AmericaLowerPrinces,
    /// `America/Manaus`.
    #[serde(rename = "America/Manaus")]
    AmericaManaus,
    /// `America/Marigot`.
    #[serde(rename = "America/Marigot")]
    AmericaMarigot,
    /// `America/Martinique`.
    #[serde(rename = "America/Martinique")]
    AmericaMartinique,
    /// `America/Moncton`.
    #[serde(rename = "America/Moncton")]
    AmericaMoncton,
    /// `America/Montserrat`.
    #[serde(rename = "America/Montserrat")]
    AmericaMontserrat,
    /// `America/Port_of_Spain`.
    #[serde(rename = "America/Port_of_Spain")]
    AmericaPortOfSpain,
    /// `America/Porto_Velho`.
    #[serde(rename = "America/Porto_Velho")]
    AmericaPortoVelho,
    /// `America/Puerto_Rico`.
    #[serde(rename = "America/Puerto_Rico")]
    AmericaPuertoRico,
    /// `America/Santo_Domingo`.
    #[serde(rename = "America/Santo_Domingo")]
    AmericaSantoDomingo,
    /// `America/St_Barthelemy`.
    #[serde(rename = "America/St_Barthelemy")]
    AmericaStBarthelemy,
    /// `America/St_Kitts`.
    #[serde(rename = "America/St_Kitts")]
    AmericaStKitts,
    /// `America/St_Lucia`.
    #[serde(rename = "America/St_Lucia")]
    AmericaStLucia,
    /// `America/St_Thomas`.
    #[serde(rename = "America/St_Thomas")]
    AmericaStThomas,
    /// `America/St_Vincent`.
    #[serde(rename = "America/St_Vincent")]
    AmericaStVincent,
    /// `America/Thule`.
    #[serde(rename = "America/Thule")]
    AmericaThule,
    /// `America/Tortola`.
    #[serde(rename = "America/Tortola")]
    AmericaTortola,
    /// `Atlantic/Bermuda`.
    #[serde(rename = "Atlantic/Bermuda")]
    AtlanticBermuda,
    /// `America/Bogota`.
    #[serde(rename = "America/Bogota")]
    AmericaBogota,
    /// `America/Cancun`.
    #[serde(rename = "America/Cancun")]
    AmericaCancun,
    /// `America/Cayman`.
    #[serde(rename = "America/Cayman")]
    AmericaCayman,
    /// `America/Coral_Harbour`.
    #[serde(rename = "America/Coral_Harbour")]
    AmericaCoralHarbour,
    /// `America/Detroit`.
    #[serde(rename = "America/Detroit")]
    AmericaDetroit,
    /// `America/Eirunepe`.
    #[serde(rename = "America/Eirunepe")]
    AmericaEirunepe,
    /// `America/Grand_Turk`.
    #[serde(rename = "America/Grand_Turk")]
    AmericaGrandTurk,
    /// `America/Guayaquil`.
    #[serde(rename = "America/Guayaquil")]
    AmericaGuayaquil,
    /// `America/Indiana/Indianapolis`.
    #[serde(rename = "America/Indiana/Indianapolis")]
    AmericaIndianaIndianapolis,
    /// `America/Indiana/Marengo`.
    #[serde(rename = "America/Indiana/Marengo")]
    AmericaIndianaMarengo,
    /// `America/Indiana/Petersburg`.
    #[serde(rename = "America/Indiana/Petersburg")]
    AmericaIndianaPetersburg,
    /// `America/Indiana/Vevay`.
    #[serde(rename = "America/Indiana/Vevay")]
    AmericaIndianaVevay,
    /// `America/Indiana/Vincennes`.
    #[serde(rename = "America/Indiana/Vincennes")]
    AmericaIndianaVincennes,
    /// `America/Indiana/Winamac`.
    #[serde(rename = "America/Indiana/Winamac")]
    AmericaIndianaWinamac,
    /// `America/Iqaluit`.
    #[serde(rename = "America/Iqaluit")]
    AmericaIqaluit,
    /// `America/Jamaica`.
    #[serde(rename = "America/Jamaica")]
    AmericaJamaica,
    /// `America/Kentucky/Louisville`.
    #[serde(rename = "America/Kentucky/Louisville")]
    AmericaKentuckyLouisville,
    /// `America/Kentucky/Monticello`.
    #[serde(rename = "America/Kentucky/Monticello")]
    AmericaKentuckyMonticello,
    /// `America/Lima`.
    #[serde(rename = "America/Lima")]
    AmericaLima,
    /// `America/Montreal`.
    #[serde(rename = "America/Montreal")]
    AmericaMontreal,
    /// `America/Nassau`.
    #[serde(rename = "America/Nassau")]
    AmericaNassau,
    /// `America/New_York`.
    #[serde(rename = "America/New_York")]
    AmericaNewYork,
    /// `America/Nipigon`.
    #[serde(rename = "America/Nipigon")]
    AmericaNipigon,
    /// `America/Panama`.
    #[serde(rename = "America/Panama")]
    AmericaPanama,
    /// `America/Pangnirtung`.
    #[serde(rename = "America/Pangnirtung")]
    AmericaPangnirtung,
    /// `America/Port-au-Prince`.
    #[serde(rename = "America/Port-au-Prince")]
    AmericaPortAuPrince,
    /// `America/Rainy_River`.
    #[serde(rename = "America/Rainy_River")]
    AmericaRainyRiver,
    /// `America/Rio_Branco`.
    #[serde(rename = "America/Rio_Branco")]
    AmericaRioBranco,
    /// `America/Thunder_Bay`.
    #[serde(rename = "America/Thunder_Bay")]
    AmericaThunderBay,
    /// `America/Toronto`.
    #[serde(rename = "America/Toronto")]
    AmericaToronto,
    /// `America/Winnipeg`.
    #[serde(rename = "America/Winnipeg")]
    AmericaWinnipeg,
    /// `Pacific/Easter`.
    #[serde(rename = "Pacific/Easter")]
    PacificEaster,
    /// `America/Bahia_Banderas`.
    #[serde(rename = "America/Bahia_Banderas")]
    AmericaBahiaBanderas,
    /// `America/Belize`.
    #[serde(rename = "America/Belize")]
    AmericaBelize,
    /// `America/Chicago`.
    #[serde(rename = "America/Chicago")]
    AmericaChicago,
    /// `America/Chihuahua`.
    #[serde(rename = "America/Chihuahua")]
    AmericaChihuahua,
    /// `America/Costa_Rica`.
    #[serde(rename = "America/Costa_Rica")]
    AmericaCostaRica,
    /// `America/Edmonton`.
    #[serde(rename = "America/Edmonton")]
    AmericaEdmonton,
    /// `America/El_Salvador`.
    #[serde(rename = "America/El_Salvador")]
    AmericaElSalvador,
    /// `America/Guatemala`.
    #[serde(rename = "America/Guatemala")]
    AmericaGuatemala,
    /// `America/Indiana/Knox`.
    #[serde(rename = "America/Indiana/Knox")]
    AmericaIndianaKnox,
    /// `America/Indiana/Tell_City`.
    #[serde(rename = "America/Indiana/Tell_City")]
    AmericaIndianaTellCity,
    /// `America/Inuvik`.
    #[serde(rename = "America/Inuvik")]
    AmericaInuvik,
    /// `America/Managua`.
    #[serde(rename = "America/Managua")]
    AmericaManagua,
    /// `America/Matamoros`.
    #[serde(rename = "America/Matamoros")]
    AmericaMatamoros,
    /// `America/Menominee`.
    #[serde(rename = "America/Menominee")]
    AmericaMenominee,
    /// `America/Merida`.
    #[serde(rename = "America/Merida")]
    AmericaMerida,
    /// `America/Mexico_City`.
    #[serde(rename = "America/Mexico_City")]
    AmericaMexicoCity,
    /// `America/Monterrey`.
    #[serde(rename = "America/Monterrey")]
    AmericaMonterrey,
    /// `America/North_Dakota/Beulah`.
    #[serde(rename = "America/North_Dakota/Beulah")]
    AmericaNorthDakotaBeulah,
    /// `America/North_Dakota/Center`.
    #[serde(rename = "America/North_Dakota/Center")]
    AmericaNorthDakotaCenter,
    /// `America/North_Dakota/New_Salem`.
    #[serde(rename = "America/North_Dakota/New_Salem")]
    AmericaNorthDakotaNewSalem,
    /// `America/Ojinaga`.
    #[serde(rename = "America/Ojinaga")]
    AmericaOjinaga,
    /// `America/Rankin_Inlet`.
    #[serde(rename = "America/Rankin_Inlet")]
    AmericaRankinInlet,
    /// `America/Regina`.
    #[serde(rename = "America/Regina")]
    AmericaRegina,
    /// `America/Resolute`.
    #[serde(rename = "America/Resolute")]
    AmericaResolute,
    /// `America/Swift_Current`.
    #[serde(rename = "America/Swift_Current")]
    AmericaSwiftCurrent,
    /// `America/Tegucigalpa`.
    #[serde(rename = "America/Tegucigalpa")]
    AmericaTegucigalpa,
    /// `America/Yellowknife`.
    #[serde(rename = "America/Yellowknife")]
    AmericaYellowknife,
    /// `Pacific/Galapagos`.
    #[serde(rename = "Pacific/Galapagos")]
    PacificGalapagos,
    /// `America/Boise`.
    #[serde(rename = "America/Boise")]
    AmericaBoise,
    /// `America/Cambridge_Bay`.
    #[serde(rename = "America/Cambridge_Bay")]
    AmericaCambridgeBay,
    /// `America/Ciudad_Juarez`.
    #[serde(rename = "America/Ciudad_Juarez")]
    AmericaCiudadJuarez,
    /// `America/Creston`.
    #[serde(rename = "America/Creston")]
    AmericaCreston,
    /// `America/Dawson`.
    #[serde(rename = "America/Dawson")]
    AmericaDawson,
    /// `America/Dawson_Creek`.
    #[serde(rename = "America/Dawson_Creek")]
    AmericaDawsonCreek,
    /// `America/Denver`.
    #[serde(rename = "America/Denver")]
    AmericaDenver,
    /// `America/Fort_Nelson`.
    #[serde(rename = "America/Fort_Nelson")]
    AmericaFortNelson,
    /// `America/Hermosillo`.
    #[serde(rename = "America/Hermosillo")]
    AmericaHermosillo,
    /// `America/Mazatlan`.
    #[serde(rename = "America/Mazatlan")]
    AmericaMazatlan,
    /// `America/Phoenix`.
    #[serde(rename = "America/Phoenix")]
    AmericaPhoenix,
    /// `America/Vancouver`.
    #[serde(rename = "America/Vancouver")]
    AmericaVancouver,
    /// `America/Whitehorse`.
    #[serde(rename = "America/Whitehorse")]
    AmericaWhitehorse,
    /// `America/Los_Angeles`.
    #[serde(rename = "America/Los_Angeles")]
    AmericaLosAngeles,
    /// `America/Santa_Isabel`.
    #[serde(rename = "America/Santa_Isabel")]
    AmericaSantaIsabel,
    /// `America/Tijuana`.
    #[serde(rename = "America/Tijuana")]
    AmericaTijuana,
    /// `Pacific/Pitcairn`.
    #[serde(rename = "Pacific/Pitcairn")]
    PacificPitcairn,
    /// `America/Anchorage`.
    #[serde(rename = "America/Anchorage")]
    AmericaAnchorage,
    /// `America/Juneau`.
    #[serde(rename = "America/Juneau")]
    AmericaJuneau,
    /// `America/Metlakatla`.
    #[serde(rename = "America/Metlakatla")]
    AmericaMetlakatla,
    /// `America/Nome`.
    #[serde(rename = "America/Nome")]
    AmericaNome,
    /// `America/Sitka`.
    #[serde(rename = "America/Sitka")]
    AmericaSitka,
    /// `America/Yakutat`.
    #[serde(rename = "America/Yakutat")]
    AmericaYakutat,
    /// `Pacific/Gambier`.
    #[serde(rename = "Pacific/Gambier")]
    PacificGambier,
    /// `Pacific/Marquesas`.
    #[serde(rename = "Pacific/Marquesas")]
    PacificMarquesas,
    /// `America/Adak`.
    #[serde(rename = "America/Adak")]
    AmericaAdak,
    /// `Pacific/Honolulu`.
    #[serde(rename = "Pacific/Honolulu")]
    PacificHonolulu,
    /// `Pacific/Johnston`.
    #[serde(rename = "Pacific/Johnston")]
    PacificJohnston,
    /// `Pacific/Rarotonga`.
    #[serde(rename = "Pacific/Rarotonga")]
    PacificRarotonga,
    /// `Pacific/Tahiti`.
    #[serde(rename = "Pacific/Tahiti")]
    PacificTahiti,
    /// `Pacific/Midway`.
    #[serde(rename = "Pacific/Midway")]
    PacificMidway,
    /// `Pacific/Niue`.
    #[serde(rename = "Pacific/Niue")]
    PacificNiue,
    /// `Pacific/Pago_Pago`.
    #[serde(rename = "Pacific/Pago_Pago")]
    PacificPagoPago,
}

impl ListedValue for OrganizationTimeZoneSidKeyValue {
    const LISTED: &'static [Self] = &[
        Self::PacificKiritimati,
        Self::PacificChatham,
        Self::AntarcticaMcMurdo,
        Self::PacificApia,
        Self::PacificAuckland,
        Self::PacificFakaofo,
        Self::PacificKanton,
        Self::PacificTongatapu,
        Self::AsiaAnadyr,
        Self::AsiaKamchatka,
        Self::PacificFiji,
        Self::PacificFunafuti,
        Self::PacificKwajalein,
        Self::PacificMajuro,
        Self::PacificNauru,
        Self::PacificNorfolk,
        Self::PacificTarawa,
        Self::PacificWake,
        Self::PacificWallis,
        Self::AntarcticaMacquarie,
        Self::AsiaMagadan,
        Self::AsiaSakhalin,
        Self::AsiaSrednekolymsk,
        Self::AustraliaCurrie,
        Self::AustraliaHobart,
        Self::AustraliaLordHowe,
        Self::AustraliaMelbourne,
        Self::AustraliaSydney,
        Self::PacificBougainville,
        Self::PacificEfate,
        Self::PacificGuadalcanal,
        Self::PacificKosrae,
        Self::PacificNoumea,
        Self::PacificPohnpei,
        Self::AustraliaAdelaide,
        Self::AustraliaBrokenHill,
        Self::AntarcticaDumontDUrville,
        Self::AsiaUstNera,
        Self::AsiaVladivostok,
        Self::AustraliaBrisbane,
        Self::AustraliaLindeman,
        Self::PacificGuam,
        Self::PacificPortMoresby,
        Self::PacificSaipan,
        Self::PacificTruk,
        Self::AustraliaDarwin,
        Self::AsiaChita,
        Self::AsiaDili,
        Self::AsiaJayapura,
        Self::AsiaKhandyga,
        Self::AsiaSeoul,
        Self::AsiaTokyo,
        Self::AsiaYakutsk,
        Self::PacificPalau,
        Self::AustraliaEucla,
        Self::AntarcticaCasey,
        Self::AsiaBrunei,
        Self::AsiaChoibalsan,
        Self::AsiaHongKong,
        Self::AsiaIrkutsk,
        Self::AsiaKualaLumpur,
        Self::AsiaKuching,
        Self::AsiaMacau,
        Self::AsiaMakassar,
        Self::AsiaManila,
        Self::AsiaShanghai,
        Self::AsiaSingapore,
        Self::AsiaTaipei,
        Self::AsiaUlaanbaatar,
        Self::AustraliaPerth,
        Self::AntarcticaDavis,
        Self::AsiaBangkok,
        Self::AsiaBarnaul,
        Self::AsiaHoChiMinh,
        Self::AsiaHovd,
        Self::AsiaJakarta,
        Self::AsiaKrasnoyarsk,
        Self::AsiaNovokuznetsk,
        Self::AsiaNovosibirsk,
        Self::AsiaPhnomPenh,
        Self::AsiaPontianak,
        Self::AsiaTomsk,
        Self::AsiaVientiane,
        Self::IndianChristmas,
        Self::AsiaYangon,
        Self::IndianCocos,
        Self::AsiaBishkek,
        Self::AsiaDhaka,
        Self::AsiaOmsk,
        Self::AsiaThimphu,
        Self::AsiaUrumqi,
        Self::IndianChagos,
        Self::AsiaKathmandu,
        Self::AsiaColombo,
        Self::AsiaKolkata,
        Self::AntarcticaMawson,
        Self::AntarcticaVostok,
        Self::AsiaAlmaty,
        Self::AsiaAqtau,
        Self::AsiaAqtobe,
        Self::AsiaAshgabat,
        Self::AsiaAtyrau,
        Self::AsiaDushanbe,
        Self::AsiaKarachi,
        Self::AsiaOral,
        Self::AsiaQostanay,
        Self::AsiaQyzylorda,
        Self::AsiaSamarkand,
        Self::AsiaTashkent,
        Self::AsiaYekaterinburg,
        Self::IndianKerguelen,
        Self::IndianMaldives,
        Self::AsiaKabul,
        Self::AsiaBaku,
        Self::AsiaDubai,
        Self::AsiaMuscat,
        Self::AsiaTbilisi,
        Self::AsiaYerevan,
        Self::EuropeAstrakhan,
        Self::EuropeSamara,
        Self::EuropeSaratov,
        Self::EuropeUlyanovsk,
        Self::IndianMahe,
        Self::IndianMauritius,
        Self::IndianReunion,
        Self::AfricaAddisAbaba,
        Self::AfricaAsmera,
        Self::AfricaDarEsSalaam,
        Self::AfricaDjibouti,
        Self::AfricaKampala,
        Self::AfricaMogadishu,
        Self::AfricaNairobi,
        Self::AntarcticaSyowa,
        Self::AsiaAden,
        Self::AsiaAmman,
        Self::AsiaBaghdad,
        Self::AsiaBahrain,
        Self::AsiaKuwait,
        Self::AsiaQatar,
        Self::AsiaRiyadh,
        Self::EuropeIstanbul,
        Self::EuropeKirov,
        Self::EuropeMinsk,
        Self::EuropeMoscow,
        Self::EuropeVolgograd,
        Self::IndianAntananarivo,
        Self::IndianComoro,
        Self::IndianMayotte,
        Self::AfricaBlantyre,
        Self::AfricaBujumbura,
        Self::AfricaCairo,
        Self::AfricaGaborone,
        Self::AfricaHarare,
        Self::AfricaJohannesburg,
        Self::AfricaJuba,
        Self::AfricaKhartoum,
        Self::AfricaKigali,
        Self::AfricaLubumbashi,
        Self::AfricaLusaka,
        Self::AfricaMaputo,
        Self::AfricaMaseru,
        Self::AfricaMbabane,
        Self::AfricaTripoli,
        Self::AfricaWindhoek,
        Self::AsiaBeirut,
        Self::AsiaFamagusta,
        Self::AsiaGaza,
        Self::AsiaHebron,
        Self::AsiaJerusalem,
        Self::AsiaNicosia,
        Self::EuropeAthens,
        Self::EuropeBucharest,
        Self::EuropeChisinau,
        Self::EuropeHelsinki,
        Self::EuropeKaliningrad,
        Self::EuropeKyiv,
        Self::EuropeMariehamn,
        Self::EuropeRiga,
        Self::EuropeSofia,
        Self::EuropeTallinn,
        Self::EuropeUzhgorod,
        Self::EuropeVilnius,
        Self::EuropeZaporozhye,
        Self::AfricaAlgiers,
        Self::AfricaBangui,
        Self::AfricaBrazzaville,
        Self::AfricaCeuta,
        Self::AfricaDouala,
        Self::AfricaKinshasa,
        Self::AfricaLagos,
        Self::AfricaLibreville,
        Self::AfricaLuanda,
        Self::AfricaMalabo,
        Self::AfricaNdjamena,
        Self::AfricaNiamey,
        Self::AfricaPortoNovo,
        Self::AfricaTunis,
        Self::ArcticLongyearbyen,
        Self::EuropeAmsterdam,
        Self::EuropeAndorra,
        Self::EuropeBelgrade,
        Self::EuropeBerlin,
        Self::EuropeBratislava,
        Self::EuropeBrussels,
        Self::EuropeBudapest,
        Self::EuropeBusingen,
        Self::EuropeCopenhagen,
        Self::EuropeGibraltar,
        Self::EuropeLjubljana,
        Self::EuropeLuxembourg,
        Self::EuropeMadrid,
        Self::EuropeMalta,
        Self::EuropeMonaco,
        Self::EuropeOslo,
        Self::EuropeParis,
        Self::EuropePodgorica,
        Self::EuropePrague,
        Self::EuropeRome,
        Self::EuropeSanMarino,
        Self::EuropeSarajevo,
        Self::EuropeSkopje,
        Self::EuropeStockholm,
        Self::EuropeTirane,
        Self::EuropeVaduz,
        Self::EuropeVatican,
        Self::EuropeVienna,
        Self::EuropeWarsaw,
        Self::EuropeZagreb,
        Self::EuropeZurich,
        Self::AfricaAbidjan,
        Self::AfricaAccra,
        Self::AfricaBamako,
        Self::AfricaBanjul,
        Self::AfricaBissau,
        Self::AfricaCasablanca,
        Self::AfricaConakry,
        Self::AfricaDakar,
        Self::AfricaElAaiun,
        Self::AfricaFreetown,
        Self::AfricaLome,
        Self::AfricaMonrovia,
        Self::AfricaNouakchott,
        Self::AfricaOuagadougou,
        Self::AfricaSaoTome,
        Self::AmericaDanmarkshavn,
        Self::AntarcticaTroll,
        Self::AtlanticCanary,
        Self::AtlanticFaroe,
        Self::AtlanticMadeira,
        Self::AtlanticReykjavik,
        Self::AtlanticStHelena,
        Self::EuropeDublin,
        Self::EuropeGuernsey,
        Self::EuropeIsleOfMan,
        Self::EuropeJersey,
        Self::EuropeLisbon,
        Self::EuropeLondon,
        Self::GMT,
        Self::AtlanticAzores,
        Self::AtlanticCapeVerde,
        Self::AmericaNoronha,
        Self::AmericaNuuk,
        Self::AmericaScoresbysund,
        Self::AtlanticSouthGeorgia,
        Self::AmericaAraguaina,
        Self::AmericaArgentinaBuenosAires,
        Self::AmericaArgentinaCatamarca,
        Self::AmericaArgentinaCordoba,
        Self::AmericaArgentinaJujuy,
        Self::AmericaArgentinaLaRioja,
        Self::AmericaArgentinaMendoza,
        Self::AmericaArgentinaRioGallegos,
        Self::AmericaArgentinaSalta,
        Self::AmericaArgentinaSanJuan,
        Self::AmericaArgentinaSanLuis,
        Self::AmericaArgentinaTucuman,
        Self::AmericaArgentinaUshuaia,
        Self::AmericaAsuncion,
        Self::AmericaBahia,
        Self::AmericaBelem,
        Self::AmericaCayenne,
        Self::AmericaCoyhaique,
        Self::AmericaFortaleza,
        Self::AmericaMaceio,
        Self::AmericaMiquelon,
        Self::AmericaMontevideo,
        Self::AmericaParamaribo,
        Self::AmericaPuntaArenas,
        Self::AmericaRecife,
        Self::AmericaSantarem,
        Self::AmericaSantiago,
        Self::AmericaSaoPaulo,
        Self::AntarcticaPalmer,
        Self::AntarcticaRothera,
        Self::AtlanticStanley,
        Self::AmericaStJohns,
        Self::AmericaAnguilla,
        Self::AmericaAntigua,
        Self::AmericaAruba,
        Self::AmericaBarbados,
        Self::AmericaBlancSablon,
        Self::AmericaBoaVista,
        Self::AmericaCampoGrande,
        Self::AmericaCaracas,
        Self::AmericaCuiaba,
        Self::AmericaCuracao,
        Self::AmericaDominica,
        Self::AmericaGlaceBay,
        Self::AmericaGooseBay,
        Self::AmericaGrenada,
        Self::AmericaGuadeloupe,
        Self::AmericaGuyana,
        Self::AmericaHalifax,
        Self::AmericaKralendijk,
        Self::AmericaLaPaz,
        Self::AmericaLowerPrinces,
        Self::AmericaManaus,
        Self::AmericaMarigot,
        Self::AmericaMartinique,
        Self::AmericaMoncton,
        Self::AmericaMontserrat,
        Self::AmericaPortOfSpain,
        Self::AmericaPortoVelho,
        Self::AmericaPuertoRico,
        Self::AmericaSantoDomingo,
        Self::AmericaStBarthelemy,
        Self::AmericaStKitts,
        Self::AmericaStLucia,
        Self::AmericaStThomas,
        Self::AmericaStVincent,
        Self::AmericaThule,
        Self::AmericaTortola,
        Self::AtlanticBermuda,
        Self::AmericaBogota,
        Self::AmericaCancun,
        Self::AmericaCayman,
        Self::AmericaCoralHarbour,
        Self::AmericaDetroit,
        Self::AmericaEirunepe,
        Self::AmericaGrandTurk,
        Self::AmericaGuayaquil,
        Self::AmericaIndianaIndianapolis,
        Self::AmericaIndianaMarengo,
        Self::AmericaIndianaPetersburg,
        Self::AmericaIndianaVevay,
        Self::AmericaIndianaVincennes,
        Self::AmericaIndianaWinamac,
        Self::AmericaIqaluit,
        Self::AmericaJamaica,
        Self::AmericaKentuckyLouisville,
        Self::AmericaKentuckyMonticello,
        Self::AmericaLima,
        Self::AmericaMontreal,
        Self::AmericaNassau,
        Self::AmericaNewYork,
        Self::AmericaNipigon,
        Self::AmericaPanama,
        Self::AmericaPangnirtung,
        Self::AmericaPortAuPrince,
        Self::AmericaRainyRiver,
        Self::AmericaRioBranco,
        Self::AmericaThunderBay,
        Self::AmericaToronto,
        Self::AmericaWinnipeg,
        Self::PacificEaster,
        Self::AmericaBahiaBanderas,
        Self::AmericaBelize,
        Self::AmericaChicago,
        Self::AmericaChihuahua,
        Self::AmericaCostaRica,
        Self::AmericaEdmonton,
        Self::AmericaElSalvador,
        Self::AmericaGuatemala,
        Self::AmericaIndianaKnox,
        Self::AmericaIndianaTellCity,
        Self::AmericaInuvik,
        Self::AmericaManagua,
        Self::AmericaMatamoros,
        Self::AmericaMenominee,
        Self::AmericaMerida,
        Self::AmericaMexicoCity,
        Self::AmericaMonterrey,
        Self::AmericaNorthDakotaBeulah,
        Self::AmericaNorthDakotaCenter,
        Self::AmericaNorthDakotaNewSalem,
        Self::AmericaOjinaga,
        Self::AmericaRankinInlet,
        Self::AmericaRegina,
        Self::AmericaResolute,
        Self::AmericaSwiftCurrent,
        Self::AmericaTegucigalpa,
        Self::AmericaYellowknife,
        Self::PacificGalapagos,
        Self::AmericaBoise,
        Self::AmericaCambridgeBay,
        Self::AmericaCiudadJuarez,
        Self::AmericaCreston,
        Self::AmericaDawson,
        Self::AmericaDawsonCreek,
        Self::AmericaDenver,
        Self::AmericaFortNelson,
        Self::AmericaHermosillo,
        Self::AmericaMazatlan,
        Self::AmericaPhoenix,
        Self::AmericaVancouver,
        Self::AmericaWhitehorse,
        Self::AmericaLosAngeles,
        Self::AmericaSantaIsabel,
        Self::AmericaTijuana,
        Self::PacificPitcairn,
        Self::AmericaAnchorage,
        Self::AmericaJuneau,
        Self::AmericaMetlakatla,
        Self::AmericaNome,
        Self::AmericaSitka,
        Self::AmericaYakutat,
        Self::PacificGambier,
        Self::PacificMarquesas,
        Self::AmericaAdak,
        Self::PacificHonolulu,
        Self::PacificJohnston,
        Self::PacificRarotonga,
        Self::PacificTahiti,
        Self::PacificMidway,
        Self::PacificNiue,
        Self::PacificPagoPago,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::PacificKiritimati => "Pacific/Kiritimati",
            Self::PacificChatham => "Pacific/Chatham",
            Self::AntarcticaMcMurdo => "Antarctica/McMurdo",
            Self::PacificApia => "Pacific/Apia",
            Self::PacificAuckland => "Pacific/Auckland",
            Self::PacificFakaofo => "Pacific/Fakaofo",
            Self::PacificKanton => "Pacific/Kanton",
            Self::PacificTongatapu => "Pacific/Tongatapu",
            Self::AsiaAnadyr => "Asia/Anadyr",
            Self::AsiaKamchatka => "Asia/Kamchatka",
            Self::PacificFiji => "Pacific/Fiji",
            Self::PacificFunafuti => "Pacific/Funafuti",
            Self::PacificKwajalein => "Pacific/Kwajalein",
            Self::PacificMajuro => "Pacific/Majuro",
            Self::PacificNauru => "Pacific/Nauru",
            Self::PacificNorfolk => "Pacific/Norfolk",
            Self::PacificTarawa => "Pacific/Tarawa",
            Self::PacificWake => "Pacific/Wake",
            Self::PacificWallis => "Pacific/Wallis",
            Self::AntarcticaMacquarie => "Antarctica/Macquarie",
            Self::AsiaMagadan => "Asia/Magadan",
            Self::AsiaSakhalin => "Asia/Sakhalin",
            Self::AsiaSrednekolymsk => "Asia/Srednekolymsk",
            Self::AustraliaCurrie => "Australia/Currie",
            Self::AustraliaHobart => "Australia/Hobart",
            Self::AustraliaLordHowe => "Australia/Lord_Howe",
            Self::AustraliaMelbourne => "Australia/Melbourne",
            Self::AustraliaSydney => "Australia/Sydney",
            Self::PacificBougainville => "Pacific/Bougainville",
            Self::PacificEfate => "Pacific/Efate",
            Self::PacificGuadalcanal => "Pacific/Guadalcanal",
            Self::PacificKosrae => "Pacific/Kosrae",
            Self::PacificNoumea => "Pacific/Noumea",
            Self::PacificPohnpei => "Pacific/Pohnpei",
            Self::AustraliaAdelaide => "Australia/Adelaide",
            Self::AustraliaBrokenHill => "Australia/Broken_Hill",
            Self::AntarcticaDumontDUrville => "Antarctica/DumontDUrville",
            Self::AsiaUstNera => "Asia/Ust-Nera",
            Self::AsiaVladivostok => "Asia/Vladivostok",
            Self::AustraliaBrisbane => "Australia/Brisbane",
            Self::AustraliaLindeman => "Australia/Lindeman",
            Self::PacificGuam => "Pacific/Guam",
            Self::PacificPortMoresby => "Pacific/Port_Moresby",
            Self::PacificSaipan => "Pacific/Saipan",
            Self::PacificTruk => "Pacific/Truk",
            Self::AustraliaDarwin => "Australia/Darwin",
            Self::AsiaChita => "Asia/Chita",
            Self::AsiaDili => "Asia/Dili",
            Self::AsiaJayapura => "Asia/Jayapura",
            Self::AsiaKhandyga => "Asia/Khandyga",
            Self::AsiaSeoul => "Asia/Seoul",
            Self::AsiaTokyo => "Asia/Tokyo",
            Self::AsiaYakutsk => "Asia/Yakutsk",
            Self::PacificPalau => "Pacific/Palau",
            Self::AustraliaEucla => "Australia/Eucla",
            Self::AntarcticaCasey => "Antarctica/Casey",
            Self::AsiaBrunei => "Asia/Brunei",
            Self::AsiaChoibalsan => "Asia/Choibalsan",
            Self::AsiaHongKong => "Asia/Hong_Kong",
            Self::AsiaIrkutsk => "Asia/Irkutsk",
            Self::AsiaKualaLumpur => "Asia/Kuala_Lumpur",
            Self::AsiaKuching => "Asia/Kuching",
            Self::AsiaMacau => "Asia/Macau",
            Self::AsiaMakassar => "Asia/Makassar",
            Self::AsiaManila => "Asia/Manila",
            Self::AsiaShanghai => "Asia/Shanghai",
            Self::AsiaSingapore => "Asia/Singapore",
            Self::AsiaTaipei => "Asia/Taipei",
            Self::AsiaUlaanbaatar => "Asia/Ulaanbaatar",
            Self::AustraliaPerth => "Australia/Perth",
            Self::AntarcticaDavis => "Antarctica/Davis",
            Self::AsiaBangkok => "Asia/Bangkok",
            Self::AsiaBarnaul => "Asia/Barnaul",
            Self::AsiaHoChiMinh => "Asia/Ho_Chi_Minh",
            Self::AsiaHovd => "Asia/Hovd",
            Self::AsiaJakarta => "Asia/Jakarta",
            Self::AsiaKrasnoyarsk => "Asia/Krasnoyarsk",
            Self::AsiaNovokuznetsk => "Asia/Novokuznetsk",
            Self::AsiaNovosibirsk => "Asia/Novosibirsk",
            Self::AsiaPhnomPenh => "Asia/Phnom_Penh",
            Self::AsiaPontianak => "Asia/Pontianak",
            Self::AsiaTomsk => "Asia/Tomsk",
            Self::AsiaVientiane => "Asia/Vientiane",
            Self::IndianChristmas => "Indian/Christmas",
            Self::AsiaYangon => "Asia/Yangon",
            Self::IndianCocos => "Indian/Cocos",
            Self::AsiaBishkek => "Asia/Bishkek",
            Self::AsiaDhaka => "Asia/Dhaka",
            Self::AsiaOmsk => "Asia/Omsk",
            Self::AsiaThimphu => "Asia/Thimphu",
            Self::AsiaUrumqi => "Asia/Urumqi",
            Self::IndianChagos => "Indian/Chagos",
            Self::AsiaKathmandu => "Asia/Kathmandu",
            Self::AsiaColombo => "Asia/Colombo",
            Self::AsiaKolkata => "Asia/Kolkata",
            Self::AntarcticaMawson => "Antarctica/Mawson",
            Self::AntarcticaVostok => "Antarctica/Vostok",
            Self::AsiaAlmaty => "Asia/Almaty",
            Self::AsiaAqtau => "Asia/Aqtau",
            Self::AsiaAqtobe => "Asia/Aqtobe",
            Self::AsiaAshgabat => "Asia/Ashgabat",
            Self::AsiaAtyrau => "Asia/Atyrau",
            Self::AsiaDushanbe => "Asia/Dushanbe",
            Self::AsiaKarachi => "Asia/Karachi",
            Self::AsiaOral => "Asia/Oral",
            Self::AsiaQostanay => "Asia/Qostanay",
            Self::AsiaQyzylorda => "Asia/Qyzylorda",
            Self::AsiaSamarkand => "Asia/Samarkand",
            Self::AsiaTashkent => "Asia/Tashkent",
            Self::AsiaYekaterinburg => "Asia/Yekaterinburg",
            Self::IndianKerguelen => "Indian/Kerguelen",
            Self::IndianMaldives => "Indian/Maldives",
            Self::AsiaKabul => "Asia/Kabul",
            Self::AsiaBaku => "Asia/Baku",
            Self::AsiaDubai => "Asia/Dubai",
            Self::AsiaMuscat => "Asia/Muscat",
            Self::AsiaTbilisi => "Asia/Tbilisi",
            Self::AsiaYerevan => "Asia/Yerevan",
            Self::EuropeAstrakhan => "Europe/Astrakhan",
            Self::EuropeSamara => "Europe/Samara",
            Self::EuropeSaratov => "Europe/Saratov",
            Self::EuropeUlyanovsk => "Europe/Ulyanovsk",
            Self::IndianMahe => "Indian/Mahe",
            Self::IndianMauritius => "Indian/Mauritius",
            Self::IndianReunion => "Indian/Reunion",
            Self::AfricaAddisAbaba => "Africa/Addis_Ababa",
            Self::AfricaAsmera => "Africa/Asmera",
            Self::AfricaDarEsSalaam => "Africa/Dar_es_Salaam",
            Self::AfricaDjibouti => "Africa/Djibouti",
            Self::AfricaKampala => "Africa/Kampala",
            Self::AfricaMogadishu => "Africa/Mogadishu",
            Self::AfricaNairobi => "Africa/Nairobi",
            Self::AntarcticaSyowa => "Antarctica/Syowa",
            Self::AsiaAden => "Asia/Aden",
            Self::AsiaAmman => "Asia/Amman",
            Self::AsiaBaghdad => "Asia/Baghdad",
            Self::AsiaBahrain => "Asia/Bahrain",
            Self::AsiaKuwait => "Asia/Kuwait",
            Self::AsiaQatar => "Asia/Qatar",
            Self::AsiaRiyadh => "Asia/Riyadh",
            Self::EuropeIstanbul => "Europe/Istanbul",
            Self::EuropeKirov => "Europe/Kirov",
            Self::EuropeMinsk => "Europe/Minsk",
            Self::EuropeMoscow => "Europe/Moscow",
            Self::EuropeVolgograd => "Europe/Volgograd",
            Self::IndianAntananarivo => "Indian/Antananarivo",
            Self::IndianComoro => "Indian/Comoro",
            Self::IndianMayotte => "Indian/Mayotte",
            Self::AfricaBlantyre => "Africa/Blantyre",
            Self::AfricaBujumbura => "Africa/Bujumbura",
            Self::AfricaCairo => "Africa/Cairo",
            Self::AfricaGaborone => "Africa/Gaborone",
            Self::AfricaHarare => "Africa/Harare",
            Self::AfricaJohannesburg => "Africa/Johannesburg",
            Self::AfricaJuba => "Africa/Juba",
            Self::AfricaKhartoum => "Africa/Khartoum",
            Self::AfricaKigali => "Africa/Kigali",
            Self::AfricaLubumbashi => "Africa/Lubumbashi",
            Self::AfricaLusaka => "Africa/Lusaka",
            Self::AfricaMaputo => "Africa/Maputo",
            Self::AfricaMaseru => "Africa/Maseru",
            Self::AfricaMbabane => "Africa/Mbabane",
            Self::AfricaTripoli => "Africa/Tripoli",
            Self::AfricaWindhoek => "Africa/Windhoek",
            Self::AsiaBeirut => "Asia/Beirut",
            Self::AsiaFamagusta => "Asia/Famagusta",
            Self::AsiaGaza => "Asia/Gaza",
            Self::AsiaHebron => "Asia/Hebron",
            Self::AsiaJerusalem => "Asia/Jerusalem",
            Self::AsiaNicosia => "Asia/Nicosia",
            Self::EuropeAthens => "Europe/Athens",
            Self::EuropeBucharest => "Europe/Bucharest",
            Self::EuropeChisinau => "Europe/Chisinau",
            Self::EuropeHelsinki => "Europe/Helsinki",
            Self::EuropeKaliningrad => "Europe/Kaliningrad",
            Self::EuropeKyiv => "Europe/Kyiv",
            Self::EuropeMariehamn => "Europe/Mariehamn",
            Self::EuropeRiga => "Europe/Riga",
            Self::EuropeSofia => "Europe/Sofia",
            Self::EuropeTallinn => "Europe/Tallinn",
            Self::EuropeUzhgorod => "Europe/Uzhgorod",
            Self::EuropeVilnius => "Europe/Vilnius",
            Self::EuropeZaporozhye => "Europe/Zaporozhye",
            Self::AfricaAlgiers => "Africa/Algiers",
            Self::AfricaBangui => "Africa/Bangui",
            Self::AfricaBrazzaville => "Africa/Brazzaville",
            Self::AfricaCeuta => "Africa/Ceuta",
            Self::AfricaDouala => "Africa/Douala",
            Self::AfricaKinshasa => "Africa/Kinshasa",
            Self::AfricaLagos => "Africa/Lagos",
            Self::AfricaLibreville => "Africa/Libreville",
            Self::AfricaLuanda => "Africa/Luanda",
            Self::AfricaMalabo => "Africa/Malabo",
            Self::AfricaNdjamena => "Africa/Ndjamena",
            Self::AfricaNiamey => "Africa/Niamey",
            Self::AfricaPortoNovo => "Africa/Porto-Novo",
            Self::AfricaTunis => "Africa/Tunis",
            Self::ArcticLongyearbyen => "Arctic/Longyearbyen",
            Self::EuropeAmsterdam => "Europe/Amsterdam",
            Self::EuropeAndorra => "Europe/Andorra",
            Self::EuropeBelgrade => "Europe/Belgrade",
            Self::EuropeBerlin => "Europe/Berlin",
            Self::EuropeBratislava => "Europe/Bratislava",
            Self::EuropeBrussels => "Europe/Brussels",
            Self::EuropeBudapest => "Europe/Budapest",
            Self::EuropeBusingen => "Europe/Busingen",
            Self::EuropeCopenhagen => "Europe/Copenhagen",
            Self::EuropeGibraltar => "Europe/Gibraltar",
            Self::EuropeLjubljana => "Europe/Ljubljana",
            Self::EuropeLuxembourg => "Europe/Luxembourg",
            Self::EuropeMadrid => "Europe/Madrid",
            Self::EuropeMalta => "Europe/Malta",
            Self::EuropeMonaco => "Europe/Monaco",
            Self::EuropeOslo => "Europe/Oslo",
            Self::EuropeParis => "Europe/Paris",
            Self::EuropePodgorica => "Europe/Podgorica",
            Self::EuropePrague => "Europe/Prague",
            Self::EuropeRome => "Europe/Rome",
            Self::EuropeSanMarino => "Europe/San_Marino",
            Self::EuropeSarajevo => "Europe/Sarajevo",
            Self::EuropeSkopje => "Europe/Skopje",
            Self::EuropeStockholm => "Europe/Stockholm",
            Self::EuropeTirane => "Europe/Tirane",
            Self::EuropeVaduz => "Europe/Vaduz",
            Self::EuropeVatican => "Europe/Vatican",
            Self::EuropeVienna => "Europe/Vienna",
            Self::EuropeWarsaw => "Europe/Warsaw",
            Self::EuropeZagreb => "Europe/Zagreb",
            Self::EuropeZurich => "Europe/Zurich",
            Self::AfricaAbidjan => "Africa/Abidjan",
            Self::AfricaAccra => "Africa/Accra",
            Self::AfricaBamako => "Africa/Bamako",
            Self::AfricaBanjul => "Africa/Banjul",
            Self::AfricaBissau => "Africa/Bissau",
            Self::AfricaCasablanca => "Africa/Casablanca",
            Self::AfricaConakry => "Africa/Conakry",
            Self::AfricaDakar => "Africa/Dakar",
            Self::AfricaElAaiun => "Africa/El_Aaiun",
            Self::AfricaFreetown => "Africa/Freetown",
            Self::AfricaLome => "Africa/Lome",
            Self::AfricaMonrovia => "Africa/Monrovia",
            Self::AfricaNouakchott => "Africa/Nouakchott",
            Self::AfricaOuagadougou => "Africa/Ouagadougou",
            Self::AfricaSaoTome => "Africa/Sao_Tome",
            Self::AmericaDanmarkshavn => "America/Danmarkshavn",
            Self::AntarcticaTroll => "Antarctica/Troll",
            Self::AtlanticCanary => "Atlantic/Canary",
            Self::AtlanticFaroe => "Atlantic/Faroe",
            Self::AtlanticMadeira => "Atlantic/Madeira",
            Self::AtlanticReykjavik => "Atlantic/Reykjavik",
            Self::AtlanticStHelena => "Atlantic/St_Helena",
            Self::EuropeDublin => "Europe/Dublin",
            Self::EuropeGuernsey => "Europe/Guernsey",
            Self::EuropeIsleOfMan => "Europe/Isle_of_Man",
            Self::EuropeJersey => "Europe/Jersey",
            Self::EuropeLisbon => "Europe/Lisbon",
            Self::EuropeLondon => "Europe/London",
            Self::GMT => "GMT",
            Self::AtlanticAzores => "Atlantic/Azores",
            Self::AtlanticCapeVerde => "Atlantic/Cape_Verde",
            Self::AmericaNoronha => "America/Noronha",
            Self::AmericaNuuk => "America/Nuuk",
            Self::AmericaScoresbysund => "America/Scoresbysund",
            Self::AtlanticSouthGeorgia => "Atlantic/South_Georgia",
            Self::AmericaAraguaina => "America/Araguaina",
            Self::AmericaArgentinaBuenosAires => "America/Argentina/Buenos_Aires",
            Self::AmericaArgentinaCatamarca => "America/Argentina/Catamarca",
            Self::AmericaArgentinaCordoba => "America/Argentina/Cordoba",
            Self::AmericaArgentinaJujuy => "America/Argentina/Jujuy",
            Self::AmericaArgentinaLaRioja => "America/Argentina/La_Rioja",
            Self::AmericaArgentinaMendoza => "America/Argentina/Mendoza",
            Self::AmericaArgentinaRioGallegos => "America/Argentina/Rio_Gallegos",
            Self::AmericaArgentinaSalta => "America/Argentina/Salta",
            Self::AmericaArgentinaSanJuan => "America/Argentina/San_Juan",
            Self::AmericaArgentinaSanLuis => "America/Argentina/San_Luis",
            Self::AmericaArgentinaTucuman => "America/Argentina/Tucuman",
            Self::AmericaArgentinaUshuaia => "America/Argentina/Ushuaia",
            Self::AmericaAsuncion => "America/Asuncion",
            Self::AmericaBahia => "America/Bahia",
            Self::AmericaBelem => "America/Belem",
            Self::AmericaCayenne => "America/Cayenne",
            Self::AmericaCoyhaique => "America/Coyhaique",
            Self::AmericaFortaleza => "America/Fortaleza",
            Self::AmericaMaceio => "America/Maceio",
            Self::AmericaMiquelon => "America/Miquelon",
            Self::AmericaMontevideo => "America/Montevideo",
            Self::AmericaParamaribo => "America/Paramaribo",
            Self::AmericaPuntaArenas => "America/Punta_Arenas",
            Self::AmericaRecife => "America/Recife",
            Self::AmericaSantarem => "America/Santarem",
            Self::AmericaSantiago => "America/Santiago",
            Self::AmericaSaoPaulo => "America/Sao_Paulo",
            Self::AntarcticaPalmer => "Antarctica/Palmer",
            Self::AntarcticaRothera => "Antarctica/Rothera",
            Self::AtlanticStanley => "Atlantic/Stanley",
            Self::AmericaStJohns => "America/St_Johns",
            Self::AmericaAnguilla => "America/Anguilla",
            Self::AmericaAntigua => "America/Antigua",
            Self::AmericaAruba => "America/Aruba",
            Self::AmericaBarbados => "America/Barbados",
            Self::AmericaBlancSablon => "America/Blanc-Sablon",
            Self::AmericaBoaVista => "America/Boa_Vista",
            Self::AmericaCampoGrande => "America/Campo_Grande",
            Self::AmericaCaracas => "America/Caracas",
            Self::AmericaCuiaba => "America/Cuiaba",
            Self::AmericaCuracao => "America/Curacao",
            Self::AmericaDominica => "America/Dominica",
            Self::AmericaGlaceBay => "America/Glace_Bay",
            Self::AmericaGooseBay => "America/Goose_Bay",
            Self::AmericaGrenada => "America/Grenada",
            Self::AmericaGuadeloupe => "America/Guadeloupe",
            Self::AmericaGuyana => "America/Guyana",
            Self::AmericaHalifax => "America/Halifax",
            Self::AmericaKralendijk => "America/Kralendijk",
            Self::AmericaLaPaz => "America/La_Paz",
            Self::AmericaLowerPrinces => "America/Lower_Princes",
            Self::AmericaManaus => "America/Manaus",
            Self::AmericaMarigot => "America/Marigot",
            Self::AmericaMartinique => "America/Martinique",
            Self::AmericaMoncton => "America/Moncton",
            Self::AmericaMontserrat => "America/Montserrat",
            Self::AmericaPortOfSpain => "America/Port_of_Spain",
            Self::AmericaPortoVelho => "America/Porto_Velho",
            Self::AmericaPuertoRico => "America/Puerto_Rico",
            Self::AmericaSantoDomingo => "America/Santo_Domingo",
            Self::AmericaStBarthelemy => "America/St_Barthelemy",
            Self::AmericaStKitts => "America/St_Kitts",
            Self::AmericaStLucia => "America/St_Lucia",
            Self::AmericaStThomas => "America/St_Thomas",
            Self::AmericaStVincent => "America/St_Vincent",
            Self::AmericaThule => "America/Thule",
            Self::AmericaTortola => "America/Tortola",
            Self::AtlanticBermuda => "Atlantic/Bermuda",
            Self::AmericaBogota => "America/Bogota",
            Self::AmericaCancun => "America/Cancun",
            Self::AmericaCayman => "America/Cayman",
            Self::AmericaCoralHarbour => "America/Coral_Harbour",
            Self::AmericaDetroit => "America/Detroit",
            Self::AmericaEirunepe => "America/Eirunepe",
            Self::AmericaGrandTurk => "America/Grand_Turk",
            Self::AmericaGuayaquil => "America/Guayaquil",
            Self::AmericaIndianaIndianapolis => "America/Indiana/Indianapolis",
            Self::AmericaIndianaMarengo => "America/Indiana/Marengo",
            Self::AmericaIndianaPetersburg => "America/Indiana/Petersburg",
            Self::AmericaIndianaVevay => "America/Indiana/Vevay",
            Self::AmericaIndianaVincennes => "America/Indiana/Vincennes",
            Self::AmericaIndianaWinamac => "America/Indiana/Winamac",
            Self::AmericaIqaluit => "America/Iqaluit",
            Self::AmericaJamaica => "America/Jamaica",
            Self::AmericaKentuckyLouisville => "America/Kentucky/Louisville",
            Self::AmericaKentuckyMonticello => "America/Kentucky/Monticello",
            Self::AmericaLima => "America/Lima",
            Self::AmericaMontreal => "America/Montreal",
            Self::AmericaNassau => "America/Nassau",
            Self::AmericaNewYork => "America/New_York",
            Self::AmericaNipigon => "America/Nipigon",
            Self::AmericaPanama => "America/Panama",
            Self::AmericaPangnirtung => "America/Pangnirtung",
            Self::AmericaPortAuPrince => "America/Port-au-Prince",
            Self::AmericaRainyRiver => "America/Rainy_River",
            Self::AmericaRioBranco => "America/Rio_Branco",
            Self::AmericaThunderBay => "America/Thunder_Bay",
            Self::AmericaToronto => "America/Toronto",
            Self::AmericaWinnipeg => "America/Winnipeg",
            Self::PacificEaster => "Pacific/Easter",
            Self::AmericaBahiaBanderas => "America/Bahia_Banderas",
            Self::AmericaBelize => "America/Belize",
            Self::AmericaChicago => "America/Chicago",
            Self::AmericaChihuahua => "America/Chihuahua",
            Self::AmericaCostaRica => "America/Costa_Rica",
            Self::AmericaEdmonton => "America/Edmonton",
            Self::AmericaElSalvador => "America/El_Salvador",
            Self::AmericaGuatemala => "America/Guatemala",
            Self::AmericaIndianaKnox => "America/Indiana/Knox",
            Self::AmericaIndianaTellCity => "America/Indiana/Tell_City",
            Self::AmericaInuvik => "America/Inuvik",
            Self::AmericaManagua => "America/Managua",
            Self::AmericaMatamoros => "America/Matamoros",
            Self::AmericaMenominee => "America/Menominee",
            Self::AmericaMerida => "America/Merida",
            Self::AmericaMexicoCity => "America/Mexico_City",
            Self::AmericaMonterrey => "America/Monterrey",
            Self::AmericaNorthDakotaBeulah => "America/North_Dakota/Beulah",
            Self::AmericaNorthDakotaCenter => "America/North_Dakota/Center",
            Self::AmericaNorthDakotaNewSalem => "America/North_Dakota/New_Salem",
            Self::AmericaOjinaga => "America/Ojinaga",
            Self::AmericaRankinInlet => "America/Rankin_Inlet",
            Self::AmericaRegina => "America/Regina",
            Self::AmericaResolute => "America/Resolute",
            Self::AmericaSwiftCurrent => "America/Swift_Current",
            Self::AmericaTegucigalpa => "America/Tegucigalpa",
            Self::AmericaYellowknife => "America/Yellowknife",
            Self::PacificGalapagos => "Pacific/Galapagos",
            Self::AmericaBoise => "America/Boise",
            Self::AmericaCambridgeBay => "America/Cambridge_Bay",
            Self::AmericaCiudadJuarez => "America/Ciudad_Juarez",
            Self::AmericaCreston => "America/Creston",
            Self::AmericaDawson => "America/Dawson",
            Self::AmericaDawsonCreek => "America/Dawson_Creek",
            Self::AmericaDenver => "America/Denver",
            Self::AmericaFortNelson => "America/Fort_Nelson",
            Self::AmericaHermosillo => "America/Hermosillo",
            Self::AmericaMazatlan => "America/Mazatlan",
            Self::AmericaPhoenix => "America/Phoenix",
            Self::AmericaVancouver => "America/Vancouver",
            Self::AmericaWhitehorse => "America/Whitehorse",
            Self::AmericaLosAngeles => "America/Los_Angeles",
            Self::AmericaSantaIsabel => "America/Santa_Isabel",
            Self::AmericaTijuana => "America/Tijuana",
            Self::PacificPitcairn => "Pacific/Pitcairn",
            Self::AmericaAnchorage => "America/Anchorage",
            Self::AmericaJuneau => "America/Juneau",
            Self::AmericaMetlakatla => "America/Metlakatla",
            Self::AmericaNome => "America/Nome",
            Self::AmericaSitka => "America/Sitka",
            Self::AmericaYakutat => "America/Yakutat",
            Self::PacificGambier => "Pacific/Gambier",
            Self::PacificMarquesas => "Pacific/Marquesas",
            Self::AmericaAdak => "America/Adak",
            Self::PacificHonolulu => "Pacific/Honolulu",
            Self::PacificJohnston => "Pacific/Johnston",
            Self::PacificRarotonga => "Pacific/Rarotonga",
            Self::PacificTahiti => "Pacific/Tahiti",
            Self::PacificMidway => "Pacific/Midway",
            Self::PacificNiue => "Pacific/Niue",
            Self::PacificPagoPago => "Pacific/Pago_Pago",
        }
    }
}

/// A value of `Organization.LanguageLocaleKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationLanguageLocaleKeyValue {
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
    /// `hu`.
    #[serde(rename = "hu")]
    Hu,
    /// `pl`.
    #[serde(rename = "pl")]
    Pl,
    /// `cs`.
    #[serde(rename = "cs")]
    Cs,
    /// `tr`.
    #[serde(rename = "tr")]
    Tr,
    /// `in`.
    #[serde(rename = "in")]
    In,
    /// `ro`.
    #[serde(rename = "ro")]
    Ro,
    /// `vi`.
    #[serde(rename = "vi")]
    Vi,
    /// `uk`.
    #[serde(rename = "uk")]
    Uk,
    /// `iw`.
    #[serde(rename = "iw")]
    Iw,
    /// `el`.
    #[serde(rename = "el")]
    El,
    /// `bg`.
    #[serde(rename = "bg")]
    Bg,
    /// `en_GB`.
    #[serde(rename = "en_GB")]
    EnGB,
    /// `ar`.
    #[serde(rename = "ar")]
    Ar,
    /// `sk`.
    #[serde(rename = "sk")]
    Sk,
    /// `pt_PT`.
    #[serde(rename = "pt_PT")]
    PtPT,
    /// `hr`.
    #[serde(rename = "hr")]
    Hr,
    /// `sl`.
    #[serde(rename = "sl")]
    Sl,
    /// `fr_CA`.
    #[serde(rename = "fr_CA")]
    FrCA,
    /// `ka`.
    #[serde(rename = "ka")]
    Ka,
    /// `sr`.
    #[serde(rename = "sr")]
    Sr,
    /// `sh`.
    #[serde(rename = "sh")]
    Sh,
    /// `en_AU`.
    #[serde(rename = "en_AU")]
    EnAU,
    /// `en_MY`.
    #[serde(rename = "en_MY")]
    EnMY,
    /// `en_IN`.
    #[serde(rename = "en_IN")]
    EnIN,
    /// `en_PH`.
    #[serde(rename = "en_PH")]
    EnPH,
    /// `en_CA`.
    #[serde(rename = "en_CA")]
    EnCA,
    /// `ro_MD`.
    #[serde(rename = "ro_MD")]
    RoMD,
    /// `bs`.
    #[serde(rename = "bs")]
    Bs,
    /// `mk`.
    #[serde(rename = "mk")]
    Mk,
    /// `lv`.
    #[serde(rename = "lv")]
    Lv,
    /// `lt`.
    #[serde(rename = "lt")]
    Lt,
    /// `et`.
    #[serde(rename = "et")]
    Et,
    /// `sq`.
    #[serde(rename = "sq")]
    Sq,
    /// `sh_ME`.
    #[serde(rename = "sh_ME")]
    ShME,
    /// `mt`.
    #[serde(rename = "mt")]
    Mt,
    /// `ga`.
    #[serde(rename = "ga")]
    Ga,
    /// `eu`.
    #[serde(rename = "eu")]
    Eu,
    /// `cy`.
    #[serde(rename = "cy")]
    Cy,
    /// `is`.
    #[serde(rename = "is")]
    Is,
    /// `cac`.
    #[serde(rename = "cac")]
    Cac,
    /// `quc`.
    #[serde(rename = "quc")]
    Quc,
    /// `cak`.
    #[serde(rename = "cak")]
    Cak,
    /// `ms`.
    #[serde(rename = "ms")]
    Ms,
    /// `tl`.
    #[serde(rename = "tl")]
    Tl,
    /// `lb`.
    #[serde(rename = "lb")]
    Lb,
    /// `rm`.
    #[serde(rename = "rm")]
    Rm,
    /// `hy`.
    #[serde(rename = "hy")]
    Hy,
    /// `hi`.
    #[serde(rename = "hi")]
    Hi,
    /// `ur`.
    #[serde(rename = "ur")]
    Ur,
    /// `bn`.
    #[serde(rename = "bn")]
    Bn,
    /// `de_AT`.
    #[serde(rename = "de_AT")]
    DeAT,
    /// `de_CH`.
    #[serde(rename = "de_CH")]
    DeCH,
    /// `ta`.
    #[serde(rename = "ta")]
    Ta,
    /// `ar_DZ`.
    #[serde(rename = "ar_DZ")]
    ArDZ,
    /// `ar_BH`.
    #[serde(rename = "ar_BH")]
    ArBH,
    /// `ar_EG`.
    #[serde(rename = "ar_EG")]
    ArEG,
    /// `ar_IQ`.
    #[serde(rename = "ar_IQ")]
    ArIQ,
    /// `ar_JO`.
    #[serde(rename = "ar_JO")]
    ArJO,
    /// `ar_KW`.
    #[serde(rename = "ar_KW")]
    ArKW,
    /// `ar_LB`.
    #[serde(rename = "ar_LB")]
    ArLB,
    /// `ar_LY`.
    #[serde(rename = "ar_LY")]
    ArLY,
    /// `ar_MA`.
    #[serde(rename = "ar_MA")]
    ArMA,
    /// `ar_OM`.
    #[serde(rename = "ar_OM")]
    ArOM,
    /// `ar_QA`.
    #[serde(rename = "ar_QA")]
    ArQA,
    /// `ar_SA`.
    #[serde(rename = "ar_SA")]
    ArSA,
    /// `ar_SD`.
    #[serde(rename = "ar_SD")]
    ArSD,
    /// `ar_SY`.
    #[serde(rename = "ar_SY")]
    ArSY,
    /// `ar_TN`.
    #[serde(rename = "ar_TN")]
    ArTN,
    /// `ar_AE`.
    #[serde(rename = "ar_AE")]
    ArAE,
    /// `ar_YE`.
    #[serde(rename = "ar_YE")]
    ArYE,
    /// `zh_SG`.
    #[serde(rename = "zh_SG")]
    ZhSG,
    /// `zh_HK`.
    #[serde(rename = "zh_HK")]
    ZhHK,
    /// `en_HK`.
    #[serde(rename = "en_HK")]
    EnHK,
    /// `en_IE`.
    #[serde(rename = "en_IE")]
    EnIE,
    /// `en_SG`.
    #[serde(rename = "en_SG")]
    EnSG,
    /// `en_ZA`.
    #[serde(rename = "en_ZA")]
    EnZA,
    /// `fr_BE`.
    #[serde(rename = "fr_BE")]
    FrBE,
    /// `fr_LU`.
    #[serde(rename = "fr_LU")]
    FrLU,
    /// `fr_CH`.
    #[serde(rename = "fr_CH")]
    FrCH,
    /// `de_BE`.
    #[serde(rename = "de_BE")]
    DeBE,
    /// `de_LU`.
    #[serde(rename = "de_LU")]
    DeLU,
    /// `it_CH`.
    #[serde(rename = "it_CH")]
    ItCH,
    /// `nl_BE`.
    #[serde(rename = "nl_BE")]
    NlBE,
    /// `es_AR`.
    #[serde(rename = "es_AR")]
    EsAR,
    /// `es_BO`.
    #[serde(rename = "es_BO")]
    EsBO,
    /// `es_CL`.
    #[serde(rename = "es_CL")]
    EsCL,
    /// `es_CO`.
    #[serde(rename = "es_CO")]
    EsCO,
    /// `es_CR`.
    #[serde(rename = "es_CR")]
    EsCR,
    /// `es_DO`.
    #[serde(rename = "es_DO")]
    EsDO,
    /// `es_EC`.
    #[serde(rename = "es_EC")]
    EsEC,
    /// `es_SV`.
    #[serde(rename = "es_SV")]
    EsSV,
    /// `es_GT`.
    #[serde(rename = "es_GT")]
    EsGT,
    /// `es_HN`.
    #[serde(rename = "es_HN")]
    EsHN,
    /// `es_NI`.
    #[serde(rename = "es_NI")]
    EsNI,
    /// `es_PA`.
    #[serde(rename = "es_PA")]
    EsPA,
    /// `es_PY`.
    #[serde(rename = "es_PY")]
    EsPY,
    /// `es_PE`.
    #[serde(rename = "es_PE")]
    EsPE,
    /// `es_PR`.
    #[serde(rename = "es_PR")]
    EsPR,
    /// `es_US`.
    #[serde(rename = "es_US")]
    EsUS,
    /// `es_UY`.
    #[serde(rename = "es_UY")]
    EsUY,
    /// `es_VE`.
    #[serde(rename = "es_VE")]
    EsVE,
    /// `ca`.
    #[serde(rename = "ca")]
    Ca,
    /// `af`.
    #[serde(rename = "af")]
    Af,
    /// `sw`.
    #[serde(rename = "sw")]
    Sw,
    /// `zu`.
    #[serde(rename = "zu")]
    Zu,
    /// `xh`.
    #[serde(rename = "xh")]
    Xh,
    /// `te`.
    #[serde(rename = "te")]
    Te,
    /// `ml`.
    #[serde(rename = "ml")]
    Ml,
    /// `kn`.
    #[serde(rename = "kn")]
    Kn,
    /// `mr`.
    #[serde(rename = "mr")]
    Mr,
    /// `gu`.
    #[serde(rename = "gu")]
    Gu,
    /// `pa`.
    #[serde(rename = "pa")]
    Pa,
    /// `en_NZ`.
    #[serde(rename = "en_NZ")]
    EnNZ,
    /// `mi`.
    #[serde(rename = "mi")]
    Mi,
    /// `my`.
    #[serde(rename = "my")]
    My,
    /// `fa`.
    #[serde(rename = "fa")]
    Fa,
    /// `km`.
    #[serde(rename = "km")]
    Km,
    /// `am`.
    #[serde(rename = "am")]
    Am,
    /// `kk`.
    #[serde(rename = "kk")]
    Kk,
    /// `ht`.
    #[serde(rename = "ht")]
    Ht,
    /// `sm`.
    #[serde(rename = "sm")]
    Sm,
    /// `haw`.
    #[serde(rename = "haw")]
    Haw,
    /// `zh_MY`.
    #[serde(rename = "zh_MY")]
    ZhMY,
    /// `ru_LT`.
    #[serde(rename = "ru_LT")]
    RuLT,
    /// `ru_PL`.
    #[serde(rename = "ru_PL")]
    RuPL,
    /// `ru_AM`.
    #[serde(rename = "ru_AM")]
    RuAM,
    /// `ru_KZ`.
    #[serde(rename = "ru_KZ")]
    RuKZ,
    /// `ru_KG`.
    #[serde(rename = "ru_KG")]
    RuKG,
    /// `ru_BY`.
    #[serde(rename = "ru_BY")]
    RuBY,
    /// `ru_MD`.
    #[serde(rename = "ru_MD")]
    RuMD,
    /// `ru_UA`.
    #[serde(rename = "ru_UA")]
    RuUA,
    /// `en_AE`.
    #[serde(rename = "en_AE")]
    EnAE,
    /// `en_BE`.
    #[serde(rename = "en_BE")]
    EnBE,
    /// `en_CY`.
    #[serde(rename = "en_CY")]
    EnCY,
    /// `en_DE`.
    #[serde(rename = "en_DE")]
    EnDE,
    /// `en_IL`.
    #[serde(rename = "en_IL")]
    EnIL,
    /// `en_IT`.
    #[serde(rename = "en_IT")]
    EnIT,
    /// `en_NL`.
    #[serde(rename = "en_NL")]
    EnNL,
    /// `en_MT`.
    #[serde(rename = "en_MT")]
    EnMT,
    /// `en_ES`.
    #[serde(rename = "en_ES")]
    EnES,
    /// `en_PL`.
    #[serde(rename = "en_PL")]
    EnPL,
    /// `en_DK`.
    #[serde(rename = "en_DK")]
    EnDK,
    /// `en_SE`.
    #[serde(rename = "en_SE")]
    EnSE,
    /// `en_NO`.
    #[serde(rename = "en_NO")]
    EnNO,
    /// `en_FR`.
    #[serde(rename = "en_FR")]
    EnFR,
    /// `en_HU`.
    #[serde(rename = "en_HU")]
    EnHU,
    /// `en_CZ`.
    #[serde(rename = "en_CZ")]
    EnCZ,
    /// `en_SK`.
    #[serde(rename = "en_SK")]
    EnSK,
    /// `en_RO`.
    #[serde(rename = "en_RO")]
    EnRO,
    /// `en_CH`.
    #[serde(rename = "en_CH")]
    EnCH,
    /// `en_AL`.
    #[serde(rename = "en_AL")]
    EnAL,
    /// `en_AD`.
    #[serde(rename = "en_AD")]
    EnAD,
    /// `en_AG`.
    #[serde(rename = "en_AG")]
    EnAG,
    /// `en_AT`.
    #[serde(rename = "en_AT")]
    EnAT,
    /// `en_BS`.
    #[serde(rename = "en_BS")]
    EnBS,
    /// `en_BB`.
    #[serde(rename = "en_BB")]
    EnBB,
    /// `en_BZ`.
    #[serde(rename = "en_BZ")]
    EnBZ,
    /// `en_BA`.
    #[serde(rename = "en_BA")]
    EnBA,
    /// `en_BG`.
    #[serde(rename = "en_BG")]
    EnBG,
    /// `en_HR`.
    #[serde(rename = "en_HR")]
    EnHR,
    /// `en_DM`.
    #[serde(rename = "en_DM")]
    EnDM,
    /// `en_EE`.
    #[serde(rename = "en_EE")]
    EnEE,
    /// `en_FI`.
    #[serde(rename = "en_FI")]
    EnFI,
    /// `en_GI`.
    #[serde(rename = "en_GI")]
    EnGI,
    /// `en_GR`.
    #[serde(rename = "en_GR")]
    EnGR,
    /// `en_GD`.
    #[serde(rename = "en_GD")]
    EnGD,
    /// `en_GY`.
    #[serde(rename = "en_GY")]
    EnGY,
    /// `en_IS`.
    #[serde(rename = "en_IS")]
    EnIS,
    /// `en_JM`.
    #[serde(rename = "en_JM")]
    EnJM,
    /// `en_JP`.
    #[serde(rename = "en_JP")]
    EnJP,
    /// `en_LV`.
    #[serde(rename = "en_LV")]
    EnLV,
    /// `en_LI`.
    #[serde(rename = "en_LI")]
    EnLI,
    /// `en_LT`.
    #[serde(rename = "en_LT")]
    EnLT,
    /// `en_LU`.
    #[serde(rename = "en_LU")]
    EnLU,
    /// `en_MC`.
    #[serde(rename = "en_MC")]
    EnMC,
    /// `en_ME`.
    #[serde(rename = "en_ME")]
    EnME,
    /// `en_MK`.
    #[serde(rename = "en_MK")]
    EnMK,
    /// `en_PT`.
    #[serde(rename = "en_PT")]
    EnPT,
    /// `en_RS`.
    #[serde(rename = "en_RS")]
    EnRS,
    /// `en_SI`.
    #[serde(rename = "en_SI")]
    EnSI,
    /// `en_KR`.
    #[serde(rename = "en_KR")]
    EnKR,
    /// `en_KN`.
    #[serde(rename = "en_KN")]
    EnKN,
    /// `en_LC`.
    #[serde(rename = "en_LC")]
    EnLC,
    /// `en_VC`.
    #[serde(rename = "en_VC")]
    EnVC,
    /// `en_TW`.
    #[serde(rename = "en_TW")]
    EnTW,
    /// `en_TH`.
    #[serde(rename = "en_TH")]
    EnTH,
    /// `en_TT`.
    #[serde(rename = "en_TT")]
    EnTT,
    /// `en_TR`.
    #[serde(rename = "en_TR")]
    EnTR,
    /// `nl_SR`.
    #[serde(rename = "nl_SR")]
    NlSR,
    /// `fr_HT`.
    #[serde(rename = "fr_HT")]
    FrHT,
    /// `de_LI`.
    #[serde(rename = "de_LI")]
    DeLI,
    /// `es_AD`.
    #[serde(rename = "es_AD")]
    EsAD,
    /// `sv_FI`.
    #[serde(rename = "sv_FI")]
    SvFI,
    /// `pt_AO`.
    #[serde(rename = "pt_AO")]
    PtAO,
    /// `en_MU`.
    #[serde(rename = "en_MU")]
    EnMU,
    /// `en_SA`.
    #[serde(rename = "en_SA")]
    EnSA,
    /// `en_MX`.
    #[serde(rename = "en_MX")]
    EnMX,
    /// `en_BR`.
    #[serde(rename = "en_BR")]
    EnBR,
    /// `el_CY`.
    #[serde(rename = "el_CY")]
    ElCY,
    /// `fr_MA`.
    #[serde(rename = "fr_MA")]
    FrMA,
    /// `kl`.
    #[serde(rename = "kl")]
    Kl,
    /// `ji`.
    #[serde(rename = "ji")]
    Ji,
    /// `hmn`.
    #[serde(rename = "hmn")]
    Hmn,
}

impl ListedValue for OrganizationLanguageLocaleKeyValue {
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
        Self::Hu,
        Self::Pl,
        Self::Cs,
        Self::Tr,
        Self::In,
        Self::Ro,
        Self::Vi,
        Self::Uk,
        Self::Iw,
        Self::El,
        Self::Bg,
        Self::EnGB,
        Self::Ar,
        Self::Sk,
        Self::PtPT,
        Self::Hr,
        Self::Sl,
        Self::FrCA,
        Self::Ka,
        Self::Sr,
        Self::Sh,
        Self::EnAU,
        Self::EnMY,
        Self::EnIN,
        Self::EnPH,
        Self::EnCA,
        Self::RoMD,
        Self::Bs,
        Self::Mk,
        Self::Lv,
        Self::Lt,
        Self::Et,
        Self::Sq,
        Self::ShME,
        Self::Mt,
        Self::Ga,
        Self::Eu,
        Self::Cy,
        Self::Is,
        Self::Cac,
        Self::Quc,
        Self::Cak,
        Self::Ms,
        Self::Tl,
        Self::Lb,
        Self::Rm,
        Self::Hy,
        Self::Hi,
        Self::Ur,
        Self::Bn,
        Self::DeAT,
        Self::DeCH,
        Self::Ta,
        Self::ArDZ,
        Self::ArBH,
        Self::ArEG,
        Self::ArIQ,
        Self::ArJO,
        Self::ArKW,
        Self::ArLB,
        Self::ArLY,
        Self::ArMA,
        Self::ArOM,
        Self::ArQA,
        Self::ArSA,
        Self::ArSD,
        Self::ArSY,
        Self::ArTN,
        Self::ArAE,
        Self::ArYE,
        Self::ZhSG,
        Self::ZhHK,
        Self::EnHK,
        Self::EnIE,
        Self::EnSG,
        Self::EnZA,
        Self::FrBE,
        Self::FrLU,
        Self::FrCH,
        Self::DeBE,
        Self::DeLU,
        Self::ItCH,
        Self::NlBE,
        Self::EsAR,
        Self::EsBO,
        Self::EsCL,
        Self::EsCO,
        Self::EsCR,
        Self::EsDO,
        Self::EsEC,
        Self::EsSV,
        Self::EsGT,
        Self::EsHN,
        Self::EsNI,
        Self::EsPA,
        Self::EsPY,
        Self::EsPE,
        Self::EsPR,
        Self::EsUS,
        Self::EsUY,
        Self::EsVE,
        Self::Ca,
        Self::Af,
        Self::Sw,
        Self::Zu,
        Self::Xh,
        Self::Te,
        Self::Ml,
        Self::Kn,
        Self::Mr,
        Self::Gu,
        Self::Pa,
        Self::EnNZ,
        Self::Mi,
        Self::My,
        Self::Fa,
        Self::Km,
        Self::Am,
        Self::Kk,
        Self::Ht,
        Self::Sm,
        Self::Haw,
        Self::ZhMY,
        Self::RuLT,
        Self::RuPL,
        Self::RuAM,
        Self::RuKZ,
        Self::RuKG,
        Self::RuBY,
        Self::RuMD,
        Self::RuUA,
        Self::EnAE,
        Self::EnBE,
        Self::EnCY,
        Self::EnDE,
        Self::EnIL,
        Self::EnIT,
        Self::EnNL,
        Self::EnMT,
        Self::EnES,
        Self::EnPL,
        Self::EnDK,
        Self::EnSE,
        Self::EnNO,
        Self::EnFR,
        Self::EnHU,
        Self::EnCZ,
        Self::EnSK,
        Self::EnRO,
        Self::EnCH,
        Self::EnAL,
        Self::EnAD,
        Self::EnAG,
        Self::EnAT,
        Self::EnBS,
        Self::EnBB,
        Self::EnBZ,
        Self::EnBA,
        Self::EnBG,
        Self::EnHR,
        Self::EnDM,
        Self::EnEE,
        Self::EnFI,
        Self::EnGI,
        Self::EnGR,
        Self::EnGD,
        Self::EnGY,
        Self::EnIS,
        Self::EnJM,
        Self::EnJP,
        Self::EnLV,
        Self::EnLI,
        Self::EnLT,
        Self::EnLU,
        Self::EnMC,
        Self::EnME,
        Self::EnMK,
        Self::EnPT,
        Self::EnRS,
        Self::EnSI,
        Self::EnKR,
        Self::EnKN,
        Self::EnLC,
        Self::EnVC,
        Self::EnTW,
        Self::EnTH,
        Self::EnTT,
        Self::EnTR,
        Self::NlSR,
        Self::FrHT,
        Self::DeLI,
        Self::EsAD,
        Self::SvFI,
        Self::PtAO,
        Self::EnMU,
        Self::EnSA,
        Self::EnMX,
        Self::EnBR,
        Self::ElCY,
        Self::FrMA,
        Self::Kl,
        Self::Ji,
        Self::Hmn,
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
            Self::Hu => "hu",
            Self::Pl => "pl",
            Self::Cs => "cs",
            Self::Tr => "tr",
            Self::In => "in",
            Self::Ro => "ro",
            Self::Vi => "vi",
            Self::Uk => "uk",
            Self::Iw => "iw",
            Self::El => "el",
            Self::Bg => "bg",
            Self::EnGB => "en_GB",
            Self::Ar => "ar",
            Self::Sk => "sk",
            Self::PtPT => "pt_PT",
            Self::Hr => "hr",
            Self::Sl => "sl",
            Self::FrCA => "fr_CA",
            Self::Ka => "ka",
            Self::Sr => "sr",
            Self::Sh => "sh",
            Self::EnAU => "en_AU",
            Self::EnMY => "en_MY",
            Self::EnIN => "en_IN",
            Self::EnPH => "en_PH",
            Self::EnCA => "en_CA",
            Self::RoMD => "ro_MD",
            Self::Bs => "bs",
            Self::Mk => "mk",
            Self::Lv => "lv",
            Self::Lt => "lt",
            Self::Et => "et",
            Self::Sq => "sq",
            Self::ShME => "sh_ME",
            Self::Mt => "mt",
            Self::Ga => "ga",
            Self::Eu => "eu",
            Self::Cy => "cy",
            Self::Is => "is",
            Self::Cac => "cac",
            Self::Quc => "quc",
            Self::Cak => "cak",
            Self::Ms => "ms",
            Self::Tl => "tl",
            Self::Lb => "lb",
            Self::Rm => "rm",
            Self::Hy => "hy",
            Self::Hi => "hi",
            Self::Ur => "ur",
            Self::Bn => "bn",
            Self::DeAT => "de_AT",
            Self::DeCH => "de_CH",
            Self::Ta => "ta",
            Self::ArDZ => "ar_DZ",
            Self::ArBH => "ar_BH",
            Self::ArEG => "ar_EG",
            Self::ArIQ => "ar_IQ",
            Self::ArJO => "ar_JO",
            Self::ArKW => "ar_KW",
            Self::ArLB => "ar_LB",
            Self::ArLY => "ar_LY",
            Self::ArMA => "ar_MA",
            Self::ArOM => "ar_OM",
            Self::ArQA => "ar_QA",
            Self::ArSA => "ar_SA",
            Self::ArSD => "ar_SD",
            Self::ArSY => "ar_SY",
            Self::ArTN => "ar_TN",
            Self::ArAE => "ar_AE",
            Self::ArYE => "ar_YE",
            Self::ZhSG => "zh_SG",
            Self::ZhHK => "zh_HK",
            Self::EnHK => "en_HK",
            Self::EnIE => "en_IE",
            Self::EnSG => "en_SG",
            Self::EnZA => "en_ZA",
            Self::FrBE => "fr_BE",
            Self::FrLU => "fr_LU",
            Self::FrCH => "fr_CH",
            Self::DeBE => "de_BE",
            Self::DeLU => "de_LU",
            Self::ItCH => "it_CH",
            Self::NlBE => "nl_BE",
            Self::EsAR => "es_AR",
            Self::EsBO => "es_BO",
            Self::EsCL => "es_CL",
            Self::EsCO => "es_CO",
            Self::EsCR => "es_CR",
            Self::EsDO => "es_DO",
            Self::EsEC => "es_EC",
            Self::EsSV => "es_SV",
            Self::EsGT => "es_GT",
            Self::EsHN => "es_HN",
            Self::EsNI => "es_NI",
            Self::EsPA => "es_PA",
            Self::EsPY => "es_PY",
            Self::EsPE => "es_PE",
            Self::EsPR => "es_PR",
            Self::EsUS => "es_US",
            Self::EsUY => "es_UY",
            Self::EsVE => "es_VE",
            Self::Ca => "ca",
            Self::Af => "af",
            Self::Sw => "sw",
            Self::Zu => "zu",
            Self::Xh => "xh",
            Self::Te => "te",
            Self::Ml => "ml",
            Self::Kn => "kn",
            Self::Mr => "mr",
            Self::Gu => "gu",
            Self::Pa => "pa",
            Self::EnNZ => "en_NZ",
            Self::Mi => "mi",
            Self::My => "my",
            Self::Fa => "fa",
            Self::Km => "km",
            Self::Am => "am",
            Self::Kk => "kk",
            Self::Ht => "ht",
            Self::Sm => "sm",
            Self::Haw => "haw",
            Self::ZhMY => "zh_MY",
            Self::RuLT => "ru_LT",
            Self::RuPL => "ru_PL",
            Self::RuAM => "ru_AM",
            Self::RuKZ => "ru_KZ",
            Self::RuKG => "ru_KG",
            Self::RuBY => "ru_BY",
            Self::RuMD => "ru_MD",
            Self::RuUA => "ru_UA",
            Self::EnAE => "en_AE",
            Self::EnBE => "en_BE",
            Self::EnCY => "en_CY",
            Self::EnDE => "en_DE",
            Self::EnIL => "en_IL",
            Self::EnIT => "en_IT",
            Self::EnNL => "en_NL",
            Self::EnMT => "en_MT",
            Self::EnES => "en_ES",
            Self::EnPL => "en_PL",
            Self::EnDK => "en_DK",
            Self::EnSE => "en_SE",
            Self::EnNO => "en_NO",
            Self::EnFR => "en_FR",
            Self::EnHU => "en_HU",
            Self::EnCZ => "en_CZ",
            Self::EnSK => "en_SK",
            Self::EnRO => "en_RO",
            Self::EnCH => "en_CH",
            Self::EnAL => "en_AL",
            Self::EnAD => "en_AD",
            Self::EnAG => "en_AG",
            Self::EnAT => "en_AT",
            Self::EnBS => "en_BS",
            Self::EnBB => "en_BB",
            Self::EnBZ => "en_BZ",
            Self::EnBA => "en_BA",
            Self::EnBG => "en_BG",
            Self::EnHR => "en_HR",
            Self::EnDM => "en_DM",
            Self::EnEE => "en_EE",
            Self::EnFI => "en_FI",
            Self::EnGI => "en_GI",
            Self::EnGR => "en_GR",
            Self::EnGD => "en_GD",
            Self::EnGY => "en_GY",
            Self::EnIS => "en_IS",
            Self::EnJM => "en_JM",
            Self::EnJP => "en_JP",
            Self::EnLV => "en_LV",
            Self::EnLI => "en_LI",
            Self::EnLT => "en_LT",
            Self::EnLU => "en_LU",
            Self::EnMC => "en_MC",
            Self::EnME => "en_ME",
            Self::EnMK => "en_MK",
            Self::EnPT => "en_PT",
            Self::EnRS => "en_RS",
            Self::EnSI => "en_SI",
            Self::EnKR => "en_KR",
            Self::EnKN => "en_KN",
            Self::EnLC => "en_LC",
            Self::EnVC => "en_VC",
            Self::EnTW => "en_TW",
            Self::EnTH => "en_TH",
            Self::EnTT => "en_TT",
            Self::EnTR => "en_TR",
            Self::NlSR => "nl_SR",
            Self::FrHT => "fr_HT",
            Self::DeLI => "de_LI",
            Self::EsAD => "es_AD",
            Self::SvFI => "sv_FI",
            Self::PtAO => "pt_AO",
            Self::EnMU => "en_MU",
            Self::EnSA => "en_SA",
            Self::EnMX => "en_MX",
            Self::EnBR => "en_BR",
            Self::ElCY => "el_CY",
            Self::FrMA => "fr_MA",
            Self::Kl => "kl",
            Self::Ji => "ji",
            Self::Hmn => "hmn",
        }
    }
}

/// A value of `Organization.DefaultAccountAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultAccountAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `ControlledByLeadOrContact`.
    #[serde(rename = "ControlledByLeadOrContact")]
    ControlledByLeadOrContact,
    /// `ControlledByCampaign`.
    #[serde(rename = "ControlledByCampaign")]
    ControlledByCampaign,
}

impl ListedValue for OrganizationDefaultAccountAccessValue {
    const LISTED: &'static [Self] = &[
        Self::None,
        Self::Read,
        Self::Edit,
        Self::ControlledByLeadOrContact,
        Self::ControlledByCampaign,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::ControlledByLeadOrContact => "ControlledByLeadOrContact",
            Self::ControlledByCampaign => "ControlledByCampaign",
        }
    }
}

/// A value of `Organization.DefaultContactAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultContactAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `ControlledByParent`.
    #[serde(rename = "ControlledByParent")]
    ControlledByParent,
}

impl ListedValue for OrganizationDefaultContactAccessValue {
    const LISTED: &'static [Self] = &[Self::None, Self::Read, Self::Edit, Self::ControlledByParent];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::ControlledByParent => "ControlledByParent",
        }
    }
}

/// A value of `Organization.DefaultOpportunityAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultOpportunityAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `ControlledByLeadOrContact`.
    #[serde(rename = "ControlledByLeadOrContact")]
    ControlledByLeadOrContact,
    /// `ControlledByCampaign`.
    #[serde(rename = "ControlledByCampaign")]
    ControlledByCampaign,
}

impl ListedValue for OrganizationDefaultOpportunityAccessValue {
    const LISTED: &'static [Self] = &[
        Self::None,
        Self::Read,
        Self::Edit,
        Self::ControlledByLeadOrContact,
        Self::ControlledByCampaign,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::ControlledByLeadOrContact => "ControlledByLeadOrContact",
            Self::ControlledByCampaign => "ControlledByCampaign",
        }
    }
}

/// A value of `Organization.DefaultLeadAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultLeadAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `ReadEditTransfer`.
    #[serde(rename = "ReadEditTransfer")]
    ReadEditTransfer,
}

impl ListedValue for OrganizationDefaultLeadAccessValue {
    const LISTED: &'static [Self] = &[Self::None, Self::Read, Self::Edit, Self::ReadEditTransfer];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::ReadEditTransfer => "ReadEditTransfer",
        }
    }
}

/// A value of `Organization.DefaultCaseAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultCaseAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `ReadEditTransfer`.
    #[serde(rename = "ReadEditTransfer")]
    ReadEditTransfer,
}

impl ListedValue for OrganizationDefaultCaseAccessValue {
    const LISTED: &'static [Self] = &[Self::None, Self::Read, Self::Edit, Self::ReadEditTransfer];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::ReadEditTransfer => "ReadEditTransfer",
        }
    }
}

/// A value of `Organization.DefaultCalendarAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultCalendarAccessValue {
    /// `HideDetails`.
    #[serde(rename = "HideDetails")]
    HideDetails,
    /// `HideDetailsInsert`.
    #[serde(rename = "HideDetailsInsert")]
    HideDetailsInsert,
    /// `ShowDetails`.
    #[serde(rename = "ShowDetails")]
    ShowDetails,
    /// `ShowDetailsInsert`.
    #[serde(rename = "ShowDetailsInsert")]
    ShowDetailsInsert,
    /// `AllowEdits`.
    #[serde(rename = "AllowEdits")]
    AllowEdits,
}

impl ListedValue for OrganizationDefaultCalendarAccessValue {
    const LISTED: &'static [Self] = &[
        Self::HideDetails,
        Self::HideDetailsInsert,
        Self::ShowDetails,
        Self::ShowDetailsInsert,
        Self::AllowEdits,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::HideDetails => "HideDetails",
            Self::HideDetailsInsert => "HideDetailsInsert",
            Self::ShowDetails => "ShowDetails",
            Self::ShowDetailsInsert => "ShowDetailsInsert",
            Self::AllowEdits => "AllowEdits",
        }
    }
}

/// A value of `Organization.DefaultPricebookAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultPricebookAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `ReadSelect`.
    #[serde(rename = "ReadSelect")]
    ReadSelect,
}

impl ListedValue for OrganizationDefaultPricebookAccessValue {
    const LISTED: &'static [Self] = &[Self::None, Self::Read, Self::ReadSelect];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::ReadSelect => "ReadSelect",
        }
    }
}

/// A value of `Organization.DefaultCampaignAccess`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationDefaultCampaignAccessValue {
    /// `None`.
    #[serde(rename = "None")]
    None,
    /// `Read`.
    #[serde(rename = "Read")]
    Read,
    /// `Edit`.
    #[serde(rename = "Edit")]
    Edit,
    /// `All`.
    #[serde(rename = "All")]
    All,
}

impl ListedValue for OrganizationDefaultCampaignAccessValue {
    const LISTED: &'static [Self] = &[Self::None, Self::Read, Self::Edit, Self::All];

    fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::All => "All",
        }
    }
}

/// A value of `Organization.UiSkin`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationUiSkinValue {
    /// `Theme1`.
    #[serde(rename = "Theme1")]
    Theme1,
    /// `Theme2`.
    #[serde(rename = "Theme2")]
    Theme2,
    /// `PortalDefault`.
    #[serde(rename = "PortalDefault")]
    PortalDefault,
    /// `Webstore`.
    #[serde(rename = "Webstore")]
    Webstore,
    /// `Theme3`.
    #[serde(rename = "Theme3")]
    Theme3,
}

impl ListedValue for OrganizationUiSkinValue {
    const LISTED: &'static [Self] = &[
        Self::Theme1,
        Self::Theme2,
        Self::PortalDefault,
        Self::Webstore,
        Self::Theme3,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Theme1 => "Theme1",
            Self::Theme2 => "Theme2",
            Self::PortalDefault => "PortalDefault",
            Self::Webstore => "Webstore",
            Self::Theme3 => "Theme3",
        }
    }
}

/// A value of `Organization.OrganizationType`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum OrganizationOrganizationTypeValue {
    /// `Team Edition`.
    #[serde(rename = "Team Edition")]
    TeamEdition,
    /// `Professional Edition`.
    #[serde(rename = "Professional Edition")]
    ProfessionalEdition,
    /// `Enterprise Edition`.
    #[serde(rename = "Enterprise Edition")]
    EnterpriseEdition,
    /// `Developer Edition`.
    #[serde(rename = "Developer Edition")]
    DeveloperEdition,
    /// `Personal Edition`.
    #[serde(rename = "Personal Edition")]
    PersonalEdition,
    /// `Unlimited Edition`.
    #[serde(rename = "Unlimited Edition")]
    UnlimitedEdition,
    /// `Contact Manager Edition`.
    #[serde(rename = "Contact Manager Edition")]
    ContactManagerEdition,
    /// `Base Edition`.
    #[serde(rename = "Base Edition")]
    BaseEdition,
}

impl ListedValue for OrganizationOrganizationTypeValue {
    const LISTED: &'static [Self] = &[
        Self::TeamEdition,
        Self::ProfessionalEdition,
        Self::EnterpriseEdition,
        Self::DeveloperEdition,
        Self::PersonalEdition,
        Self::UnlimitedEdition,
        Self::ContactManagerEdition,
        Self::BaseEdition,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::TeamEdition => "Team Edition",
            Self::ProfessionalEdition => "Professional Edition",
            Self::EnterpriseEdition => "Enterprise Edition",
            Self::DeveloperEdition => "Developer Edition",
            Self::PersonalEdition => "Personal Edition",
            Self::UnlimitedEdition => "Unlimited Edition",
            Self::ContactManagerEdition => "Contact Manager Edition",
            Self::BaseEdition => "Base Edition",
        }
    }
}

/// The facts of `Organization`.
pub static ORGANIZATION_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "Organization",
    "Organization",
    "sobjects::organization",
    "sobject-organization",
    SObjectApi::Rest,
)
.with_key_prefix(KeyPrefix::from_static("00D"))
.with_updateable(true)
.with_queryable(true)
.with_retrieveable(true)
.with_replicateable(true)
.with_fields(&FIELDS)
.with_child_relationships(&CHILD_RELATIONSHIPS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 72] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string")
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Division", "division", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Street", "street", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("City", "city", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("State", "state", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("PostalCode", "postal_code", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(20)
        .with_byte_length(60)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Country", "country", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Latitude", "latitude", FieldType::Double, "xsd:double")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_precision(18)
        .with_scale(15)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Longitude", "longitude", FieldType::Double, "xsd:double")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_precision(18)
        .with_scale(15)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new(
        "GeocodeAccuracy",
        "geocode_accuracy",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_compound_field_name("Address")
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "Address",
        "NearAddress",
        "Block",
        "Street",
        "ExtendedZip",
        "Zip",
        "Neighborhood",
        "City",
        "County",
        "State",
        "Unknown",
    ]),
    SObjectFieldDescriptor::new("Address", "address", FieldType::Address, "urn:address")
        .with_nillable(true)
        .with_filterable(true),
    SObjectFieldDescriptor::new("Phone", "phone", FieldType::Phone, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120),
    SObjectFieldDescriptor::new("Fax", "fax", FieldType::Phone, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120),
    SObjectFieldDescriptor::new(
        "PrimaryContact",
        "primary_contact",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new(
        "DefaultLocaleSidKey",
        "default_locale_sid_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "af",
        "af_ZA",
        "sq",
        "sq_AL",
        "am",
        "am_ET",
        "ar",
        "ar_DZ",
        "ar_BH",
        "ar_EG",
        "ar_IQ",
        "ar_JO",
        "ar_KW",
        "ar_LB",
        "ar_LY",
        "ar_MA",
        "ar_OM",
        "ar_QA",
        "ar_SA",
        "ar_SD",
        "ar_TN",
        "ar_AE",
        "ar_YE",
        "hy",
        "hy_AM",
        "az_AZ",
        "bn",
        "bn_BD",
        "bn_IN",
        "eu",
        "eu_ES",
        "be_BY",
        "bs",
        "bs_BA",
        "bg",
        "bg_BG",
        "my",
        "my_MM",
        "cac",
        "cak",
        "ca",
        "ca_ES_EURO",
        "ca_ES",
        "zh",
        "zh_CN_PINYIN",
        "zh_CN_STROKE",
        "zh_CN",
        "zh_HK_STROKE",
        "zh_HK",
        "zh_MO",
        "zh_MY",
        "zh_SG",
        "zh_TW_STROKE",
        "zh_TW",
        "hr",
        "hr_HR",
        "cs",
        "cs_CZ",
        "da",
        "da_DK",
        "nl",
        "nl_AW",
        "nl_BE",
        "nl_NL",
        "nl_SR",
        "dz_BT",
        "en_AL",
        "en_AD",
        "en_AG",
        "en_AU",
        "en_AT",
        "en_BS",
        "en_BB",
        "en_BE",
        "en_BZ",
        "en_BM",
        "en_BA",
        "en_BW",
        "en_BR",
        "en_BG",
        "en_CM",
        "en_CA",
        "en_KY",
        "en_HR",
        "en_CY",
        "en_CZ",
        "en_DK",
        "en_DM",
        "en_ER",
        "en_EE",
        "en_SZ",
        "en_FK",
        "en_FJ",
        "en_FI",
        "en_FR",
        "en_GM",
        "en_DE",
        "en_GH",
        "en_GI",
        "en_GR",
        "en_GD",
        "en_GY",
        "en_HK",
        "en_HU",
        "en_IS",
        "en_IN",
        "en_ID",
        "en_IE_EURO",
        "en_IE",
        "en_IL",
        "en_IT",
        "en_JM",
        "en_JP",
        "en_KE",
        "en_LV",
        "en_LR",
        "en_LI",
        "en_LT",
        "en_LU",
        "en_MG",
        "en_MW",
        "en_MY",
        "en_MT",
        "en_MU",
        "en_MX",
        "en_MC",
        "en_ME",
        "en_NA",
        "en_NL",
        "en_NZ",
        "en_NG",
        "en_MK",
        "en_NO",
        "en_PK",
        "en_PG",
        "en_PH",
        "en_PL",
        "en_PT",
        "en_RO",
        "en_RW",
        "en_WS",
        "en_SA",
        "en_RS",
        "en_SC",
        "en_SL",
        "en_SG",
        "en_SX",
        "en_SK",
        "en_SI",
        "en_SB",
        "en_ZA",
        "en_KR",
        "en_ES",
        "en_SH",
        "en_KN",
        "en_LC",
        "en_VC",
        "en_SE",
        "en_CH",
        "en_TW",
        "en_TZ",
        "en_TH",
        "en_TO",
        "en_TT",
        "en_TR",
        "en_UG",
        "en_AE",
        "en_GB",
        "en_US",
        "en_VU",
        "et",
        "et_EE",
        "fi",
        "fi_FI_EURO",
        "fi_FI",
        "fr",
        "fr_BE",
        "fr_CA",
        "fr_KM",
        "fr_FR_EURO",
        "fr_FR",
        "fr_GN",
        "fr_HT",
        "fr_LU",
        "fr_MR",
        "fr_MC",
        "fr_MA",
        "fr_CH",
        "fr_WF",
        "ka",
        "ka_GE",
        "de",
        "de_AT_EURO",
        "de_AT",
        "de_BE",
        "de_DE_EURO",
        "de_DE",
        "de_LI",
        "de_LU_EURO",
        "de_LU",
        "de_CH",
        "el",
        "el_CY",
        "el_GR",
        "gu",
        "gu_IN",
        "ht",
        "ht_HT",
        "ht_US",
        "haw",
        "haw_US",
        "iw",
        "iw_IL",
        "hi",
        "hi_IN",
        "hmn",
        "hmn_US",
        "hu",
        "hu_HU",
        "is",
        "is_IS",
        "in",
        "in_ID",
        "ga",
        "ga_IE",
        "it",
        "it_IT",
        "it_CH",
        "ja",
        "ja_JP",
        "kl",
        "kl_GL",
        "kn",
        "kn_IN",
        "kk",
        "kk_KZ",
        "km",
        "km_KH",
        "ko",
        "ko_KR",
        "ky_KG",
        "quc",
        "lo_LA",
        "lv",
        "lv_LV",
        "lt",
        "lt_LT",
        "lu_CD",
        "lb",
        "lb_LU",
        "mk",
        "mk_MK",
        "ms",
        "ms_BN",
        "ms_MY",
        "ml",
        "ml_IN",
        "mt",
        "mt_MT",
        "mr",
        "mr_IN",
        "sh_ME",
        "ne_NP",
        "no",
        "no_NO",
        "ps_AF",
        "fa",
        "pl",
        "pl_PL",
        "pt",
        "pt_AO",
        "pt_BR",
        "pt_CV",
        "pt_MZ",
        "pt_PT",
        "pt_ST",
        "pa",
        "pa_IN",
        "ro",
        "ro_MD",
        "ro_RO",
        "rm",
        "rm_CH",
        "rn_BI",
        "ru",
        "ru_AM",
        "ru_BY",
        "ru_KZ",
        "ru_KG",
        "ru_LT",
        "ru_MD",
        "ru_PL",
        "ru_RU",
        "ru_UA",
        "sm",
        "sm_WS",
        "sm_US",
        "sr",
        "sr_BA",
        "sr_CS",
        "sh",
        "sh_BA",
        "sh_CS",
        "sr_RS",
        "sk",
        "sk_SK",
        "sl",
        "sl_SI",
        "so_DJ",
        "so_SO",
        "es",
        "es_AD",
        "es_AR",
        "es_BO",
        "es_CL",
        "es_CO",
        "es_CR",
        "es_DO",
        "es_EC",
        "es_SV",
        "es_GT",
        "es_HN",
        "es_MX",
        "es_NI",
        "es_PA",
        "es_PY",
        "es_PE",
        "es_PR",
        "es_ES_EURO",
        "es_ES",
        "es_US",
        "es_UY",
        "es_VE",
        "sw",
        "sw_KE",
        "sv",
        "sv_FI",
        "sv_SE",
        "tl",
        "tl_PH",
        "tg_TJ",
        "ta",
        "ta_IN",
        "ta_LK",
        "te",
        "te_IN",
        "mi",
        "mi_NZ",
        "th",
        "th_TH",
        "ti_ET",
        "tr",
        "tr_TR",
        "uk",
        "uk_UA",
        "ur",
        "ur_PK",
        "uz_LATN_UZ",
        "vi",
        "vi_VN",
        "cy",
        "cy_GB",
        "xh",
        "xh_ZA",
        "ji",
        "ji_US",
        "yo_BJ",
        "zu",
        "zu_ZA",
    ]),
    SObjectFieldDescriptor::new(
        "TimeZoneSidKey",
        "time_zone_sid_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "Pacific/Kiritimati",
        "Pacific/Chatham",
        "Antarctica/McMurdo",
        "Pacific/Apia",
        "Pacific/Auckland",
        "Pacific/Fakaofo",
        "Pacific/Kanton",
        "Pacific/Tongatapu",
        "Asia/Anadyr",
        "Asia/Kamchatka",
        "Pacific/Fiji",
        "Pacific/Funafuti",
        "Pacific/Kwajalein",
        "Pacific/Majuro",
        "Pacific/Nauru",
        "Pacific/Norfolk",
        "Pacific/Tarawa",
        "Pacific/Wake",
        "Pacific/Wallis",
        "Antarctica/Macquarie",
        "Asia/Magadan",
        "Asia/Sakhalin",
        "Asia/Srednekolymsk",
        "Australia/Currie",
        "Australia/Hobart",
        "Australia/Lord_Howe",
        "Australia/Melbourne",
        "Australia/Sydney",
        "Pacific/Bougainville",
        "Pacific/Efate",
        "Pacific/Guadalcanal",
        "Pacific/Kosrae",
        "Pacific/Noumea",
        "Pacific/Pohnpei",
        "Australia/Adelaide",
        "Australia/Broken_Hill",
        "Antarctica/DumontDUrville",
        "Asia/Ust-Nera",
        "Asia/Vladivostok",
        "Australia/Brisbane",
        "Australia/Lindeman",
        "Pacific/Guam",
        "Pacific/Port_Moresby",
        "Pacific/Saipan",
        "Pacific/Truk",
        "Australia/Darwin",
        "Asia/Chita",
        "Asia/Dili",
        "Asia/Jayapura",
        "Asia/Khandyga",
        "Asia/Seoul",
        "Asia/Tokyo",
        "Asia/Yakutsk",
        "Pacific/Palau",
        "Australia/Eucla",
        "Antarctica/Casey",
        "Asia/Brunei",
        "Asia/Choibalsan",
        "Asia/Hong_Kong",
        "Asia/Irkutsk",
        "Asia/Kuala_Lumpur",
        "Asia/Kuching",
        "Asia/Macau",
        "Asia/Makassar",
        "Asia/Manila",
        "Asia/Shanghai",
        "Asia/Singapore",
        "Asia/Taipei",
        "Asia/Ulaanbaatar",
        "Australia/Perth",
        "Antarctica/Davis",
        "Asia/Bangkok",
        "Asia/Barnaul",
        "Asia/Ho_Chi_Minh",
        "Asia/Hovd",
        "Asia/Jakarta",
        "Asia/Krasnoyarsk",
        "Asia/Novokuznetsk",
        "Asia/Novosibirsk",
        "Asia/Phnom_Penh",
        "Asia/Pontianak",
        "Asia/Tomsk",
        "Asia/Vientiane",
        "Indian/Christmas",
        "Asia/Yangon",
        "Indian/Cocos",
        "Asia/Bishkek",
        "Asia/Dhaka",
        "Asia/Omsk",
        "Asia/Thimphu",
        "Asia/Urumqi",
        "Indian/Chagos",
        "Asia/Kathmandu",
        "Asia/Colombo",
        "Asia/Kolkata",
        "Antarctica/Mawson",
        "Antarctica/Vostok",
        "Asia/Almaty",
        "Asia/Aqtau",
        "Asia/Aqtobe",
        "Asia/Ashgabat",
        "Asia/Atyrau",
        "Asia/Dushanbe",
        "Asia/Karachi",
        "Asia/Oral",
        "Asia/Qostanay",
        "Asia/Qyzylorda",
        "Asia/Samarkand",
        "Asia/Tashkent",
        "Asia/Yekaterinburg",
        "Indian/Kerguelen",
        "Indian/Maldives",
        "Asia/Kabul",
        "Asia/Baku",
        "Asia/Dubai",
        "Asia/Muscat",
        "Asia/Tbilisi",
        "Asia/Yerevan",
        "Europe/Astrakhan",
        "Europe/Samara",
        "Europe/Saratov",
        "Europe/Ulyanovsk",
        "Indian/Mahe",
        "Indian/Mauritius",
        "Indian/Reunion",
        "Africa/Addis_Ababa",
        "Africa/Asmera",
        "Africa/Dar_es_Salaam",
        "Africa/Djibouti",
        "Africa/Kampala",
        "Africa/Mogadishu",
        "Africa/Nairobi",
        "Antarctica/Syowa",
        "Asia/Aden",
        "Asia/Amman",
        "Asia/Baghdad",
        "Asia/Bahrain",
        "Asia/Kuwait",
        "Asia/Qatar",
        "Asia/Riyadh",
        "Europe/Istanbul",
        "Europe/Kirov",
        "Europe/Minsk",
        "Europe/Moscow",
        "Europe/Volgograd",
        "Indian/Antananarivo",
        "Indian/Comoro",
        "Indian/Mayotte",
        "Africa/Blantyre",
        "Africa/Bujumbura",
        "Africa/Cairo",
        "Africa/Gaborone",
        "Africa/Harare",
        "Africa/Johannesburg",
        "Africa/Juba",
        "Africa/Khartoum",
        "Africa/Kigali",
        "Africa/Lubumbashi",
        "Africa/Lusaka",
        "Africa/Maputo",
        "Africa/Maseru",
        "Africa/Mbabane",
        "Africa/Tripoli",
        "Africa/Windhoek",
        "Asia/Beirut",
        "Asia/Famagusta",
        "Asia/Gaza",
        "Asia/Hebron",
        "Asia/Jerusalem",
        "Asia/Nicosia",
        "Europe/Athens",
        "Europe/Bucharest",
        "Europe/Chisinau",
        "Europe/Helsinki",
        "Europe/Kaliningrad",
        "Europe/Kyiv",
        "Europe/Mariehamn",
        "Europe/Riga",
        "Europe/Sofia",
        "Europe/Tallinn",
        "Europe/Uzhgorod",
        "Europe/Vilnius",
        "Europe/Zaporozhye",
        "Africa/Algiers",
        "Africa/Bangui",
        "Africa/Brazzaville",
        "Africa/Ceuta",
        "Africa/Douala",
        "Africa/Kinshasa",
        "Africa/Lagos",
        "Africa/Libreville",
        "Africa/Luanda",
        "Africa/Malabo",
        "Africa/Ndjamena",
        "Africa/Niamey",
        "Africa/Porto-Novo",
        "Africa/Tunis",
        "Arctic/Longyearbyen",
        "Europe/Amsterdam",
        "Europe/Andorra",
        "Europe/Belgrade",
        "Europe/Berlin",
        "Europe/Bratislava",
        "Europe/Brussels",
        "Europe/Budapest",
        "Europe/Busingen",
        "Europe/Copenhagen",
        "Europe/Gibraltar",
        "Europe/Ljubljana",
        "Europe/Luxembourg",
        "Europe/Madrid",
        "Europe/Malta",
        "Europe/Monaco",
        "Europe/Oslo",
        "Europe/Paris",
        "Europe/Podgorica",
        "Europe/Prague",
        "Europe/Rome",
        "Europe/San_Marino",
        "Europe/Sarajevo",
        "Europe/Skopje",
        "Europe/Stockholm",
        "Europe/Tirane",
        "Europe/Vaduz",
        "Europe/Vatican",
        "Europe/Vienna",
        "Europe/Warsaw",
        "Europe/Zagreb",
        "Europe/Zurich",
        "Africa/Abidjan",
        "Africa/Accra",
        "Africa/Bamako",
        "Africa/Banjul",
        "Africa/Bissau",
        "Africa/Casablanca",
        "Africa/Conakry",
        "Africa/Dakar",
        "Africa/El_Aaiun",
        "Africa/Freetown",
        "Africa/Lome",
        "Africa/Monrovia",
        "Africa/Nouakchott",
        "Africa/Ouagadougou",
        "Africa/Sao_Tome",
        "America/Danmarkshavn",
        "Antarctica/Troll",
        "Atlantic/Canary",
        "Atlantic/Faroe",
        "Atlantic/Madeira",
        "Atlantic/Reykjavik",
        "Atlantic/St_Helena",
        "Europe/Dublin",
        "Europe/Guernsey",
        "Europe/Isle_of_Man",
        "Europe/Jersey",
        "Europe/Lisbon",
        "Europe/London",
        "GMT",
        "Atlantic/Azores",
        "Atlantic/Cape_Verde",
        "America/Noronha",
        "America/Nuuk",
        "America/Scoresbysund",
        "Atlantic/South_Georgia",
        "America/Araguaina",
        "America/Argentina/Buenos_Aires",
        "America/Argentina/Catamarca",
        "America/Argentina/Cordoba",
        "America/Argentina/Jujuy",
        "America/Argentina/La_Rioja",
        "America/Argentina/Mendoza",
        "America/Argentina/Rio_Gallegos",
        "America/Argentina/Salta",
        "America/Argentina/San_Juan",
        "America/Argentina/San_Luis",
        "America/Argentina/Tucuman",
        "America/Argentina/Ushuaia",
        "America/Asuncion",
        "America/Bahia",
        "America/Belem",
        "America/Cayenne",
        "America/Coyhaique",
        "America/Fortaleza",
        "America/Maceio",
        "America/Miquelon",
        "America/Montevideo",
        "America/Paramaribo",
        "America/Punta_Arenas",
        "America/Recife",
        "America/Santarem",
        "America/Santiago",
        "America/Sao_Paulo",
        "Antarctica/Palmer",
        "Antarctica/Rothera",
        "Atlantic/Stanley",
        "America/St_Johns",
        "America/Anguilla",
        "America/Antigua",
        "America/Aruba",
        "America/Barbados",
        "America/Blanc-Sablon",
        "America/Boa_Vista",
        "America/Campo_Grande",
        "America/Caracas",
        "America/Cuiaba",
        "America/Curacao",
        "America/Dominica",
        "America/Glace_Bay",
        "America/Goose_Bay",
        "America/Grenada",
        "America/Guadeloupe",
        "America/Guyana",
        "America/Halifax",
        "America/Kralendijk",
        "America/La_Paz",
        "America/Lower_Princes",
        "America/Manaus",
        "America/Marigot",
        "America/Martinique",
        "America/Moncton",
        "America/Montserrat",
        "America/Port_of_Spain",
        "America/Porto_Velho",
        "America/Puerto_Rico",
        "America/Santo_Domingo",
        "America/St_Barthelemy",
        "America/St_Kitts",
        "America/St_Lucia",
        "America/St_Thomas",
        "America/St_Vincent",
        "America/Thule",
        "America/Tortola",
        "Atlantic/Bermuda",
        "America/Bogota",
        "America/Cancun",
        "America/Cayman",
        "America/Coral_Harbour",
        "America/Detroit",
        "America/Eirunepe",
        "America/Grand_Turk",
        "America/Guayaquil",
        "America/Indiana/Indianapolis",
        "America/Indiana/Marengo",
        "America/Indiana/Petersburg",
        "America/Indiana/Vevay",
        "America/Indiana/Vincennes",
        "America/Indiana/Winamac",
        "America/Iqaluit",
        "America/Jamaica",
        "America/Kentucky/Louisville",
        "America/Kentucky/Monticello",
        "America/Lima",
        "America/Montreal",
        "America/Nassau",
        "America/New_York",
        "America/Nipigon",
        "America/Panama",
        "America/Pangnirtung",
        "America/Port-au-Prince",
        "America/Rainy_River",
        "America/Rio_Branco",
        "America/Thunder_Bay",
        "America/Toronto",
        "America/Winnipeg",
        "Pacific/Easter",
        "America/Bahia_Banderas",
        "America/Belize",
        "America/Chicago",
        "America/Chihuahua",
        "America/Costa_Rica",
        "America/Edmonton",
        "America/El_Salvador",
        "America/Guatemala",
        "America/Indiana/Knox",
        "America/Indiana/Tell_City",
        "America/Inuvik",
        "America/Managua",
        "America/Matamoros",
        "America/Menominee",
        "America/Merida",
        "America/Mexico_City",
        "America/Monterrey",
        "America/North_Dakota/Beulah",
        "America/North_Dakota/Center",
        "America/North_Dakota/New_Salem",
        "America/Ojinaga",
        "America/Rankin_Inlet",
        "America/Regina",
        "America/Resolute",
        "America/Swift_Current",
        "America/Tegucigalpa",
        "America/Yellowknife",
        "Pacific/Galapagos",
        "America/Boise",
        "America/Cambridge_Bay",
        "America/Ciudad_Juarez",
        "America/Creston",
        "America/Dawson",
        "America/Dawson_Creek",
        "America/Denver",
        "America/Fort_Nelson",
        "America/Hermosillo",
        "America/Mazatlan",
        "America/Phoenix",
        "America/Vancouver",
        "America/Whitehorse",
        "America/Los_Angeles",
        "America/Santa_Isabel",
        "America/Tijuana",
        "Pacific/Pitcairn",
        "America/Anchorage",
        "America/Juneau",
        "America/Metlakatla",
        "America/Nome",
        "America/Sitka",
        "America/Yakutat",
        "Pacific/Gambier",
        "Pacific/Marquesas",
        "America/Adak",
        "Pacific/Honolulu",
        "Pacific/Johnston",
        "Pacific/Rarotonga",
        "Pacific/Tahiti",
        "Pacific/Midway",
        "Pacific/Niue",
        "Pacific/Pago_Pago",
    ]),
    SObjectFieldDescriptor::new(
        "DefaultCurrencyIsoCode",
        "default_currency_iso_code",
        FieldType::Int,
        "xsd:int",
    )
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "LanguageLocaleKey",
        "language_locale_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "en_US", "de", "es", "fr", "it", "ja", "sv", "ko", "zh_TW", "zh_CN", "pt_BR", "nl_NL",
        "da", "th", "fi", "ru", "es_MX", "no", "hu", "pl", "cs", "tr", "in", "ro", "vi", "uk",
        "iw", "el", "bg", "en_GB", "ar", "sk", "pt_PT", "hr", "sl", "fr_CA", "ka", "sr", "sh",
        "en_AU", "en_MY", "en_IN", "en_PH", "en_CA", "ro_MD", "bs", "mk", "lv", "lt", "et", "sq",
        "sh_ME", "mt", "ga", "eu", "cy", "is", "cac", "quc", "cak", "ms", "tl", "lb", "rm", "hy",
        "hi", "ur", "bn", "de_AT", "de_CH", "ta", "ar_DZ", "ar_BH", "ar_EG", "ar_IQ", "ar_JO",
        "ar_KW", "ar_LB", "ar_LY", "ar_MA", "ar_OM", "ar_QA", "ar_SA", "ar_SD", "ar_SY", "ar_TN",
        "ar_AE", "ar_YE", "zh_SG", "zh_HK", "en_HK", "en_IE", "en_SG", "en_ZA", "fr_BE", "fr_LU",
        "fr_CH", "de_BE", "de_LU", "it_CH", "nl_BE", "es_AR", "es_BO", "es_CL", "es_CO", "es_CR",
        "es_DO", "es_EC", "es_SV", "es_GT", "es_HN", "es_NI", "es_PA", "es_PY", "es_PE", "es_PR",
        "es_US", "es_UY", "es_VE", "ca", "af", "sw", "zu", "xh", "te", "ml", "kn", "mr", "gu",
        "pa", "en_NZ", "mi", "my", "fa", "km", "am", "kk", "ht", "sm", "haw", "zh_MY", "ru_LT",
        "ru_PL", "ru_AM", "ru_KZ", "ru_KG", "ru_BY", "ru_MD", "ru_UA", "en_AE", "en_BE", "en_CY",
        "en_DE", "en_IL", "en_IT", "en_NL", "en_MT", "en_ES", "en_PL", "en_DK", "en_SE", "en_NO",
        "en_FR", "en_HU", "en_CZ", "en_SK", "en_RO", "en_CH", "en_AL", "en_AD", "en_AG", "en_AT",
        "en_BS", "en_BB", "en_BZ", "en_BA", "en_BG", "en_HR", "en_DM", "en_EE", "en_FI", "en_GI",
        "en_GR", "en_GD", "en_GY", "en_IS", "en_JM", "en_JP", "en_LV", "en_LI", "en_LT", "en_LU",
        "en_MC", "en_ME", "en_MK", "en_PT", "en_RS", "en_SI", "en_KR", "en_KN", "en_LC", "en_VC",
        "en_TW", "en_TH", "en_TT", "en_TR", "nl_SR", "fr_HT", "de_LI", "es_AD", "sv_FI", "pt_AO",
        "en_MU", "en_SA", "en_MX", "en_BR", "el_CY", "fr_MA", "kl", "ji", "hmn",
    ]),
    SObjectFieldDescriptor::new(
        "ReceivesInfoEmails",
        "receives_info_emails",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "ReceivesAdminInfoEmails",
        "receives_admin_info_emails",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "PreferencesRequireOpportunityProducts",
        "preferences_require_opportunity_products",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "PreferencesTransactionSecurityPolicy",
        "preferences_transaction_security_policy",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "PreferencesConsentManagementEnabled",
        "preferences_consent_management_enabled",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "PreferencesAutoSelectIndividualOnMerge",
        "preferences_auto_select_individual_on_merge",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "PreferencesLightningLoginEnabled",
        "preferences_lightning_login_enabled",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "PreferencesOnlyLLPermUserAllowed",
        "preferences_only_ll_perm_user_allowed",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "FiscalYearStartMonth",
        "fiscal_year_start_month",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "UsesStartDateAsFiscalYearName",
        "uses_start_date_as_fiscal_year_name",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "DefaultAccountAccess",
        "default_account_access",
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
        "None",
        "Read",
        "Edit",
        "ControlledByLeadOrContact",
        "ControlledByCampaign",
    ]),
    SObjectFieldDescriptor::new(
        "DefaultContactAccess",
        "default_contact_access",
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
    .with_picklist_values(&["None", "Read", "Edit", "ControlledByParent"]),
    SObjectFieldDescriptor::new(
        "DefaultOpportunityAccess",
        "default_opportunity_access",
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
        "None",
        "Read",
        "Edit",
        "ControlledByLeadOrContact",
        "ControlledByCampaign",
    ]),
    SObjectFieldDescriptor::new(
        "DefaultLeadAccess",
        "default_lead_access",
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
    .with_picklist_values(&["None", "Read", "Edit", "ReadEditTransfer"]),
    SObjectFieldDescriptor::new(
        "DefaultCaseAccess",
        "default_case_access",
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
    .with_picklist_values(&["None", "Read", "Edit", "ReadEditTransfer"]),
    SObjectFieldDescriptor::new(
        "DefaultCalendarAccess",
        "default_calendar_access",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "HideDetails",
        "HideDetailsInsert",
        "ShowDetails",
        "ShowDetailsInsert",
        "AllowEdits",
    ]),
    SObjectFieldDescriptor::new(
        "DefaultPricebookAccess",
        "default_pricebook_access",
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
    .with_picklist_values(&["None", "Read", "ReadSelect"]),
    SObjectFieldDescriptor::new(
        "DefaultCampaignAccess",
        "default_campaign_access",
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
    .with_picklist_values(&["None", "Read", "Edit", "All"]),
    SObjectFieldDescriptor::new(
        "HomepageHtml",
        "homepage_html",
        FieldType::TextArea,
        "xsd:string",
    )
    .with_extra_type_info("plaintextarea")
    .with_nillable(true)
    .with_updateable(true)
    .with_length(32000)
    .with_byte_length(96000),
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
        "ComplianceBccEmail",
        "compliance_bcc_email",
        FieldType::Email,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new("UiSkin", "ui_skin", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_restricted_picklist(true)
        .with_picklist_values(&["Theme1", "Theme2", "PortalDefault", "Webstore", "Theme3"]),
    SObjectFieldDescriptor::new(
        "SignupCountryIsoCode",
        "signup_country_iso_code",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(2)
    .with_byte_length(6),
    SObjectFieldDescriptor::new(
        "TrialExpirationDate",
        "trial_expiration_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "NumKnowledgeService",
        "num_knowledge_service",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "OrganizationType",
        "organization_type",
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
        "Team Edition",
        "Professional Edition",
        "Enterprise Edition",
        "Developer Edition",
        "Personal Edition",
        "Unlimited Edition",
        "Contact Manager Edition",
        "Base Edition",
    ]),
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
    .with_id_lookup(true)
    .with_length(15)
    .with_byte_length(45),
    SObjectFieldDescriptor::new(
        "InstanceName",
        "instance_name",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120),
    SObjectFieldDescriptor::new("IsSandbox", "is_sandbox", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "UsesWebToLead",
        "uses_web_to_lead",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "WebToLeadDefaultOwnerId",
        "web_to_lead_default_owner_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["Group", "User"])
    .with_polymorphic_foreign_key(true),
    SObjectFieldDescriptor::new(
        "WebToLeadDefaultCreatorId",
        "web_to_lead_default_creator_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["User"]),
    SObjectFieldDescriptor::new(
        "WebToLeadEmailTemplateId",
        "web_to_lead_email_template_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["EmailTemplate"]),
    SObjectFieldDescriptor::new(
        "DailyWebToLeadLimit",
        "daily_web_to_lead_limit",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "DailyWebToLeadCount",
        "daily_web_to_lead_count",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "LastWebToLeadDate",
        "last_web_to_lead_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "UsesWebToCase",
        "uses_web_to_case",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "WebToCaseDefaultOwnerId",
        "web_to_case_default_owner_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["Group", "User"])
    .with_polymorphic_foreign_key(true),
    SObjectFieldDescriptor::new(
        "WebToCaseDefaultCreatorId",
        "web_to_case_default_creator_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["User"]),
    SObjectFieldDescriptor::new(
        "WebToCaseEmailTemplateId",
        "web_to_case_email_template_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["EmailTemplate"]),
    SObjectFieldDescriptor::new(
        "WebToCaseAssignedEmailTemplateId",
        "web_to_case_assigned_email_template_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["EmailTemplate"]),
    SObjectFieldDescriptor::new(
        "WebToCaseCreatedEmailTemplateId",
        "web_to_case_created_email_template_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["EmailTemplate"]),
    SObjectFieldDescriptor::new(
        "WebToCaseDefaultOrigin",
        "web_to_case_default_origin",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120),
    SObjectFieldDescriptor::new(
        "DailyWebToCaseLimit",
        "daily_web_to_case_limit",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "DailyWebToCaseCount",
        "daily_web_to_case_count",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "LastWebToCaseDate",
        "last_web_to_case_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "MonthlyPageViewsUsed",
        "monthly_page_views_used",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "MonthlyPageViewsEntitlement",
        "monthly_page_views_entitlement",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "IsReadOnly",
        "is_read_only",
        FieldType::Boolean,
        "xsd:boolean",
    )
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
];

/// The named child relationships, ordered by relationship name.
static CHILD_RELATIONSHIPS: [ChildRelationship; 13] = [
    ChildRelationship::new(
        "AnalysisConfigurations",
        "AnalysisConfiguration",
        "FolderId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("AnalysisSetups", "AnalysisSetup", "FolderId").with_cascade_delete(true),
    ChildRelationship::new(
        "ApprovalSubmissions",
        "ApprovalSubmission",
        "RelatedRecordId",
    ),
    ChildRelationship::new("ApprovalWorkItems", "ApprovalWorkItem", "RelatedRecordId"),
    ChildRelationship::new(
        "AttachedContentDocuments",
        "AttachedContentDocument",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "AttachedContentNotes",
        "AttachedContentNote",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("CombinedAttachments", "CombinedAttachment", "ParentId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "ContentDocumentContext",
        "AssessmentTaskContentDocument",
        "ContentContextId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "ContentDocumentLinks",
        "ContentDocumentLink",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("CustomBrands", "CustomBrand", "ParentId").with_cascade_delete(true),
    ChildRelationship::new(
        "FlowOrchestrationWorkItems",
        "FlowOrchestrationWorkItem",
        "RelatedRecordId",
    ),
    ChildRelationship::new("GVTaskContexts", "GenericVisitTaskContext", "ContextId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "OmniInteractionAccessConfigs",
        "OmniInteractionAccessConfig",
        "SetupOwnerId",
    )
    .with_cascade_delete(true),
];

/// The typed references of [`Organization`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(all(feature = "sobject-organization", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(all(feature = "sobject-organization", feature = "sobject-user"))]
    impl super::super::Reference for CreatedBy {
        type From = super::Organization;
        type To = super::super::user::User;
        const FIELD: super::OrganizationField = super::OrganizationField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(all(feature = "sobject-organization", feature = "sobject-user"))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(all(feature = "sobject-organization", feature = "sobject-user"))]
    impl super::super::Reference for LastModifiedBy {
        type From = super::Organization;
        type To = super::super::user::User;
        const FIELD: super::OrganizationField = super::OrganizationField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }
}
