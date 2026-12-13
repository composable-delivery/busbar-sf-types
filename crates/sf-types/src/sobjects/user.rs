//! The `User` object, generated from its describe at API version 68.0.
//!
//! | Item | |
//! |---|---|
//! | [`User`] | the record, read from the server |
//! | [`NewUser`] | the fields a create sends |
//! | [`UserField`] | one variant per field, with its facts |
//! | [`UserGeocodeAccuracyValue`] | the values of `GeocodeAccuracy` |
//! | [`UserTimeZoneSidKeyValue`] | the values of `TimeZoneSidKey` |
//! | [`UserLocaleSidKeyValue`] | the values of `LocaleSidKey` |
//! | [`UserEmailEncodingKeyValue`] | the values of `EmailEncodingKey` |
//! | [`UserUserTypeValue`] | the values of `UserType` |
//! | [`UserStartDayValue`] | the values of `StartDay` |
//! | [`UserEndDayValue`] | the values of `EndDay` |
//! | [`UserLanguageLocaleKeyValue`] | the values of `LanguageLocaleKey` |
//! | [`UserPortalRoleValue`] | the values of `PortalRole` |
//! | [`UserDigestFrequencyValue`] | the values of `DigestFrequency` |
//! | [`UserDefaultGroupNotificationFrequencyValue`] | the values of `DefaultGroupNotificationFrequency` |
//! | [`USER_SOBJECT_DESCRIPTOR`] | the object's facts |
//!
//! Each restricted picklist is a closed enum implementing [`ListedValue`], which a create sends;
//! the record holds a [`Picklist`] of it, which keeps any text read. The object has no secret
//! field, so the module has no `UserWithoutSecrets`; see [the secret
//! rule](super#a-field-that-holds-a-secret) for its shape. For an object with a createable secret
//! field, such as `PackageInstallRequest`, the `New<Object>` type leaves that field out and lists
//! it in [`NewRecord::SUPPLIED_AT_SEND`]; here that list is empty, and every type but the field
//! enum is a full serde value.
//!
//! Every `datetime` field is a [`DateTime`], which writes three fraction digits when the
//! millisecond is not zero.

use serde::{Deserialize, Serialize};

use super::{
    Address, ChildRelationship, DateTime, FieldType, ListedValue, NewRecord, Picklist, Record,
    RecordField, SObjectApi, SObjectDescriptor, SObjectFieldDescriptor,
};
use crate::record_id::{KeyPrefix, RecordId};

/// A `User` record (key prefix `005`).
///
/// Every field is an `Option`, so a record read with only some of its fields deserializes.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::user::User;
///
/// let record: User =
///     serde_json::from_str(r#"{"attributes": {"type": "User"}}"#)?;
/// assert!(record.id.is_none());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct User {
    /// `Id`: the record's ID. Set by Salesforce.
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<RecordId>,
    /// `Username`: text of at most 80 characters. Required on create; updateable.
    #[serde(rename = "Username", default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// `LastName`: text of at most 80 characters. Required on create; updateable.
    #[serde(rename = "LastName", default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// `FirstName`: text of at most 40 characters. Set on create; updateable.
    #[serde(rename = "FirstName", default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// `Name`: text of at most 121 characters. Set by Salesforce.
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `CompanyName`: text of at most 80 characters. Set on create; updateable.
    #[serde(
        rename = "CompanyName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub company_name: Option<String>,
    /// `Division`: text of at most 80 characters. Set on create; updateable.
    #[serde(rename = "Division", default, skip_serializing_if = "Option::is_none")]
    pub division: Option<String>,
    /// `Department`: text of at most 80 characters. Set on create; updateable.
    #[serde(
        rename = "Department",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub department: Option<String>,
    /// `Title`: text of at most 80 characters. Set on create; updateable.
    #[serde(rename = "Title", default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `Street`: long text of at most 255 characters. Set on create; updateable.
    #[serde(rename = "Street", default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// `City`: text of at most 40 characters. Set on create; updateable.
    #[serde(rename = "City", default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// `State`: text of at most 80 characters. Set on create; updateable.
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `PostalCode`: text of at most 20 characters. Set on create; updateable.
    #[serde(
        rename = "PostalCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub postal_code: Option<String>,
    /// `Country`: text of at most 80 characters. Set on create; updateable.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Latitude`: a number. Set on create; updateable.
    #[serde(rename = "Latitude", default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// `Longitude`: a number. Set on create; updateable.
    #[serde(rename = "Longitude", default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    /// `GeocodeAccuracy`: one of [`UserGeocodeAccuracyValue`]. Set on create; updateable.
    #[serde(
        rename = "GeocodeAccuracy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub geocode_accuracy: Option<Picklist<UserGeocodeAccuracyValue>>,
    /// `Address`: an address. Set by Salesforce.
    #[serde(rename = "Address", default, skip_serializing_if = "Option::is_none")]
    pub address: Option<Address>,
    /// `Email`: an email address. Required on create; updateable.
    #[serde(rename = "Email", default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// `EmailPreferencesAutoBcc`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "EmailPreferencesAutoBcc",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_preferences_auto_bcc: Option<bool>,
    /// `EmailPreferencesAutoBccStayInTouch`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "EmailPreferencesAutoBccStayInTouch",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_preferences_auto_bcc_stay_in_touch: Option<bool>,
    /// `EmailPreferencesStayInTouchReminder`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "EmailPreferencesStayInTouchReminder",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_preferences_stay_in_touch_reminder: Option<bool>,
    /// `SenderEmail`: an email address. Set on create; updateable.
    #[serde(
        rename = "SenderEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_email: Option<String>,
    /// `SenderName`: text of at most 80 characters. Set on create; updateable.
    #[serde(
        rename = "SenderName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_name: Option<String>,
    /// `Signature`: long text of at most 1333 characters. Set on create; updateable.
    #[serde(rename = "Signature", default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// `StayInTouchSubject`: text of at most 80 characters. Set on create; updateable.
    #[serde(
        rename = "StayInTouchSubject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_subject: Option<String>,
    /// `StayInTouchSignature`: long text of at most 512 characters. Set on create; updateable.
    #[serde(
        rename = "StayInTouchSignature",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_signature: Option<String>,
    /// `StayInTouchNote`: text of at most 512 characters. Set on create; updateable.
    #[serde(
        rename = "StayInTouchNote",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_note: Option<String>,
    /// `Phone`: a phone number. Set on create; updateable.
    #[serde(rename = "Phone", default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// `Fax`: a phone number. Set on create; updateable.
    #[serde(rename = "Fax", default, skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    /// `MobilePhone`: a phone number. Set on create; updateable.
    #[serde(
        rename = "MobilePhone",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub mobile_phone: Option<String>,
    /// `Alias`: text of at most 8 characters. Required on create; updateable.
    #[serde(rename = "Alias", default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// `CommunityNickname`: text of at most 40 characters. Required on create; updateable.
    #[serde(
        rename = "CommunityNickname",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub community_nickname: Option<String>,
    /// `BadgeText`: text of at most 80 characters. Set by Salesforce.
    #[serde(rename = "BadgeText", default, skip_serializing_if = "Option::is_none")]
    pub badge_text: Option<String>,
    /// `IsActive`: `true` or `false`. Set on create; updateable.
    #[serde(rename = "IsActive", default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// `TimeZoneSidKey`: one of [`UserTimeZoneSidKeyValue`]. Required on create; updateable.
    #[serde(
        rename = "TimeZoneSidKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub time_zone_sid_key: Option<Picklist<UserTimeZoneSidKeyValue>>,
    /// `UserRoleId`: a reference to `UserRole` (relationship `UserRole`). Set on create;
    /// updateable.
    #[serde(
        rename = "UserRoleId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_role_id: Option<RecordId>,
    /// `LocaleSidKey`: one of [`UserLocaleSidKeyValue`]. Required on create; updateable.
    #[serde(
        rename = "LocaleSidKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub locale_sid_key: Option<Picklist<UserLocaleSidKeyValue>>,
    /// `ReceivesInfoEmails`: `true` or `false`. Set on create; updateable.
    #[serde(
        rename = "ReceivesInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_info_emails: Option<bool>,
    /// `ReceivesAdminInfoEmails`: `true` or `false`. Set on create; updateable.
    #[serde(
        rename = "ReceivesAdminInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_admin_info_emails: Option<bool>,
    /// `EmailEncodingKey`: one of [`UserEmailEncodingKeyValue`]. Required on create; updateable.
    #[serde(
        rename = "EmailEncodingKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub email_encoding_key: Option<Picklist<UserEmailEncodingKeyValue>>,
    /// `DefaultCurrencyIsoCode`: a picklist value, as text. Set on create; updateable.
    #[serde(
        rename = "DefaultCurrencyIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_currency_iso_code: Option<String>,
    /// `CurrencyIsoCode`: a picklist value, as text. Set on create; updateable.
    #[serde(
        rename = "CurrencyIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub currency_iso_code: Option<String>,
    /// `ProfileId`: a reference to `Profile` (relationship `Profile`). Required on create;
    /// updateable.
    #[serde(rename = "ProfileId", default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<RecordId>,
    /// `UserType`: one of [`UserUserTypeValue`]. Set by Salesforce.
    #[serde(rename = "UserType", default, skip_serializing_if = "Option::is_none")]
    pub user_type: Option<Picklist<UserUserTypeValue>>,
    /// `StartDay`: one of [`UserStartDayValue`]. Set on create; updateable.
    #[serde(rename = "StartDay", default, skip_serializing_if = "Option::is_none")]
    pub start_day: Option<Picklist<UserStartDayValue>>,
    /// `EndDay`: one of [`UserEndDayValue`]. Set on create; updateable.
    #[serde(rename = "EndDay", default, skip_serializing_if = "Option::is_none")]
    pub end_day: Option<Picklist<UserEndDayValue>>,
    /// `LanguageLocaleKey`: one of [`UserLanguageLocaleKeyValue`]. Required on create; updateable.
    #[serde(
        rename = "LanguageLocaleKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub language_locale_key: Option<Picklist<UserLanguageLocaleKeyValue>>,
    /// `EmployeeNumber`: text of at most 20 characters. Set on create; updateable.
    #[serde(
        rename = "EmployeeNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub employee_number: Option<String>,
    /// `DelegatedApproverId`: a reference to `Group` or `User`. Set on create; updateable.
    #[serde(
        rename = "DelegatedApproverId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delegated_approver_id: Option<RecordId>,
    /// `ManagerId`: a reference to `User` (relationship `Manager`). Set on create; updateable.
    #[serde(rename = "ManagerId", default, skip_serializing_if = "Option::is_none")]
    pub manager_id: Option<RecordId>,
    /// `LastLoginDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastLoginDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_login_date: Option<DateTime>,
    /// `LastPasswordChangeDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "LastPasswordChangeDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_password_change_date: Option<DateTime>,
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
    /// `PasswordExpirationDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "PasswordExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub password_expiration_date: Option<DateTime>,
    /// `NumberOfFailedLogins`: a whole number. Set by Salesforce.
    #[serde(
        rename = "NumberOfFailedLogins",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub number_of_failed_logins: Option<i32>,
    /// `SuAccessExpirationDate`: a date. Set by Salesforce.
    #[cfg_attr(feature = "schemars", schemars(with = "Option<String>", extend("format" = "date")))]
    #[serde(
        rename = "SuAccessExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub su_access_expiration_date: Option<jiff::civil::Date>,
    /// `OfflineTrialExpirationDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "OfflineTrialExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub offline_trial_expiration_date: Option<DateTime>,
    /// `OfflinePdaTrialExpirationDate`: an instant. Set by Salesforce.
    #[serde(
        rename = "OfflinePdaTrialExpirationDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub offline_pda_trial_expiration_date: Option<DateTime>,
    /// `UserPermissionsMarketingUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsMarketingUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_marketing_user: Option<bool>,
    /// `UserPermissionsOfflineUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsOfflineUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_offline_user: Option<bool>,
    /// `UserPermissionsAvantgoUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsAvantgoUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_avantgo_user: Option<bool>,
    /// `UserPermissionsCallCenterAutoLogin`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsCallCenterAutoLogin",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_call_center_auto_login: Option<bool>,
    /// `UserPermissionsSFContentUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsSFContentUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_sf_content_user: Option<bool>,
    /// `UserPermissionsKnowledgeUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsKnowledgeUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_knowledge_user: Option<bool>,
    /// `UserPermissionsInteractionUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsInteractionUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_interaction_user: Option<bool>,
    /// `UserPermissionsSupportUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsSupportUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_support_user: Option<bool>,
    /// `UserPermissionsJigsawProspectingUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsJigsawProspectingUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_jigsaw_prospecting_user: Option<bool>,
    /// `UserPermissionsWorkDotComUserFeature`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPermissionsWorkDotComUserFeature",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_permissions_work_dot_com_user_feature: Option<bool>,
    /// `ForecastEnabled`: `true` or `false`. Set on create; updateable.
    #[serde(
        rename = "ForecastEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forecast_enabled: Option<bool>,
    /// `UserPreferencesActivityRemindersPopup`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesActivityRemindersPopup",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_activity_reminders_popup: Option<bool>,
    /// `UserPreferencesEventRemindersCheckboxDefault`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesEventRemindersCheckboxDefault",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_event_reminders_checkbox_default: Option<bool>,
    /// `UserPreferencesTaskRemindersCheckboxDefault`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesTaskRemindersCheckboxDefault",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_task_reminders_checkbox_default: Option<bool>,
    /// `UserPreferencesReminderSoundOff`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesReminderSoundOff",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_reminder_sound_off: Option<bool>,
    /// `UserPreferencesDisableAllFeedsEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableAllFeedsEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_all_feeds_email: Option<bool>,
    /// `UserPreferencesDisableFollowersEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableFollowersEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_followers_email: Option<bool>,
    /// `UserPreferencesDisableProfilePostEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableProfilePostEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_profile_post_email: Option<bool>,
    /// `UserPreferencesDisableChangeCommentEmail`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDisableChangeCommentEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_change_comment_email: Option<bool>,
    /// `UserPreferencesDisableLaterCommentEmail`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDisableLaterCommentEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_later_comment_email: Option<bool>,
    /// `UserPreferencesDisProfPostCommentEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisProfPostCommentEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dis_prof_post_comment_email: Option<bool>,
    /// `UserPreferencesContentNoEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesContentNoEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_content_no_email: Option<bool>,
    /// `UserPreferencesContentEmailAsAndWhen`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesContentEmailAsAndWhen",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_content_email_as_and_when: Option<bool>,
    /// `UserPreferencesApexPagesDeveloperMode`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesApexPagesDeveloperMode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_apex_pages_developer_mode: Option<bool>,
    /// `UserPreferencesReceiveNoNotificationsAsApprover`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesReceiveNoNotificationsAsApprover",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_receive_no_notifications_as_approver: Option<bool>,
    /// `UserPreferencesReceiveNotificationsAsDelegatedApprover`: `true` or `false`. Required on
    /// create; updateable.
    #[serde(
        rename = "UserPreferencesReceiveNotificationsAsDelegatedApprover",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_receive_notifications_as_delegated_approver: Option<bool>,
    /// `UserPreferencesHideCSNGetChatterMobileTask`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideCSNGetChatterMobileTask",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_csn_get_chatter_mobile_task: Option<bool>,
    /// `UserPreferencesDisableMentionsPostEmail`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDisableMentionsPostEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_mentions_post_email: Option<bool>,
    /// `UserPreferencesDisMentionsCommentEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisMentionsCommentEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dis_mentions_comment_email: Option<bool>,
    /// `UserPreferencesHideCSNDesktopTask`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHideCSNDesktopTask",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_csn_desktop_task: Option<bool>,
    /// `UserPreferencesHideChatterOnboardingSplash`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideChatterOnboardingSplash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_chatter_onboarding_splash: Option<bool>,
    /// `UserPreferencesHideSecondChatterOnboardingSplash`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideSecondChatterOnboardingSplash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_second_chatter_onboarding_splash: Option<bool>,
    /// `UserPreferencesDisCommentAfterLikeEmail`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDisCommentAfterLikeEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dis_comment_after_like_email: Option<bool>,
    /// `UserPreferencesDisableLikeEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableLikeEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_like_email: Option<bool>,
    /// `UserPreferencesSortFeedByComment`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesSortFeedByComment",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_sort_feed_by_comment: Option<bool>,
    /// `UserPreferencesDisableMessageEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableMessageEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_message_email: Option<bool>,
    /// `UserPreferencesDismissRecordChannelsSuggestedObjects`: `true` or `false`. Required on
    /// create; updateable.
    #[serde(
        rename = "UserPreferencesDismissRecordChannelsSuggestedObjects",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dismiss_record_channels_suggested_objects: Option<bool>,
    /// `UserPreferencesJigsawListUser`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesJigsawListUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_jigsaw_list_user: Option<bool>,
    /// `UserPreferencesDisableBookmarkEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableBookmarkEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_bookmark_email: Option<bool>,
    /// `UserPreferencesDisableSharePostEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableSharePostEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_share_post_email: Option<bool>,
    /// `UserPreferencesActionLauncherEinsteinGptConsent`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesActionLauncherEinsteinGptConsent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_action_launcher_einstein_gpt_consent: Option<bool>,
    /// `UserPreferencesAssistiveActionsEnabledInActionLauncher`: `true` or `false`. Required on
    /// create; updateable.
    #[serde(
        rename = "UserPreferencesAssistiveActionsEnabledInActionLauncher",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_assistive_actions_enabled_in_action_launcher: Option<bool>,
    /// `UserPreferencesEnableAutoSubForFeeds`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesEnableAutoSubForFeeds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_enable_auto_sub_for_feeds: Option<bool>,
    /// `UserPreferencesDisableFileShareNotificationsForApi`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDisableFileShareNotificationsForApi",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_file_share_notifications_for_api: Option<bool>,
    /// `UserPreferencesEnableLwrLexPilot`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesEnableLwrLexPilot",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_enable_lwr_lex_pilot: Option<bool>,
    /// `UserPreferencesShowTitleToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowTitleToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_title_to_external_users: Option<bool>,
    /// `UserPreferencesShowManagerToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowManagerToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_manager_to_external_users: Option<bool>,
    /// `UserPreferencesShowEmailToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowEmailToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_email_to_external_users: Option<bool>,
    /// `UserPreferencesShowWorkPhoneToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowWorkPhoneToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_work_phone_to_external_users: Option<bool>,
    /// `UserPreferencesShowMobilePhoneToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowMobilePhoneToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_mobile_phone_to_external_users: Option<bool>,
    /// `UserPreferencesShowFaxToExternalUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowFaxToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_fax_to_external_users: Option<bool>,
    /// `UserPreferencesShowStreetAddressToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowStreetAddressToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_street_address_to_external_users: Option<bool>,
    /// `UserPreferencesShowCityToExternalUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowCityToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_city_to_external_users: Option<bool>,
    /// `UserPreferencesShowStateToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowStateToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_state_to_external_users: Option<bool>,
    /// `UserPreferencesShowPostalCodeToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowPostalCodeToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_postal_code_to_external_users: Option<bool>,
    /// `UserPreferencesShowCountryToExternalUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowCountryToExternalUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_country_to_external_users: Option<bool>,
    /// `UserPreferencesShowProfilePicToGuestUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowProfilePicToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_profile_pic_to_guest_users: Option<bool>,
    /// `UserPreferencesShowTitleToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowTitleToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_title_to_guest_users: Option<bool>,
    /// `UserPreferencesShowCityToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowCityToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_city_to_guest_users: Option<bool>,
    /// `UserPreferencesShowStateToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowStateToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_state_to_guest_users: Option<bool>,
    /// `UserPreferencesShowPostalCodeToGuestUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowPostalCodeToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_postal_code_to_guest_users: Option<bool>,
    /// `UserPreferencesShowCountryToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowCountryToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_country_to_guest_users: Option<bool>,
    /// `UserPreferencesShowForecastingChangeSignals`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowForecastingChangeSignals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_forecasting_change_signals: Option<bool>,
    /// `UserPreferencesLiveAgentMiawSetupDeflection`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesLiveAgentMiawSetupDeflection",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_live_agent_miaw_setup_deflection: Option<bool>,
    /// `UserPreferencesHideS1BrowserUI`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHideS1BrowserUI",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_s_1_browser_ui: Option<bool>,
    /// `UserPreferencesDisableEndorsementEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesDisableEndorsementEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_disable_endorsement_email: Option<bool>,
    /// `UserPreferencesPathAssistantCollapsed`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesPathAssistantCollapsed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_path_assistant_collapsed: Option<bool>,
    /// `UserPreferencesCacheDiagnostics`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesCacheDiagnostics",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_cache_diagnostics: Option<bool>,
    /// `UserPreferencesShowEmailToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowEmailToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_email_to_guest_users: Option<bool>,
    /// `UserPreferencesShowManagerToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowManagerToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_manager_to_guest_users: Option<bool>,
    /// `UserPreferencesShowWorkPhoneToGuestUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowWorkPhoneToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_work_phone_to_guest_users: Option<bool>,
    /// `UserPreferencesShowMobilePhoneToGuestUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowMobilePhoneToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_mobile_phone_to_guest_users: Option<bool>,
    /// `UserPreferencesShowFaxToGuestUsers`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesShowFaxToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_fax_to_guest_users: Option<bool>,
    /// `UserPreferencesShowStreetAddressToGuestUsers`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowStreetAddressToGuestUsers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_street_address_to_guest_users: Option<bool>,
    /// `UserPreferencesLightningExperiencePreferred`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesLightningExperiencePreferred",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_lightning_experience_preferred: Option<bool>,
    /// `UserPreferencesPreviewLightning`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesPreviewLightning",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_preview_lightning: Option<bool>,
    /// `UserPreferencesHideEndUserOnboardingAssistantModal`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideEndUserOnboardingAssistantModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_end_user_onboarding_assistant_modal: Option<bool>,
    /// `UserPreferencesHideLightningMigrationModal`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideLightningMigrationModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_lightning_migration_modal: Option<bool>,
    /// `UserPreferencesHideSfxWelcomeMat`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHideSfxWelcomeMat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_sfx_welcome_mat: Option<bool>,
    /// `UserPreferencesHideBiggerPhotoCallout`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHideBiggerPhotoCallout",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_bigger_photo_callout: Option<bool>,
    /// `UserPreferencesGlobalNavBarWTShown`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesGlobalNavBarWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_global_nav_bar_wt_shown: Option<bool>,
    /// `UserPreferencesGlobalNavGridMenuWTShown`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesGlobalNavGridMenuWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_global_nav_grid_menu_wt_shown: Option<bool>,
    /// `UserPreferencesCreateLEXAppsWTShown`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesCreateLEXAppsWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_create_lex_apps_wt_shown: Option<bool>,
    /// `UserPreferencesFavoritesWTShown`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesFavoritesWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_favorites_wt_shown: Option<bool>,
    /// `UserPreferencesRecordHomeSectionCollapseWTShown`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesRecordHomeSectionCollapseWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_record_home_section_collapse_wt_shown: Option<bool>,
    /// `UserPreferencesRecordHomeReservedWTShown`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesRecordHomeReservedWTShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_record_home_reserved_wt_shown: Option<bool>,
    /// `UserPreferencesFavoritesShowTopFavorites`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesFavoritesShowTopFavorites",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_favorites_show_top_favorites: Option<bool>,
    /// `UserPreferencesMyS1WelcomeSplashShown`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesMyS1WelcomeSplashShown",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_my_s_1_welcome_splash_shown: Option<bool>,
    /// `UserPreferencesExcludeMailAppAttachments`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesExcludeMailAppAttachments",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_exclude_mail_app_attachments: Option<bool>,
    /// `UserPreferencesSuppressTaskSFXReminders`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesSuppressTaskSFXReminders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_suppress_task_sfx_reminders: Option<bool>,
    /// `UserPreferencesSuppressEventSFXReminders`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesSuppressEventSFXReminders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_suppress_event_sfx_reminders: Option<bool>,
    /// `UserPreferencesPreviewCustomTheme`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesPreviewCustomTheme",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_preview_custom_theme: Option<bool>,
    /// `UserPreferencesHasCelebrationBadge`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHasCelebrationBadge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_has_celebration_badge: Option<bool>,
    /// `UserPreferencesUserDebugModePref`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesUserDebugModePref",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_user_debug_mode_pref: Option<bool>,
    /// `UserPreferencesSRHOverrideActivities`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesSRHOverrideActivities",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_srh_override_activities: Option<bool>,
    /// `UserPreferencesNewLightningReportRunPageEnabled`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesNewLightningReportRunPageEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_new_lightning_report_run_page_enabled: Option<bool>,
    /// `UserPreferencesReverseOpenActivitiesView`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesReverseOpenActivitiesView",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_reverse_open_activities_view: Option<bool>,
    /// `UserPreferencesEmailSummarizationGptConsent`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesEmailSummarizationGptConsent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_email_summarization_gpt_consent: Option<bool>,
    /// `UserPreferencesShowTerritoryTimeZoneShifts`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowTerritoryTimeZoneShifts",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_territory_time_zone_shifts: Option<bool>,
    /// `UserPreferencesHasSentWarningEmail`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHasSentWarningEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_has_sent_warning_email: Option<bool>,
    /// `UserPreferencesHasSentWarningEmail238`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHasSentWarningEmail238",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_has_sent_warning_email_238: Option<bool>,
    /// `UserPreferencesHasSentWarningEmail240`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHasSentWarningEmail240",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_has_sent_warning_email_240: Option<bool>,
    /// `UserPreferencesDismissPersonalSpaceLegalMessage`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDismissPersonalSpaceLegalMessage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dismiss_personal_space_legal_message: Option<bool>,
    /// `UserPreferencesNativeEmailClient`: `true` or `false`. Required on create; updateable.
    #[serde(
        rename = "UserPreferencesNativeEmailClient",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_native_email_client: Option<bool>,
    /// `UserPreferencesDismissReuseUpdateReminderModal`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesDismissReuseUpdateReminderModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_dismiss_reuse_update_reminder_modal: Option<bool>,
    /// `UserPreferencesBRELookupTableWelcomeMat`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesBRELookupTableWelcomeMat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_bre_lookup_table_welcome_mat: Option<bool>,
    /// `UserPreferencesHideBrowseProductRedirectConfirmation`: `true` or `false`. Required on
    /// create; updateable.
    #[serde(
        rename = "UserPreferencesHideBrowseProductRedirectConfirmation",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_browse_product_redirect_confirmation: Option<bool>,
    /// `UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal`: `true` or `false`.
    /// Required on create; updateable.
    #[serde(
        rename = "UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_online_sales_app_tab_visibility_requirements_modal: Option<bool>,
    /// `UserPreferencesAIRelationshipResearchUserConsent`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesAIRelationshipResearchUserConsent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_ai_relationship_research_user_consent: Option<bool>,
    /// `UserPreferencesHideOnlineSalesAppWelcomeMat`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideOnlineSalesAppWelcomeMat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_online_sales_app_welcome_mat: Option<bool>,
    /// `UserPreferencesHideManagedEcaMobilePubModal`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideManagedEcaMobilePubModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_managed_eca_mobile_pub_modal: Option<bool>,
    /// `UserPreferencesGenAISummarizationUserConsent`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesGenAISummarizationUserConsent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_gen_ai_summarization_user_consent: Option<bool>,
    /// `UserPreferencesHideFlowTypeChangeConfirmationModal`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesHideFlowTypeChangeConfirmationModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_hide_flow_type_change_confirmation_modal: Option<bool>,
    /// `UserPreferencesShowForecastingRoundedAmounts`: `true` or `false`. Required on create;
    /// updateable.
    #[serde(
        rename = "UserPreferencesShowForecastingRoundedAmounts",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_preferences_show_forecasting_rounded_amounts: Option<bool>,
    /// `HasUserVerifiedPhone`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "HasUserVerifiedPhone",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_user_verified_phone: Option<bool>,
    /// `HasUserVerifiedEmail`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "HasUserVerifiedEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_user_verified_email: Option<bool>,
    /// `IsPartner`: `true` or `false`. Set by Salesforce.
    #[serde(rename = "IsPartner", default, skip_serializing_if = "Option::is_none")]
    pub is_partner: Option<bool>,
    /// `ContactId`: a reference to `Contact` (relationship `Contact`). Set on create; updateable.
    #[serde(rename = "ContactId", default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<RecordId>,
    /// `AccountId`: a reference to `Account` (relationship `Account`). Set by Salesforce.
    #[serde(rename = "AccountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<RecordId>,
    /// `CallCenterId`: a reference to `CallCenter`. Set on create; updateable.
    #[serde(
        rename = "CallCenterId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_center_id: Option<RecordId>,
    /// `Extension`: a phone number. Set on create; updateable.
    #[serde(rename = "Extension", default, skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// `PortalRole`: one of [`UserPortalRoleValue`]. Set on create; updateable.
    #[serde(
        rename = "PortalRole",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub portal_role: Option<Picklist<UserPortalRoleValue>>,
    /// `IsPortalEnabled`: `true` or `false`. Set by Salesforce on create; updateable.
    #[serde(
        rename = "IsPortalEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_portal_enabled: Option<bool>,
    /// `IsPortalSelfRegistered`: `true` or `false`. Set on create; not updateable.
    #[serde(
        rename = "IsPortalSelfRegistered",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_portal_self_registered: Option<bool>,
    /// `FederationIdentifier`: text of at most 512 characters. Set on create; updateable.
    #[serde(
        rename = "FederationIdentifier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub federation_identifier: Option<String>,
    /// `AboutMe`: long text of at most 1000 characters. Set on create; updateable.
    #[serde(rename = "AboutMe", default, skip_serializing_if = "Option::is_none")]
    pub about_me: Option<String>,
    /// `FullPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "FullPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub full_photo_url: Option<String>,
    /// `SmallPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "SmallPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub small_photo_url: Option<String>,
    /// `IsExtIndicatorVisible`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "IsExtIndicatorVisible",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_ext_indicator_visible: Option<bool>,
    /// `OutOfOfficeMessage`: text of at most 40 characters. Set by Salesforce.
    #[serde(
        rename = "OutOfOfficeMessage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub out_of_office_message: Option<String>,
    /// `MediumPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "MediumPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub medium_photo_url: Option<String>,
    /// `DigestFrequency`: one of [`UserDigestFrequencyValue`]. Set on create; updateable.
    #[serde(
        rename = "DigestFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub digest_frequency: Option<Picklist<UserDigestFrequencyValue>>,
    /// `DefaultGroupNotificationFrequency`: one of [`UserDefaultGroupNotificationFrequencyValue`].
    /// Set on create; updateable.
    #[serde(
        rename = "DefaultGroupNotificationFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_group_notification_frequency:
        Option<Picklist<UserDefaultGroupNotificationFrequencyValue>>,
    /// `JigsawImportLimitOverride`: a whole number. Set on create; updateable.
    #[serde(
        rename = "JigsawImportLimitOverride",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub jigsaw_import_limit_override: Option<i32>,
    /// `IsPrmSuperUser`: `true` or `false`. Set on create; updateable.
    #[serde(
        rename = "IsPrmSuperUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_prm_super_user: Option<bool>,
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
    /// `BannerPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "BannerPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub banner_photo_url: Option<String>,
    /// `SmallBannerPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "SmallBannerPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub small_banner_photo_url: Option<String>,
    /// `MediumBannerPhotoUrl`: a URL. Set by Salesforce.
    #[serde(
        rename = "MediumBannerPhotoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub medium_banner_photo_url: Option<String>,
    /// `IsProfilePhotoActive`: `true` or `false`. Set by Salesforce.
    #[serde(
        rename = "IsProfilePhotoActive",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_profile_photo_active: Option<bool>,
    /// `IndividualId`: a reference to `Individual` (relationship `Individual`). Set on create;
    /// updateable.
    #[serde(
        rename = "IndividualId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub individual_id: Option<RecordId>,
}

impl Record for User {
    const DESCRIPTOR: &'static SObjectDescriptor = &USER_SOBJECT_DESCRIPTOR;
    type Field = UserField;
    const FIELDS: &'static [UserField] = UserField::ALL;
}

/// The fields a create of a `User` sends.
///
/// `Username`, `LastName`, `Email`, `EmailPreferencesAutoBcc`,
/// `EmailPreferencesAutoBccStayInTouch`, `EmailPreferencesStayInTouchReminder`, `Alias`,
/// `CommunityNickname`, `TimeZoneSidKey`, `LocaleSidKey`, `EmailEncodingKey`, `ProfileId`,
/// `LanguageLocaleKey`, `UserPermissionsMarketingUser`, `UserPermissionsOfflineUser`,
/// `UserPermissionsAvantgoUser`, `UserPermissionsCallCenterAutoLogin`,
/// `UserPermissionsSFContentUser`, `UserPermissionsKnowledgeUser`,
/// `UserPermissionsInteractionUser`, `UserPermissionsSupportUser`,
/// `UserPermissionsJigsawProspectingUser`, `UserPermissionsWorkDotComUserFeature`,
/// `UserPreferencesActivityRemindersPopup`, `UserPreferencesEventRemindersCheckboxDefault`,
/// `UserPreferencesTaskRemindersCheckboxDefault`, `UserPreferencesReminderSoundOff`,
/// `UserPreferencesDisableAllFeedsEmail`, `UserPreferencesDisableFollowersEmail`,
/// `UserPreferencesDisableProfilePostEmail`, `UserPreferencesDisableChangeCommentEmail`,
/// `UserPreferencesDisableLaterCommentEmail`, `UserPreferencesDisProfPostCommentEmail`,
/// `UserPreferencesContentNoEmail`, `UserPreferencesContentEmailAsAndWhen`,
/// `UserPreferencesApexPagesDeveloperMode`, `UserPreferencesReceiveNoNotificationsAsApprover`,
/// `UserPreferencesReceiveNotificationsAsDelegatedApprover`,
/// `UserPreferencesHideCSNGetChatterMobileTask`, `UserPreferencesDisableMentionsPostEmail`,
/// `UserPreferencesDisMentionsCommentEmail`, `UserPreferencesHideCSNDesktopTask`,
/// `UserPreferencesHideChatterOnboardingSplash`,
/// `UserPreferencesHideSecondChatterOnboardingSplash`, `UserPreferencesDisCommentAfterLikeEmail`,
/// `UserPreferencesDisableLikeEmail`, `UserPreferencesSortFeedByComment`,
/// `UserPreferencesDisableMessageEmail`, `UserPreferencesDismissRecordChannelsSuggestedObjects`,
/// `UserPreferencesJigsawListUser`, `UserPreferencesDisableBookmarkEmail`,
/// `UserPreferencesDisableSharePostEmail`, `UserPreferencesActionLauncherEinsteinGptConsent`,
/// `UserPreferencesAssistiveActionsEnabledInActionLauncher`,
/// `UserPreferencesEnableAutoSubForFeeds`, `UserPreferencesDisableFileShareNotificationsForApi`,
/// `UserPreferencesEnableLwrLexPilot`, `UserPreferencesShowTitleToExternalUsers`,
/// `UserPreferencesShowManagerToExternalUsers`, `UserPreferencesShowEmailToExternalUsers`,
/// `UserPreferencesShowWorkPhoneToExternalUsers`, `UserPreferencesShowMobilePhoneToExternalUsers`,
/// `UserPreferencesShowFaxToExternalUsers`, `UserPreferencesShowStreetAddressToExternalUsers`,
/// `UserPreferencesShowCityToExternalUsers`, `UserPreferencesShowStateToExternalUsers`,
/// `UserPreferencesShowPostalCodeToExternalUsers`, `UserPreferencesShowCountryToExternalUsers`,
/// `UserPreferencesShowProfilePicToGuestUsers`, `UserPreferencesShowTitleToGuestUsers`,
/// `UserPreferencesShowCityToGuestUsers`, `UserPreferencesShowStateToGuestUsers`,
/// `UserPreferencesShowPostalCodeToGuestUsers`, `UserPreferencesShowCountryToGuestUsers`,
/// `UserPreferencesShowForecastingChangeSignals`, `UserPreferencesLiveAgentMiawSetupDeflection`,
/// `UserPreferencesHideS1BrowserUI`, `UserPreferencesDisableEndorsementEmail`,
/// `UserPreferencesPathAssistantCollapsed`, `UserPreferencesCacheDiagnostics`,
/// `UserPreferencesShowEmailToGuestUsers`, `UserPreferencesShowManagerToGuestUsers`,
/// `UserPreferencesShowWorkPhoneToGuestUsers`, `UserPreferencesShowMobilePhoneToGuestUsers`,
/// `UserPreferencesShowFaxToGuestUsers`, `UserPreferencesShowStreetAddressToGuestUsers`,
/// `UserPreferencesLightningExperiencePreferred`, `UserPreferencesPreviewLightning`,
/// `UserPreferencesHideEndUserOnboardingAssistantModal`,
/// `UserPreferencesHideLightningMigrationModal`, `UserPreferencesHideSfxWelcomeMat`,
/// `UserPreferencesHideBiggerPhotoCallout`, `UserPreferencesGlobalNavBarWTShown`,
/// `UserPreferencesGlobalNavGridMenuWTShown`, `UserPreferencesCreateLEXAppsWTShown`,
/// `UserPreferencesFavoritesWTShown`, `UserPreferencesRecordHomeSectionCollapseWTShown`,
/// `UserPreferencesRecordHomeReservedWTShown`, `UserPreferencesFavoritesShowTopFavorites`,
/// `UserPreferencesMyS1WelcomeSplashShown`, `UserPreferencesExcludeMailAppAttachments`,
/// `UserPreferencesSuppressTaskSFXReminders`, `UserPreferencesSuppressEventSFXReminders`,
/// `UserPreferencesPreviewCustomTheme`, `UserPreferencesHasCelebrationBadge`,
/// `UserPreferencesUserDebugModePref`, `UserPreferencesSRHOverrideActivities`,
/// `UserPreferencesNewLightningReportRunPageEnabled`, `UserPreferencesReverseOpenActivitiesView`,
/// `UserPreferencesEmailSummarizationGptConsent`, `UserPreferencesShowTerritoryTimeZoneShifts`,
/// `UserPreferencesHasSentWarningEmail`, `UserPreferencesHasSentWarningEmail238`,
/// `UserPreferencesHasSentWarningEmail240`, `UserPreferencesDismissPersonalSpaceLegalMessage`,
/// `UserPreferencesNativeEmailClient`, `UserPreferencesDismissReuseUpdateReminderModal`,
/// `UserPreferencesBRELookupTableWelcomeMat`,
/// `UserPreferencesHideBrowseProductRedirectConfirmation`,
/// `UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal`,
/// `UserPreferencesAIRelationshipResearchUserConsent`,
/// `UserPreferencesHideOnlineSalesAppWelcomeMat`, `UserPreferencesHideManagedEcaMobilePubModal`,
/// `UserPreferencesGenAISummarizationUserConsent`,
/// `UserPreferencesHideFlowTypeChangeConfirmationModal` and
/// `UserPreferencesShowForecastingRoundedAmounts` must be given.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct NewUser {
    /// `Username`: text of at most 80 characters. Required.
    #[serde(rename = "Username")]
    pub username: crate::values::Username,
    /// `LastName`: text of at most 80 characters. Required.
    #[serde(rename = "LastName")]
    pub last_name: String,
    /// `FirstName`: text of at most 40 characters.
    #[serde(rename = "FirstName", default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// `CompanyName`: text of at most 80 characters.
    #[serde(
        rename = "CompanyName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub company_name: Option<String>,
    /// `Division`: text of at most 80 characters.
    #[serde(rename = "Division", default, skip_serializing_if = "Option::is_none")]
    pub division: Option<String>,
    /// `Department`: text of at most 80 characters.
    #[serde(
        rename = "Department",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub department: Option<String>,
    /// `Title`: text of at most 80 characters.
    #[serde(rename = "Title", default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `Street`: long text of at most 255 characters.
    #[serde(rename = "Street", default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// `City`: text of at most 40 characters.
    #[serde(rename = "City", default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// `State`: text of at most 80 characters.
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// `PostalCode`: text of at most 20 characters.
    #[serde(
        rename = "PostalCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub postal_code: Option<String>,
    /// `Country`: text of at most 80 characters.
    #[serde(rename = "Country", default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// `Latitude`: a number.
    #[serde(rename = "Latitude", default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    /// `Longitude`: a number.
    #[serde(rename = "Longitude", default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    /// `GeocodeAccuracy`: one of [`UserGeocodeAccuracyValue`].
    #[serde(
        rename = "GeocodeAccuracy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub geocode_accuracy: Option<UserGeocodeAccuracyValue>,
    /// `Email`: an email address. Required.
    #[serde(rename = "Email")]
    pub email: String,
    /// `EmailPreferencesAutoBcc`: `true` or `false`. Required.
    #[serde(rename = "EmailPreferencesAutoBcc")]
    pub email_preferences_auto_bcc: bool,
    /// `EmailPreferencesAutoBccStayInTouch`: `true` or `false`. Required.
    #[serde(rename = "EmailPreferencesAutoBccStayInTouch")]
    pub email_preferences_auto_bcc_stay_in_touch: bool,
    /// `EmailPreferencesStayInTouchReminder`: `true` or `false`. Required.
    #[serde(rename = "EmailPreferencesStayInTouchReminder")]
    pub email_preferences_stay_in_touch_reminder: bool,
    /// `SenderEmail`: an email address.
    #[serde(
        rename = "SenderEmail",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_email: Option<String>,
    /// `SenderName`: text of at most 80 characters.
    #[serde(
        rename = "SenderName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_name: Option<String>,
    /// `Signature`: long text of at most 1333 characters.
    #[serde(rename = "Signature", default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// `StayInTouchSubject`: text of at most 80 characters.
    #[serde(
        rename = "StayInTouchSubject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_subject: Option<String>,
    /// `StayInTouchSignature`: long text of at most 512 characters.
    #[serde(
        rename = "StayInTouchSignature",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_signature: Option<String>,
    /// `StayInTouchNote`: text of at most 512 characters.
    #[serde(
        rename = "StayInTouchNote",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub stay_in_touch_note: Option<String>,
    /// `Phone`: a phone number.
    #[serde(rename = "Phone", default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// `Fax`: a phone number.
    #[serde(rename = "Fax", default, skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    /// `MobilePhone`: a phone number.
    #[serde(
        rename = "MobilePhone",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub mobile_phone: Option<String>,
    /// `Alias`: text of at most 8 characters. Required.
    #[serde(rename = "Alias")]
    pub alias: String,
    /// `CommunityNickname`: text of at most 40 characters. Required.
    #[serde(rename = "CommunityNickname")]
    pub community_nickname: String,
    /// `IsActive`: `true` or `false`.
    #[serde(rename = "IsActive", default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// `TimeZoneSidKey`: one of [`UserTimeZoneSidKeyValue`]. Required.
    #[serde(rename = "TimeZoneSidKey")]
    pub time_zone_sid_key: UserTimeZoneSidKeyValue,
    /// `UserRoleId`: a reference to `UserRole`.
    #[serde(
        rename = "UserRoleId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_role_id: Option<RecordId>,
    /// `LocaleSidKey`: one of [`UserLocaleSidKeyValue`]. Required.
    #[serde(rename = "LocaleSidKey")]
    pub locale_sid_key: UserLocaleSidKeyValue,
    /// `ReceivesInfoEmails`: `true` or `false`.
    #[serde(
        rename = "ReceivesInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_info_emails: Option<bool>,
    /// `ReceivesAdminInfoEmails`: `true` or `false`.
    #[serde(
        rename = "ReceivesAdminInfoEmails",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub receives_admin_info_emails: Option<bool>,
    /// `EmailEncodingKey`: one of [`UserEmailEncodingKeyValue`]. Required.
    #[serde(rename = "EmailEncodingKey")]
    pub email_encoding_key: UserEmailEncodingKeyValue,
    /// `DefaultCurrencyIsoCode`: a picklist value, as text.
    #[serde(
        rename = "DefaultCurrencyIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_currency_iso_code: Option<String>,
    /// `CurrencyIsoCode`: a picklist value, as text.
    #[serde(
        rename = "CurrencyIsoCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub currency_iso_code: Option<String>,
    /// `ProfileId`: a reference to `Profile`. Required.
    #[serde(rename = "ProfileId")]
    pub profile_id: RecordId,
    /// `StartDay`: one of [`UserStartDayValue`].
    #[serde(rename = "StartDay", default, skip_serializing_if = "Option::is_none")]
    pub start_day: Option<UserStartDayValue>,
    /// `EndDay`: one of [`UserEndDayValue`].
    #[serde(rename = "EndDay", default, skip_serializing_if = "Option::is_none")]
    pub end_day: Option<UserEndDayValue>,
    /// `LanguageLocaleKey`: one of [`UserLanguageLocaleKeyValue`]. Required.
    #[serde(rename = "LanguageLocaleKey")]
    pub language_locale_key: UserLanguageLocaleKeyValue,
    /// `EmployeeNumber`: text of at most 20 characters.
    #[serde(
        rename = "EmployeeNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub employee_number: Option<String>,
    /// `DelegatedApproverId`: a reference to `Group` or `User`.
    #[serde(
        rename = "DelegatedApproverId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delegated_approver_id: Option<RecordId>,
    /// `ManagerId`: a reference to `User`.
    #[serde(rename = "ManagerId", default, skip_serializing_if = "Option::is_none")]
    pub manager_id: Option<RecordId>,
    /// `UserPermissionsMarketingUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsMarketingUser")]
    pub user_permissions_marketing_user: bool,
    /// `UserPermissionsOfflineUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsOfflineUser")]
    pub user_permissions_offline_user: bool,
    /// `UserPermissionsAvantgoUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsAvantgoUser")]
    pub user_permissions_avantgo_user: bool,
    /// `UserPermissionsCallCenterAutoLogin`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsCallCenterAutoLogin")]
    pub user_permissions_call_center_auto_login: bool,
    /// `UserPermissionsSFContentUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsSFContentUser")]
    pub user_permissions_sf_content_user: bool,
    /// `UserPermissionsKnowledgeUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsKnowledgeUser")]
    pub user_permissions_knowledge_user: bool,
    /// `UserPermissionsInteractionUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsInteractionUser")]
    pub user_permissions_interaction_user: bool,
    /// `UserPermissionsSupportUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsSupportUser")]
    pub user_permissions_support_user: bool,
    /// `UserPermissionsJigsawProspectingUser`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsJigsawProspectingUser")]
    pub user_permissions_jigsaw_prospecting_user: bool,
    /// `UserPermissionsWorkDotComUserFeature`: `true` or `false`. Required.
    #[serde(rename = "UserPermissionsWorkDotComUserFeature")]
    pub user_permissions_work_dot_com_user_feature: bool,
    /// `ForecastEnabled`: `true` or `false`.
    #[serde(
        rename = "ForecastEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forecast_enabled: Option<bool>,
    /// `UserPreferencesActivityRemindersPopup`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesActivityRemindersPopup")]
    pub user_preferences_activity_reminders_popup: bool,
    /// `UserPreferencesEventRemindersCheckboxDefault`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesEventRemindersCheckboxDefault")]
    pub user_preferences_event_reminders_checkbox_default: bool,
    /// `UserPreferencesTaskRemindersCheckboxDefault`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesTaskRemindersCheckboxDefault")]
    pub user_preferences_task_reminders_checkbox_default: bool,
    /// `UserPreferencesReminderSoundOff`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesReminderSoundOff")]
    pub user_preferences_reminder_sound_off: bool,
    /// `UserPreferencesDisableAllFeedsEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableAllFeedsEmail")]
    pub user_preferences_disable_all_feeds_email: bool,
    /// `UserPreferencesDisableFollowersEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableFollowersEmail")]
    pub user_preferences_disable_followers_email: bool,
    /// `UserPreferencesDisableProfilePostEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableProfilePostEmail")]
    pub user_preferences_disable_profile_post_email: bool,
    /// `UserPreferencesDisableChangeCommentEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableChangeCommentEmail")]
    pub user_preferences_disable_change_comment_email: bool,
    /// `UserPreferencesDisableLaterCommentEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableLaterCommentEmail")]
    pub user_preferences_disable_later_comment_email: bool,
    /// `UserPreferencesDisProfPostCommentEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisProfPostCommentEmail")]
    pub user_preferences_dis_prof_post_comment_email: bool,
    /// `UserPreferencesContentNoEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesContentNoEmail")]
    pub user_preferences_content_no_email: bool,
    /// `UserPreferencesContentEmailAsAndWhen`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesContentEmailAsAndWhen")]
    pub user_preferences_content_email_as_and_when: bool,
    /// `UserPreferencesApexPagesDeveloperMode`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesApexPagesDeveloperMode")]
    pub user_preferences_apex_pages_developer_mode: bool,
    /// `UserPreferencesReceiveNoNotificationsAsApprover`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesReceiveNoNotificationsAsApprover")]
    pub user_preferences_receive_no_notifications_as_approver: bool,
    /// `UserPreferencesReceiveNotificationsAsDelegatedApprover`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesReceiveNotificationsAsDelegatedApprover")]
    pub user_preferences_receive_notifications_as_delegated_approver: bool,
    /// `UserPreferencesHideCSNGetChatterMobileTask`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideCSNGetChatterMobileTask")]
    pub user_preferences_hide_csn_get_chatter_mobile_task: bool,
    /// `UserPreferencesDisableMentionsPostEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableMentionsPostEmail")]
    pub user_preferences_disable_mentions_post_email: bool,
    /// `UserPreferencesDisMentionsCommentEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisMentionsCommentEmail")]
    pub user_preferences_dis_mentions_comment_email: bool,
    /// `UserPreferencesHideCSNDesktopTask`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideCSNDesktopTask")]
    pub user_preferences_hide_csn_desktop_task: bool,
    /// `UserPreferencesHideChatterOnboardingSplash`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideChatterOnboardingSplash")]
    pub user_preferences_hide_chatter_onboarding_splash: bool,
    /// `UserPreferencesHideSecondChatterOnboardingSplash`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideSecondChatterOnboardingSplash")]
    pub user_preferences_hide_second_chatter_onboarding_splash: bool,
    /// `UserPreferencesDisCommentAfterLikeEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisCommentAfterLikeEmail")]
    pub user_preferences_dis_comment_after_like_email: bool,
    /// `UserPreferencesDisableLikeEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableLikeEmail")]
    pub user_preferences_disable_like_email: bool,
    /// `UserPreferencesSortFeedByComment`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesSortFeedByComment")]
    pub user_preferences_sort_feed_by_comment: bool,
    /// `UserPreferencesDisableMessageEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableMessageEmail")]
    pub user_preferences_disable_message_email: bool,
    /// `UserPreferencesDismissRecordChannelsSuggestedObjects`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDismissRecordChannelsSuggestedObjects")]
    pub user_preferences_dismiss_record_channels_suggested_objects: bool,
    /// `UserPreferencesJigsawListUser`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesJigsawListUser")]
    pub user_preferences_jigsaw_list_user: bool,
    /// `UserPreferencesDisableBookmarkEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableBookmarkEmail")]
    pub user_preferences_disable_bookmark_email: bool,
    /// `UserPreferencesDisableSharePostEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableSharePostEmail")]
    pub user_preferences_disable_share_post_email: bool,
    /// `UserPreferencesActionLauncherEinsteinGptConsent`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesActionLauncherEinsteinGptConsent")]
    pub user_preferences_action_launcher_einstein_gpt_consent: bool,
    /// `UserPreferencesAssistiveActionsEnabledInActionLauncher`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesAssistiveActionsEnabledInActionLauncher")]
    pub user_preferences_assistive_actions_enabled_in_action_launcher: bool,
    /// `UserPreferencesEnableAutoSubForFeeds`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesEnableAutoSubForFeeds")]
    pub user_preferences_enable_auto_sub_for_feeds: bool,
    /// `UserPreferencesDisableFileShareNotificationsForApi`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableFileShareNotificationsForApi")]
    pub user_preferences_disable_file_share_notifications_for_api: bool,
    /// `UserPreferencesEnableLwrLexPilot`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesEnableLwrLexPilot")]
    pub user_preferences_enable_lwr_lex_pilot: bool,
    /// `UserPreferencesShowTitleToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowTitleToExternalUsers")]
    pub user_preferences_show_title_to_external_users: bool,
    /// `UserPreferencesShowManagerToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowManagerToExternalUsers")]
    pub user_preferences_show_manager_to_external_users: bool,
    /// `UserPreferencesShowEmailToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowEmailToExternalUsers")]
    pub user_preferences_show_email_to_external_users: bool,
    /// `UserPreferencesShowWorkPhoneToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowWorkPhoneToExternalUsers")]
    pub user_preferences_show_work_phone_to_external_users: bool,
    /// `UserPreferencesShowMobilePhoneToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowMobilePhoneToExternalUsers")]
    pub user_preferences_show_mobile_phone_to_external_users: bool,
    /// `UserPreferencesShowFaxToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowFaxToExternalUsers")]
    pub user_preferences_show_fax_to_external_users: bool,
    /// `UserPreferencesShowStreetAddressToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowStreetAddressToExternalUsers")]
    pub user_preferences_show_street_address_to_external_users: bool,
    /// `UserPreferencesShowCityToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowCityToExternalUsers")]
    pub user_preferences_show_city_to_external_users: bool,
    /// `UserPreferencesShowStateToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowStateToExternalUsers")]
    pub user_preferences_show_state_to_external_users: bool,
    /// `UserPreferencesShowPostalCodeToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowPostalCodeToExternalUsers")]
    pub user_preferences_show_postal_code_to_external_users: bool,
    /// `UserPreferencesShowCountryToExternalUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowCountryToExternalUsers")]
    pub user_preferences_show_country_to_external_users: bool,
    /// `UserPreferencesShowProfilePicToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowProfilePicToGuestUsers")]
    pub user_preferences_show_profile_pic_to_guest_users: bool,
    /// `UserPreferencesShowTitleToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowTitleToGuestUsers")]
    pub user_preferences_show_title_to_guest_users: bool,
    /// `UserPreferencesShowCityToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowCityToGuestUsers")]
    pub user_preferences_show_city_to_guest_users: bool,
    /// `UserPreferencesShowStateToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowStateToGuestUsers")]
    pub user_preferences_show_state_to_guest_users: bool,
    /// `UserPreferencesShowPostalCodeToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowPostalCodeToGuestUsers")]
    pub user_preferences_show_postal_code_to_guest_users: bool,
    /// `UserPreferencesShowCountryToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowCountryToGuestUsers")]
    pub user_preferences_show_country_to_guest_users: bool,
    /// `UserPreferencesShowForecastingChangeSignals`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowForecastingChangeSignals")]
    pub user_preferences_show_forecasting_change_signals: bool,
    /// `UserPreferencesLiveAgentMiawSetupDeflection`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesLiveAgentMiawSetupDeflection")]
    pub user_preferences_live_agent_miaw_setup_deflection: bool,
    /// `UserPreferencesHideS1BrowserUI`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideS1BrowserUI")]
    pub user_preferences_hide_s_1_browser_ui: bool,
    /// `UserPreferencesDisableEndorsementEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDisableEndorsementEmail")]
    pub user_preferences_disable_endorsement_email: bool,
    /// `UserPreferencesPathAssistantCollapsed`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesPathAssistantCollapsed")]
    pub user_preferences_path_assistant_collapsed: bool,
    /// `UserPreferencesCacheDiagnostics`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesCacheDiagnostics")]
    pub user_preferences_cache_diagnostics: bool,
    /// `UserPreferencesShowEmailToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowEmailToGuestUsers")]
    pub user_preferences_show_email_to_guest_users: bool,
    /// `UserPreferencesShowManagerToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowManagerToGuestUsers")]
    pub user_preferences_show_manager_to_guest_users: bool,
    /// `UserPreferencesShowWorkPhoneToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowWorkPhoneToGuestUsers")]
    pub user_preferences_show_work_phone_to_guest_users: bool,
    /// `UserPreferencesShowMobilePhoneToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowMobilePhoneToGuestUsers")]
    pub user_preferences_show_mobile_phone_to_guest_users: bool,
    /// `UserPreferencesShowFaxToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowFaxToGuestUsers")]
    pub user_preferences_show_fax_to_guest_users: bool,
    /// `UserPreferencesShowStreetAddressToGuestUsers`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowStreetAddressToGuestUsers")]
    pub user_preferences_show_street_address_to_guest_users: bool,
    /// `UserPreferencesLightningExperiencePreferred`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesLightningExperiencePreferred")]
    pub user_preferences_lightning_experience_preferred: bool,
    /// `UserPreferencesPreviewLightning`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesPreviewLightning")]
    pub user_preferences_preview_lightning: bool,
    /// `UserPreferencesHideEndUserOnboardingAssistantModal`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideEndUserOnboardingAssistantModal")]
    pub user_preferences_hide_end_user_onboarding_assistant_modal: bool,
    /// `UserPreferencesHideLightningMigrationModal`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideLightningMigrationModal")]
    pub user_preferences_hide_lightning_migration_modal: bool,
    /// `UserPreferencesHideSfxWelcomeMat`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideSfxWelcomeMat")]
    pub user_preferences_hide_sfx_welcome_mat: bool,
    /// `UserPreferencesHideBiggerPhotoCallout`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideBiggerPhotoCallout")]
    pub user_preferences_hide_bigger_photo_callout: bool,
    /// `UserPreferencesGlobalNavBarWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesGlobalNavBarWTShown")]
    pub user_preferences_global_nav_bar_wt_shown: bool,
    /// `UserPreferencesGlobalNavGridMenuWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesGlobalNavGridMenuWTShown")]
    pub user_preferences_global_nav_grid_menu_wt_shown: bool,
    /// `UserPreferencesCreateLEXAppsWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesCreateLEXAppsWTShown")]
    pub user_preferences_create_lex_apps_wt_shown: bool,
    /// `UserPreferencesFavoritesWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesFavoritesWTShown")]
    pub user_preferences_favorites_wt_shown: bool,
    /// `UserPreferencesRecordHomeSectionCollapseWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesRecordHomeSectionCollapseWTShown")]
    pub user_preferences_record_home_section_collapse_wt_shown: bool,
    /// `UserPreferencesRecordHomeReservedWTShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesRecordHomeReservedWTShown")]
    pub user_preferences_record_home_reserved_wt_shown: bool,
    /// `UserPreferencesFavoritesShowTopFavorites`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesFavoritesShowTopFavorites")]
    pub user_preferences_favorites_show_top_favorites: bool,
    /// `UserPreferencesMyS1WelcomeSplashShown`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesMyS1WelcomeSplashShown")]
    pub user_preferences_my_s_1_welcome_splash_shown: bool,
    /// `UserPreferencesExcludeMailAppAttachments`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesExcludeMailAppAttachments")]
    pub user_preferences_exclude_mail_app_attachments: bool,
    /// `UserPreferencesSuppressTaskSFXReminders`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesSuppressTaskSFXReminders")]
    pub user_preferences_suppress_task_sfx_reminders: bool,
    /// `UserPreferencesSuppressEventSFXReminders`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesSuppressEventSFXReminders")]
    pub user_preferences_suppress_event_sfx_reminders: bool,
    /// `UserPreferencesPreviewCustomTheme`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesPreviewCustomTheme")]
    pub user_preferences_preview_custom_theme: bool,
    /// `UserPreferencesHasCelebrationBadge`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHasCelebrationBadge")]
    pub user_preferences_has_celebration_badge: bool,
    /// `UserPreferencesUserDebugModePref`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesUserDebugModePref")]
    pub user_preferences_user_debug_mode_pref: bool,
    /// `UserPreferencesSRHOverrideActivities`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesSRHOverrideActivities")]
    pub user_preferences_srh_override_activities: bool,
    /// `UserPreferencesNewLightningReportRunPageEnabled`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesNewLightningReportRunPageEnabled")]
    pub user_preferences_new_lightning_report_run_page_enabled: bool,
    /// `UserPreferencesReverseOpenActivitiesView`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesReverseOpenActivitiesView")]
    pub user_preferences_reverse_open_activities_view: bool,
    /// `UserPreferencesEmailSummarizationGptConsent`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesEmailSummarizationGptConsent")]
    pub user_preferences_email_summarization_gpt_consent: bool,
    /// `UserPreferencesShowTerritoryTimeZoneShifts`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowTerritoryTimeZoneShifts")]
    pub user_preferences_show_territory_time_zone_shifts: bool,
    /// `UserPreferencesHasSentWarningEmail`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHasSentWarningEmail")]
    pub user_preferences_has_sent_warning_email: bool,
    /// `UserPreferencesHasSentWarningEmail238`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHasSentWarningEmail238")]
    pub user_preferences_has_sent_warning_email_238: bool,
    /// `UserPreferencesHasSentWarningEmail240`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHasSentWarningEmail240")]
    pub user_preferences_has_sent_warning_email_240: bool,
    /// `UserPreferencesDismissPersonalSpaceLegalMessage`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDismissPersonalSpaceLegalMessage")]
    pub user_preferences_dismiss_personal_space_legal_message: bool,
    /// `UserPreferencesNativeEmailClient`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesNativeEmailClient")]
    pub user_preferences_native_email_client: bool,
    /// `UserPreferencesDismissReuseUpdateReminderModal`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesDismissReuseUpdateReminderModal")]
    pub user_preferences_dismiss_reuse_update_reminder_modal: bool,
    /// `UserPreferencesBRELookupTableWelcomeMat`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesBRELookupTableWelcomeMat")]
    pub user_preferences_bre_lookup_table_welcome_mat: bool,
    /// `UserPreferencesHideBrowseProductRedirectConfirmation`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideBrowseProductRedirectConfirmation")]
    pub user_preferences_hide_browse_product_redirect_confirmation: bool,
    /// `UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal`: `true` or `false`.
    /// Required.
    #[serde(rename = "UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal")]
    pub user_preferences_hide_online_sales_app_tab_visibility_requirements_modal: bool,
    /// `UserPreferencesAIRelationshipResearchUserConsent`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesAIRelationshipResearchUserConsent")]
    pub user_preferences_ai_relationship_research_user_consent: bool,
    /// `UserPreferencesHideOnlineSalesAppWelcomeMat`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideOnlineSalesAppWelcomeMat")]
    pub user_preferences_hide_online_sales_app_welcome_mat: bool,
    /// `UserPreferencesHideManagedEcaMobilePubModal`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideManagedEcaMobilePubModal")]
    pub user_preferences_hide_managed_eca_mobile_pub_modal: bool,
    /// `UserPreferencesGenAISummarizationUserConsent`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesGenAISummarizationUserConsent")]
    pub user_preferences_gen_ai_summarization_user_consent: bool,
    /// `UserPreferencesHideFlowTypeChangeConfirmationModal`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesHideFlowTypeChangeConfirmationModal")]
    pub user_preferences_hide_flow_type_change_confirmation_modal: bool,
    /// `UserPreferencesShowForecastingRoundedAmounts`: `true` or `false`. Required.
    #[serde(rename = "UserPreferencesShowForecastingRoundedAmounts")]
    pub user_preferences_show_forecasting_rounded_amounts: bool,
    /// `ContactId`: a reference to `Contact`.
    #[serde(rename = "ContactId", default, skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<RecordId>,
    /// `CallCenterId`: a reference to `CallCenter`.
    #[serde(
        rename = "CallCenterId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_center_id: Option<RecordId>,
    /// `Extension`: a phone number.
    #[serde(rename = "Extension", default, skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// `PortalRole`: one of [`UserPortalRoleValue`].
    #[serde(
        rename = "PortalRole",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub portal_role: Option<UserPortalRoleValue>,
    /// `IsPortalSelfRegistered`: `true` or `false`.
    #[serde(
        rename = "IsPortalSelfRegistered",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_portal_self_registered: Option<bool>,
    /// `FederationIdentifier`: text of at most 512 characters.
    #[serde(
        rename = "FederationIdentifier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub federation_identifier: Option<String>,
    /// `AboutMe`: long text of at most 1000 characters.
    #[serde(rename = "AboutMe", default, skip_serializing_if = "Option::is_none")]
    pub about_me: Option<String>,
    /// `DigestFrequency`: one of [`UserDigestFrequencyValue`].
    #[serde(
        rename = "DigestFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub digest_frequency: Option<UserDigestFrequencyValue>,
    /// `DefaultGroupNotificationFrequency`: one of [`UserDefaultGroupNotificationFrequencyValue`].
    #[serde(
        rename = "DefaultGroupNotificationFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub default_group_notification_frequency: Option<UserDefaultGroupNotificationFrequencyValue>,
    /// `JigsawImportLimitOverride`: a whole number.
    #[serde(
        rename = "JigsawImportLimitOverride",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub jigsaw_import_limit_override: Option<i32>,
    /// `IsPrmSuperUser`: `true` or `false`.
    #[serde(
        rename = "IsPrmSuperUser",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub is_prm_super_user: Option<bool>,
    /// `IndividualId`: a reference to `Individual`.
    #[serde(
        rename = "IndividualId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub individual_id: Option<RecordId>,
}

impl NewUser {
    /// Returns a create with the required fields, in describe order, and no other field.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "one parameter per required field of the describe, in describe order"
    )]
    pub fn new(
        username: crate::values::Username,
        last_name: String,
        email: String,
        email_preferences_auto_bcc: bool,
        email_preferences_auto_bcc_stay_in_touch: bool,
        email_preferences_stay_in_touch_reminder: bool,
        alias: String,
        community_nickname: String,
        time_zone_sid_key: UserTimeZoneSidKeyValue,
        locale_sid_key: UserLocaleSidKeyValue,
        email_encoding_key: UserEmailEncodingKeyValue,
        profile_id: RecordId,
        language_locale_key: UserLanguageLocaleKeyValue,
        user_permissions_marketing_user: bool,
        user_permissions_offline_user: bool,
        user_permissions_avantgo_user: bool,
        user_permissions_call_center_auto_login: bool,
        user_permissions_sf_content_user: bool,
        user_permissions_knowledge_user: bool,
        user_permissions_interaction_user: bool,
        user_permissions_support_user: bool,
        user_permissions_jigsaw_prospecting_user: bool,
        user_permissions_work_dot_com_user_feature: bool,
        user_preferences_activity_reminders_popup: bool,
        user_preferences_event_reminders_checkbox_default: bool,
        user_preferences_task_reminders_checkbox_default: bool,
        user_preferences_reminder_sound_off: bool,
        user_preferences_disable_all_feeds_email: bool,
        user_preferences_disable_followers_email: bool,
        user_preferences_disable_profile_post_email: bool,
        user_preferences_disable_change_comment_email: bool,
        user_preferences_disable_later_comment_email: bool,
        user_preferences_dis_prof_post_comment_email: bool,
        user_preferences_content_no_email: bool,
        user_preferences_content_email_as_and_when: bool,
        user_preferences_apex_pages_developer_mode: bool,
        user_preferences_receive_no_notifications_as_approver: bool,
        user_preferences_receive_notifications_as_delegated_approver: bool,
        user_preferences_hide_csn_get_chatter_mobile_task: bool,
        user_preferences_disable_mentions_post_email: bool,
        user_preferences_dis_mentions_comment_email: bool,
        user_preferences_hide_csn_desktop_task: bool,
        user_preferences_hide_chatter_onboarding_splash: bool,
        user_preferences_hide_second_chatter_onboarding_splash: bool,
        user_preferences_dis_comment_after_like_email: bool,
        user_preferences_disable_like_email: bool,
        user_preferences_sort_feed_by_comment: bool,
        user_preferences_disable_message_email: bool,
        user_preferences_dismiss_record_channels_suggested_objects: bool,
        user_preferences_jigsaw_list_user: bool,
        user_preferences_disable_bookmark_email: bool,
        user_preferences_disable_share_post_email: bool,
        user_preferences_action_launcher_einstein_gpt_consent: bool,
        user_preferences_assistive_actions_enabled_in_action_launcher: bool,
        user_preferences_enable_auto_sub_for_feeds: bool,
        user_preferences_disable_file_share_notifications_for_api: bool,
        user_preferences_enable_lwr_lex_pilot: bool,
        user_preferences_show_title_to_external_users: bool,
        user_preferences_show_manager_to_external_users: bool,
        user_preferences_show_email_to_external_users: bool,
        user_preferences_show_work_phone_to_external_users: bool,
        user_preferences_show_mobile_phone_to_external_users: bool,
        user_preferences_show_fax_to_external_users: bool,
        user_preferences_show_street_address_to_external_users: bool,
        user_preferences_show_city_to_external_users: bool,
        user_preferences_show_state_to_external_users: bool,
        user_preferences_show_postal_code_to_external_users: bool,
        user_preferences_show_country_to_external_users: bool,
        user_preferences_show_profile_pic_to_guest_users: bool,
        user_preferences_show_title_to_guest_users: bool,
        user_preferences_show_city_to_guest_users: bool,
        user_preferences_show_state_to_guest_users: bool,
        user_preferences_show_postal_code_to_guest_users: bool,
        user_preferences_show_country_to_guest_users: bool,
        user_preferences_show_forecasting_change_signals: bool,
        user_preferences_live_agent_miaw_setup_deflection: bool,
        user_preferences_hide_s_1_browser_ui: bool,
        user_preferences_disable_endorsement_email: bool,
        user_preferences_path_assistant_collapsed: bool,
        user_preferences_cache_diagnostics: bool,
        user_preferences_show_email_to_guest_users: bool,
        user_preferences_show_manager_to_guest_users: bool,
        user_preferences_show_work_phone_to_guest_users: bool,
        user_preferences_show_mobile_phone_to_guest_users: bool,
        user_preferences_show_fax_to_guest_users: bool,
        user_preferences_show_street_address_to_guest_users: bool,
        user_preferences_lightning_experience_preferred: bool,
        user_preferences_preview_lightning: bool,
        user_preferences_hide_end_user_onboarding_assistant_modal: bool,
        user_preferences_hide_lightning_migration_modal: bool,
        user_preferences_hide_sfx_welcome_mat: bool,
        user_preferences_hide_bigger_photo_callout: bool,
        user_preferences_global_nav_bar_wt_shown: bool,
        user_preferences_global_nav_grid_menu_wt_shown: bool,
        user_preferences_create_lex_apps_wt_shown: bool,
        user_preferences_favorites_wt_shown: bool,
        user_preferences_record_home_section_collapse_wt_shown: bool,
        user_preferences_record_home_reserved_wt_shown: bool,
        user_preferences_favorites_show_top_favorites: bool,
        user_preferences_my_s_1_welcome_splash_shown: bool,
        user_preferences_exclude_mail_app_attachments: bool,
        user_preferences_suppress_task_sfx_reminders: bool,
        user_preferences_suppress_event_sfx_reminders: bool,
        user_preferences_preview_custom_theme: bool,
        user_preferences_has_celebration_badge: bool,
        user_preferences_user_debug_mode_pref: bool,
        user_preferences_srh_override_activities: bool,
        user_preferences_new_lightning_report_run_page_enabled: bool,
        user_preferences_reverse_open_activities_view: bool,
        user_preferences_email_summarization_gpt_consent: bool,
        user_preferences_show_territory_time_zone_shifts: bool,
        user_preferences_has_sent_warning_email: bool,
        user_preferences_has_sent_warning_email_238: bool,
        user_preferences_has_sent_warning_email_240: bool,
        user_preferences_dismiss_personal_space_legal_message: bool,
        user_preferences_native_email_client: bool,
        user_preferences_dismiss_reuse_update_reminder_modal: bool,
        user_preferences_bre_lookup_table_welcome_mat: bool,
        user_preferences_hide_browse_product_redirect_confirmation: bool,
        user_preferences_hide_online_sales_app_tab_visibility_requirements_modal: bool,
        user_preferences_ai_relationship_research_user_consent: bool,
        user_preferences_hide_online_sales_app_welcome_mat: bool,
        user_preferences_hide_managed_eca_mobile_pub_modal: bool,
        user_preferences_gen_ai_summarization_user_consent: bool,
        user_preferences_hide_flow_type_change_confirmation_modal: bool,
        user_preferences_show_forecasting_rounded_amounts: bool,
    ) -> Self {
        Self {
            username,
            last_name,
            first_name: None,
            company_name: None,
            division: None,
            department: None,
            title: None,
            street: None,
            city: None,
            state: None,
            postal_code: None,
            country: None,
            latitude: None,
            longitude: None,
            geocode_accuracy: None,
            email,
            email_preferences_auto_bcc,
            email_preferences_auto_bcc_stay_in_touch,
            email_preferences_stay_in_touch_reminder,
            sender_email: None,
            sender_name: None,
            signature: None,
            stay_in_touch_subject: None,
            stay_in_touch_signature: None,
            stay_in_touch_note: None,
            phone: None,
            fax: None,
            mobile_phone: None,
            alias,
            community_nickname,
            is_active: None,
            time_zone_sid_key,
            user_role_id: None,
            locale_sid_key,
            receives_info_emails: None,
            receives_admin_info_emails: None,
            email_encoding_key,
            default_currency_iso_code: None,
            currency_iso_code: None,
            profile_id,
            start_day: None,
            end_day: None,
            language_locale_key,
            employee_number: None,
            delegated_approver_id: None,
            manager_id: None,
            user_permissions_marketing_user,
            user_permissions_offline_user,
            user_permissions_avantgo_user,
            user_permissions_call_center_auto_login,
            user_permissions_sf_content_user,
            user_permissions_knowledge_user,
            user_permissions_interaction_user,
            user_permissions_support_user,
            user_permissions_jigsaw_prospecting_user,
            user_permissions_work_dot_com_user_feature,
            forecast_enabled: None,
            user_preferences_activity_reminders_popup,
            user_preferences_event_reminders_checkbox_default,
            user_preferences_task_reminders_checkbox_default,
            user_preferences_reminder_sound_off,
            user_preferences_disable_all_feeds_email,
            user_preferences_disable_followers_email,
            user_preferences_disable_profile_post_email,
            user_preferences_disable_change_comment_email,
            user_preferences_disable_later_comment_email,
            user_preferences_dis_prof_post_comment_email,
            user_preferences_content_no_email,
            user_preferences_content_email_as_and_when,
            user_preferences_apex_pages_developer_mode,
            user_preferences_receive_no_notifications_as_approver,
            user_preferences_receive_notifications_as_delegated_approver,
            user_preferences_hide_csn_get_chatter_mobile_task,
            user_preferences_disable_mentions_post_email,
            user_preferences_dis_mentions_comment_email,
            user_preferences_hide_csn_desktop_task,
            user_preferences_hide_chatter_onboarding_splash,
            user_preferences_hide_second_chatter_onboarding_splash,
            user_preferences_dis_comment_after_like_email,
            user_preferences_disable_like_email,
            user_preferences_sort_feed_by_comment,
            user_preferences_disable_message_email,
            user_preferences_dismiss_record_channels_suggested_objects,
            user_preferences_jigsaw_list_user,
            user_preferences_disable_bookmark_email,
            user_preferences_disable_share_post_email,
            user_preferences_action_launcher_einstein_gpt_consent,
            user_preferences_assistive_actions_enabled_in_action_launcher,
            user_preferences_enable_auto_sub_for_feeds,
            user_preferences_disable_file_share_notifications_for_api,
            user_preferences_enable_lwr_lex_pilot,
            user_preferences_show_title_to_external_users,
            user_preferences_show_manager_to_external_users,
            user_preferences_show_email_to_external_users,
            user_preferences_show_work_phone_to_external_users,
            user_preferences_show_mobile_phone_to_external_users,
            user_preferences_show_fax_to_external_users,
            user_preferences_show_street_address_to_external_users,
            user_preferences_show_city_to_external_users,
            user_preferences_show_state_to_external_users,
            user_preferences_show_postal_code_to_external_users,
            user_preferences_show_country_to_external_users,
            user_preferences_show_profile_pic_to_guest_users,
            user_preferences_show_title_to_guest_users,
            user_preferences_show_city_to_guest_users,
            user_preferences_show_state_to_guest_users,
            user_preferences_show_postal_code_to_guest_users,
            user_preferences_show_country_to_guest_users,
            user_preferences_show_forecasting_change_signals,
            user_preferences_live_agent_miaw_setup_deflection,
            user_preferences_hide_s_1_browser_ui,
            user_preferences_disable_endorsement_email,
            user_preferences_path_assistant_collapsed,
            user_preferences_cache_diagnostics,
            user_preferences_show_email_to_guest_users,
            user_preferences_show_manager_to_guest_users,
            user_preferences_show_work_phone_to_guest_users,
            user_preferences_show_mobile_phone_to_guest_users,
            user_preferences_show_fax_to_guest_users,
            user_preferences_show_street_address_to_guest_users,
            user_preferences_lightning_experience_preferred,
            user_preferences_preview_lightning,
            user_preferences_hide_end_user_onboarding_assistant_modal,
            user_preferences_hide_lightning_migration_modal,
            user_preferences_hide_sfx_welcome_mat,
            user_preferences_hide_bigger_photo_callout,
            user_preferences_global_nav_bar_wt_shown,
            user_preferences_global_nav_grid_menu_wt_shown,
            user_preferences_create_lex_apps_wt_shown,
            user_preferences_favorites_wt_shown,
            user_preferences_record_home_section_collapse_wt_shown,
            user_preferences_record_home_reserved_wt_shown,
            user_preferences_favorites_show_top_favorites,
            user_preferences_my_s_1_welcome_splash_shown,
            user_preferences_exclude_mail_app_attachments,
            user_preferences_suppress_task_sfx_reminders,
            user_preferences_suppress_event_sfx_reminders,
            user_preferences_preview_custom_theme,
            user_preferences_has_celebration_badge,
            user_preferences_user_debug_mode_pref,
            user_preferences_srh_override_activities,
            user_preferences_new_lightning_report_run_page_enabled,
            user_preferences_reverse_open_activities_view,
            user_preferences_email_summarization_gpt_consent,
            user_preferences_show_territory_time_zone_shifts,
            user_preferences_has_sent_warning_email,
            user_preferences_has_sent_warning_email_238,
            user_preferences_has_sent_warning_email_240,
            user_preferences_dismiss_personal_space_legal_message,
            user_preferences_native_email_client,
            user_preferences_dismiss_reuse_update_reminder_modal,
            user_preferences_bre_lookup_table_welcome_mat,
            user_preferences_hide_browse_product_redirect_confirmation,
            user_preferences_hide_online_sales_app_tab_visibility_requirements_modal,
            user_preferences_ai_relationship_research_user_consent,
            user_preferences_hide_online_sales_app_welcome_mat,
            user_preferences_hide_managed_eca_mobile_pub_modal,
            user_preferences_gen_ai_summarization_user_consent,
            user_preferences_hide_flow_type_change_confirmation_modal,
            user_preferences_show_forecasting_rounded_amounts,
            contact_id: None,
            call_center_id: None,
            extension: None,
            portal_role: None,
            is_portal_self_registered: None,
            federation_identifier: None,
            about_me: None,
            digest_frequency: None,
            default_group_notification_frequency: None,
            jigsaw_import_limit_override: None,
            is_prm_super_user: None,
            individual_id: None,
        }
    }
}

impl NewRecord for NewUser {
    type Record = User;
    const SUPPLIED_AT_SEND: &'static [UserField] = &[];
}

/// A field of `User`, serialized as its API name.
///
/// Variant `n` is field `n` of [`USER_SOBJECT_DESCRIPTOR`]`.fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserField {
    /// `Id`.
    #[serde(rename = "Id")]
    Id,
    /// `Username`.
    #[serde(rename = "Username")]
    Username,
    /// `LastName`.
    #[serde(rename = "LastName")]
    LastName,
    /// `FirstName`.
    #[serde(rename = "FirstName")]
    FirstName,
    /// `Name`.
    #[serde(rename = "Name")]
    Name,
    /// `CompanyName`.
    #[serde(rename = "CompanyName")]
    CompanyName,
    /// `Division`.
    #[serde(rename = "Division")]
    Division,
    /// `Department`.
    #[serde(rename = "Department")]
    Department,
    /// `Title`.
    #[serde(rename = "Title")]
    Title,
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
    /// `Email`.
    #[serde(rename = "Email")]
    Email,
    /// `EmailPreferencesAutoBcc`.
    #[serde(rename = "EmailPreferencesAutoBcc")]
    EmailPreferencesAutoBcc,
    /// `EmailPreferencesAutoBccStayInTouch`.
    #[serde(rename = "EmailPreferencesAutoBccStayInTouch")]
    EmailPreferencesAutoBccStayInTouch,
    /// `EmailPreferencesStayInTouchReminder`.
    #[serde(rename = "EmailPreferencesStayInTouchReminder")]
    EmailPreferencesStayInTouchReminder,
    /// `SenderEmail`.
    #[serde(rename = "SenderEmail")]
    SenderEmail,
    /// `SenderName`.
    #[serde(rename = "SenderName")]
    SenderName,
    /// `Signature`.
    #[serde(rename = "Signature")]
    Signature,
    /// `StayInTouchSubject`.
    #[serde(rename = "StayInTouchSubject")]
    StayInTouchSubject,
    /// `StayInTouchSignature`.
    #[serde(rename = "StayInTouchSignature")]
    StayInTouchSignature,
    /// `StayInTouchNote`.
    #[serde(rename = "StayInTouchNote")]
    StayInTouchNote,
    /// `Phone`.
    #[serde(rename = "Phone")]
    Phone,
    /// `Fax`.
    #[serde(rename = "Fax")]
    Fax,
    /// `MobilePhone`.
    #[serde(rename = "MobilePhone")]
    MobilePhone,
    /// `Alias`.
    #[serde(rename = "Alias")]
    Alias,
    /// `CommunityNickname`.
    #[serde(rename = "CommunityNickname")]
    CommunityNickname,
    /// `BadgeText`.
    #[serde(rename = "BadgeText")]
    BadgeText,
    /// `IsActive`.
    #[serde(rename = "IsActive")]
    IsActive,
    /// `TimeZoneSidKey`.
    #[serde(rename = "TimeZoneSidKey")]
    TimeZoneSidKey,
    /// `UserRoleId`.
    #[serde(rename = "UserRoleId")]
    UserRoleId,
    /// `LocaleSidKey`.
    #[serde(rename = "LocaleSidKey")]
    LocaleSidKey,
    /// `ReceivesInfoEmails`.
    #[serde(rename = "ReceivesInfoEmails")]
    ReceivesInfoEmails,
    /// `ReceivesAdminInfoEmails`.
    #[serde(rename = "ReceivesAdminInfoEmails")]
    ReceivesAdminInfoEmails,
    /// `EmailEncodingKey`.
    #[serde(rename = "EmailEncodingKey")]
    EmailEncodingKey,
    /// `DefaultCurrencyIsoCode`.
    #[serde(rename = "DefaultCurrencyIsoCode")]
    DefaultCurrencyIsoCode,
    /// `CurrencyIsoCode`.
    #[serde(rename = "CurrencyIsoCode")]
    CurrencyIsoCode,
    /// `ProfileId`.
    #[serde(rename = "ProfileId")]
    ProfileId,
    /// `UserType`.
    #[serde(rename = "UserType")]
    UserType,
    /// `StartDay`.
    #[serde(rename = "StartDay")]
    StartDay,
    /// `EndDay`.
    #[serde(rename = "EndDay")]
    EndDay,
    /// `LanguageLocaleKey`.
    #[serde(rename = "LanguageLocaleKey")]
    LanguageLocaleKey,
    /// `EmployeeNumber`.
    #[serde(rename = "EmployeeNumber")]
    EmployeeNumber,
    /// `DelegatedApproverId`.
    #[serde(rename = "DelegatedApproverId")]
    DelegatedApproverId,
    /// `ManagerId`.
    #[serde(rename = "ManagerId")]
    ManagerId,
    /// `LastLoginDate`.
    #[serde(rename = "LastLoginDate")]
    LastLoginDate,
    /// `LastPasswordChangeDate`.
    #[serde(rename = "LastPasswordChangeDate")]
    LastPasswordChangeDate,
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
    /// `PasswordExpirationDate`.
    #[serde(rename = "PasswordExpirationDate")]
    PasswordExpirationDate,
    /// `NumberOfFailedLogins`.
    #[serde(rename = "NumberOfFailedLogins")]
    NumberOfFailedLogins,
    /// `SuAccessExpirationDate`.
    #[serde(rename = "SuAccessExpirationDate")]
    SuAccessExpirationDate,
    /// `OfflineTrialExpirationDate`.
    #[serde(rename = "OfflineTrialExpirationDate")]
    OfflineTrialExpirationDate,
    /// `OfflinePdaTrialExpirationDate`.
    #[serde(rename = "OfflinePdaTrialExpirationDate")]
    OfflinePdaTrialExpirationDate,
    /// `UserPermissionsMarketingUser`.
    #[serde(rename = "UserPermissionsMarketingUser")]
    UserPermissionsMarketingUser,
    /// `UserPermissionsOfflineUser`.
    #[serde(rename = "UserPermissionsOfflineUser")]
    UserPermissionsOfflineUser,
    /// `UserPermissionsAvantgoUser`.
    #[serde(rename = "UserPermissionsAvantgoUser")]
    UserPermissionsAvantgoUser,
    /// `UserPermissionsCallCenterAutoLogin`.
    #[serde(rename = "UserPermissionsCallCenterAutoLogin")]
    UserPermissionsCallCenterAutoLogin,
    /// `UserPermissionsSFContentUser`.
    #[serde(rename = "UserPermissionsSFContentUser")]
    UserPermissionsSFContentUser,
    /// `UserPermissionsKnowledgeUser`.
    #[serde(rename = "UserPermissionsKnowledgeUser")]
    UserPermissionsKnowledgeUser,
    /// `UserPermissionsInteractionUser`.
    #[serde(rename = "UserPermissionsInteractionUser")]
    UserPermissionsInteractionUser,
    /// `UserPermissionsSupportUser`.
    #[serde(rename = "UserPermissionsSupportUser")]
    UserPermissionsSupportUser,
    /// `UserPermissionsJigsawProspectingUser`.
    #[serde(rename = "UserPermissionsJigsawProspectingUser")]
    UserPermissionsJigsawProspectingUser,
    /// `UserPermissionsWorkDotComUserFeature`.
    #[serde(rename = "UserPermissionsWorkDotComUserFeature")]
    UserPermissionsWorkDotComUserFeature,
    /// `ForecastEnabled`.
    #[serde(rename = "ForecastEnabled")]
    ForecastEnabled,
    /// `UserPreferencesActivityRemindersPopup`.
    #[serde(rename = "UserPreferencesActivityRemindersPopup")]
    UserPreferencesActivityRemindersPopup,
    /// `UserPreferencesEventRemindersCheckboxDefault`.
    #[serde(rename = "UserPreferencesEventRemindersCheckboxDefault")]
    UserPreferencesEventRemindersCheckboxDefault,
    /// `UserPreferencesTaskRemindersCheckboxDefault`.
    #[serde(rename = "UserPreferencesTaskRemindersCheckboxDefault")]
    UserPreferencesTaskRemindersCheckboxDefault,
    /// `UserPreferencesReminderSoundOff`.
    #[serde(rename = "UserPreferencesReminderSoundOff")]
    UserPreferencesReminderSoundOff,
    /// `UserPreferencesDisableAllFeedsEmail`.
    #[serde(rename = "UserPreferencesDisableAllFeedsEmail")]
    UserPreferencesDisableAllFeedsEmail,
    /// `UserPreferencesDisableFollowersEmail`.
    #[serde(rename = "UserPreferencesDisableFollowersEmail")]
    UserPreferencesDisableFollowersEmail,
    /// `UserPreferencesDisableProfilePostEmail`.
    #[serde(rename = "UserPreferencesDisableProfilePostEmail")]
    UserPreferencesDisableProfilePostEmail,
    /// `UserPreferencesDisableChangeCommentEmail`.
    #[serde(rename = "UserPreferencesDisableChangeCommentEmail")]
    UserPreferencesDisableChangeCommentEmail,
    /// `UserPreferencesDisableLaterCommentEmail`.
    #[serde(rename = "UserPreferencesDisableLaterCommentEmail")]
    UserPreferencesDisableLaterCommentEmail,
    /// `UserPreferencesDisProfPostCommentEmail`.
    #[serde(rename = "UserPreferencesDisProfPostCommentEmail")]
    UserPreferencesDisProfPostCommentEmail,
    /// `UserPreferencesContentNoEmail`.
    #[serde(rename = "UserPreferencesContentNoEmail")]
    UserPreferencesContentNoEmail,
    /// `UserPreferencesContentEmailAsAndWhen`.
    #[serde(rename = "UserPreferencesContentEmailAsAndWhen")]
    UserPreferencesContentEmailAsAndWhen,
    /// `UserPreferencesApexPagesDeveloperMode`.
    #[serde(rename = "UserPreferencesApexPagesDeveloperMode")]
    UserPreferencesApexPagesDeveloperMode,
    /// `UserPreferencesReceiveNoNotificationsAsApprover`.
    #[serde(rename = "UserPreferencesReceiveNoNotificationsAsApprover")]
    UserPreferencesReceiveNoNotificationsAsApprover,
    /// `UserPreferencesReceiveNotificationsAsDelegatedApprover`.
    #[serde(rename = "UserPreferencesReceiveNotificationsAsDelegatedApprover")]
    UserPreferencesReceiveNotificationsAsDelegatedApprover,
    /// `UserPreferencesHideCSNGetChatterMobileTask`.
    #[serde(rename = "UserPreferencesHideCSNGetChatterMobileTask")]
    UserPreferencesHideCSNGetChatterMobileTask,
    /// `UserPreferencesDisableMentionsPostEmail`.
    #[serde(rename = "UserPreferencesDisableMentionsPostEmail")]
    UserPreferencesDisableMentionsPostEmail,
    /// `UserPreferencesDisMentionsCommentEmail`.
    #[serde(rename = "UserPreferencesDisMentionsCommentEmail")]
    UserPreferencesDisMentionsCommentEmail,
    /// `UserPreferencesHideCSNDesktopTask`.
    #[serde(rename = "UserPreferencesHideCSNDesktopTask")]
    UserPreferencesHideCSNDesktopTask,
    /// `UserPreferencesHideChatterOnboardingSplash`.
    #[serde(rename = "UserPreferencesHideChatterOnboardingSplash")]
    UserPreferencesHideChatterOnboardingSplash,
    /// `UserPreferencesHideSecondChatterOnboardingSplash`.
    #[serde(rename = "UserPreferencesHideSecondChatterOnboardingSplash")]
    UserPreferencesHideSecondChatterOnboardingSplash,
    /// `UserPreferencesDisCommentAfterLikeEmail`.
    #[serde(rename = "UserPreferencesDisCommentAfterLikeEmail")]
    UserPreferencesDisCommentAfterLikeEmail,
    /// `UserPreferencesDisableLikeEmail`.
    #[serde(rename = "UserPreferencesDisableLikeEmail")]
    UserPreferencesDisableLikeEmail,
    /// `UserPreferencesSortFeedByComment`.
    #[serde(rename = "UserPreferencesSortFeedByComment")]
    UserPreferencesSortFeedByComment,
    /// `UserPreferencesDisableMessageEmail`.
    #[serde(rename = "UserPreferencesDisableMessageEmail")]
    UserPreferencesDisableMessageEmail,
    /// `UserPreferencesDismissRecordChannelsSuggestedObjects`.
    #[serde(rename = "UserPreferencesDismissRecordChannelsSuggestedObjects")]
    UserPreferencesDismissRecordChannelsSuggestedObjects,
    /// `UserPreferencesJigsawListUser`.
    #[serde(rename = "UserPreferencesJigsawListUser")]
    UserPreferencesJigsawListUser,
    /// `UserPreferencesDisableBookmarkEmail`.
    #[serde(rename = "UserPreferencesDisableBookmarkEmail")]
    UserPreferencesDisableBookmarkEmail,
    /// `UserPreferencesDisableSharePostEmail`.
    #[serde(rename = "UserPreferencesDisableSharePostEmail")]
    UserPreferencesDisableSharePostEmail,
    /// `UserPreferencesActionLauncherEinsteinGptConsent`.
    #[serde(rename = "UserPreferencesActionLauncherEinsteinGptConsent")]
    UserPreferencesActionLauncherEinsteinGptConsent,
    /// `UserPreferencesAssistiveActionsEnabledInActionLauncher`.
    #[serde(rename = "UserPreferencesAssistiveActionsEnabledInActionLauncher")]
    UserPreferencesAssistiveActionsEnabledInActionLauncher,
    /// `UserPreferencesEnableAutoSubForFeeds`.
    #[serde(rename = "UserPreferencesEnableAutoSubForFeeds")]
    UserPreferencesEnableAutoSubForFeeds,
    /// `UserPreferencesDisableFileShareNotificationsForApi`.
    #[serde(rename = "UserPreferencesDisableFileShareNotificationsForApi")]
    UserPreferencesDisableFileShareNotificationsForApi,
    /// `UserPreferencesEnableLwrLexPilot`.
    #[serde(rename = "UserPreferencesEnableLwrLexPilot")]
    UserPreferencesEnableLwrLexPilot,
    /// `UserPreferencesShowTitleToExternalUsers`.
    #[serde(rename = "UserPreferencesShowTitleToExternalUsers")]
    UserPreferencesShowTitleToExternalUsers,
    /// `UserPreferencesShowManagerToExternalUsers`.
    #[serde(rename = "UserPreferencesShowManagerToExternalUsers")]
    UserPreferencesShowManagerToExternalUsers,
    /// `UserPreferencesShowEmailToExternalUsers`.
    #[serde(rename = "UserPreferencesShowEmailToExternalUsers")]
    UserPreferencesShowEmailToExternalUsers,
    /// `UserPreferencesShowWorkPhoneToExternalUsers`.
    #[serde(rename = "UserPreferencesShowWorkPhoneToExternalUsers")]
    UserPreferencesShowWorkPhoneToExternalUsers,
    /// `UserPreferencesShowMobilePhoneToExternalUsers`.
    #[serde(rename = "UserPreferencesShowMobilePhoneToExternalUsers")]
    UserPreferencesShowMobilePhoneToExternalUsers,
    /// `UserPreferencesShowFaxToExternalUsers`.
    #[serde(rename = "UserPreferencesShowFaxToExternalUsers")]
    UserPreferencesShowFaxToExternalUsers,
    /// `UserPreferencesShowStreetAddressToExternalUsers`.
    #[serde(rename = "UserPreferencesShowStreetAddressToExternalUsers")]
    UserPreferencesShowStreetAddressToExternalUsers,
    /// `UserPreferencesShowCityToExternalUsers`.
    #[serde(rename = "UserPreferencesShowCityToExternalUsers")]
    UserPreferencesShowCityToExternalUsers,
    /// `UserPreferencesShowStateToExternalUsers`.
    #[serde(rename = "UserPreferencesShowStateToExternalUsers")]
    UserPreferencesShowStateToExternalUsers,
    /// `UserPreferencesShowPostalCodeToExternalUsers`.
    #[serde(rename = "UserPreferencesShowPostalCodeToExternalUsers")]
    UserPreferencesShowPostalCodeToExternalUsers,
    /// `UserPreferencesShowCountryToExternalUsers`.
    #[serde(rename = "UserPreferencesShowCountryToExternalUsers")]
    UserPreferencesShowCountryToExternalUsers,
    /// `UserPreferencesShowProfilePicToGuestUsers`.
    #[serde(rename = "UserPreferencesShowProfilePicToGuestUsers")]
    UserPreferencesShowProfilePicToGuestUsers,
    /// `UserPreferencesShowTitleToGuestUsers`.
    #[serde(rename = "UserPreferencesShowTitleToGuestUsers")]
    UserPreferencesShowTitleToGuestUsers,
    /// `UserPreferencesShowCityToGuestUsers`.
    #[serde(rename = "UserPreferencesShowCityToGuestUsers")]
    UserPreferencesShowCityToGuestUsers,
    /// `UserPreferencesShowStateToGuestUsers`.
    #[serde(rename = "UserPreferencesShowStateToGuestUsers")]
    UserPreferencesShowStateToGuestUsers,
    /// `UserPreferencesShowPostalCodeToGuestUsers`.
    #[serde(rename = "UserPreferencesShowPostalCodeToGuestUsers")]
    UserPreferencesShowPostalCodeToGuestUsers,
    /// `UserPreferencesShowCountryToGuestUsers`.
    #[serde(rename = "UserPreferencesShowCountryToGuestUsers")]
    UserPreferencesShowCountryToGuestUsers,
    /// `UserPreferencesShowForecastingChangeSignals`.
    #[serde(rename = "UserPreferencesShowForecastingChangeSignals")]
    UserPreferencesShowForecastingChangeSignals,
    /// `UserPreferencesLiveAgentMiawSetupDeflection`.
    #[serde(rename = "UserPreferencesLiveAgentMiawSetupDeflection")]
    UserPreferencesLiveAgentMiawSetupDeflection,
    /// `UserPreferencesHideS1BrowserUI`.
    #[serde(rename = "UserPreferencesHideS1BrowserUI")]
    UserPreferencesHideS1BrowserUI,
    /// `UserPreferencesDisableEndorsementEmail`.
    #[serde(rename = "UserPreferencesDisableEndorsementEmail")]
    UserPreferencesDisableEndorsementEmail,
    /// `UserPreferencesPathAssistantCollapsed`.
    #[serde(rename = "UserPreferencesPathAssistantCollapsed")]
    UserPreferencesPathAssistantCollapsed,
    /// `UserPreferencesCacheDiagnostics`.
    #[serde(rename = "UserPreferencesCacheDiagnostics")]
    UserPreferencesCacheDiagnostics,
    /// `UserPreferencesShowEmailToGuestUsers`.
    #[serde(rename = "UserPreferencesShowEmailToGuestUsers")]
    UserPreferencesShowEmailToGuestUsers,
    /// `UserPreferencesShowManagerToGuestUsers`.
    #[serde(rename = "UserPreferencesShowManagerToGuestUsers")]
    UserPreferencesShowManagerToGuestUsers,
    /// `UserPreferencesShowWorkPhoneToGuestUsers`.
    #[serde(rename = "UserPreferencesShowWorkPhoneToGuestUsers")]
    UserPreferencesShowWorkPhoneToGuestUsers,
    /// `UserPreferencesShowMobilePhoneToGuestUsers`.
    #[serde(rename = "UserPreferencesShowMobilePhoneToGuestUsers")]
    UserPreferencesShowMobilePhoneToGuestUsers,
    /// `UserPreferencesShowFaxToGuestUsers`.
    #[serde(rename = "UserPreferencesShowFaxToGuestUsers")]
    UserPreferencesShowFaxToGuestUsers,
    /// `UserPreferencesShowStreetAddressToGuestUsers`.
    #[serde(rename = "UserPreferencesShowStreetAddressToGuestUsers")]
    UserPreferencesShowStreetAddressToGuestUsers,
    /// `UserPreferencesLightningExperiencePreferred`.
    #[serde(rename = "UserPreferencesLightningExperiencePreferred")]
    UserPreferencesLightningExperiencePreferred,
    /// `UserPreferencesPreviewLightning`.
    #[serde(rename = "UserPreferencesPreviewLightning")]
    UserPreferencesPreviewLightning,
    /// `UserPreferencesHideEndUserOnboardingAssistantModal`.
    #[serde(rename = "UserPreferencesHideEndUserOnboardingAssistantModal")]
    UserPreferencesHideEndUserOnboardingAssistantModal,
    /// `UserPreferencesHideLightningMigrationModal`.
    #[serde(rename = "UserPreferencesHideLightningMigrationModal")]
    UserPreferencesHideLightningMigrationModal,
    /// `UserPreferencesHideSfxWelcomeMat`.
    #[serde(rename = "UserPreferencesHideSfxWelcomeMat")]
    UserPreferencesHideSfxWelcomeMat,
    /// `UserPreferencesHideBiggerPhotoCallout`.
    #[serde(rename = "UserPreferencesHideBiggerPhotoCallout")]
    UserPreferencesHideBiggerPhotoCallout,
    /// `UserPreferencesGlobalNavBarWTShown`.
    #[serde(rename = "UserPreferencesGlobalNavBarWTShown")]
    UserPreferencesGlobalNavBarWTShown,
    /// `UserPreferencesGlobalNavGridMenuWTShown`.
    #[serde(rename = "UserPreferencesGlobalNavGridMenuWTShown")]
    UserPreferencesGlobalNavGridMenuWTShown,
    /// `UserPreferencesCreateLEXAppsWTShown`.
    #[serde(rename = "UserPreferencesCreateLEXAppsWTShown")]
    UserPreferencesCreateLEXAppsWTShown,
    /// `UserPreferencesFavoritesWTShown`.
    #[serde(rename = "UserPreferencesFavoritesWTShown")]
    UserPreferencesFavoritesWTShown,
    /// `UserPreferencesRecordHomeSectionCollapseWTShown`.
    #[serde(rename = "UserPreferencesRecordHomeSectionCollapseWTShown")]
    UserPreferencesRecordHomeSectionCollapseWTShown,
    /// `UserPreferencesRecordHomeReservedWTShown`.
    #[serde(rename = "UserPreferencesRecordHomeReservedWTShown")]
    UserPreferencesRecordHomeReservedWTShown,
    /// `UserPreferencesFavoritesShowTopFavorites`.
    #[serde(rename = "UserPreferencesFavoritesShowTopFavorites")]
    UserPreferencesFavoritesShowTopFavorites,
    /// `UserPreferencesMyS1WelcomeSplashShown`.
    #[serde(rename = "UserPreferencesMyS1WelcomeSplashShown")]
    UserPreferencesMyS1WelcomeSplashShown,
    /// `UserPreferencesExcludeMailAppAttachments`.
    #[serde(rename = "UserPreferencesExcludeMailAppAttachments")]
    UserPreferencesExcludeMailAppAttachments,
    /// `UserPreferencesSuppressTaskSFXReminders`.
    #[serde(rename = "UserPreferencesSuppressTaskSFXReminders")]
    UserPreferencesSuppressTaskSFXReminders,
    /// `UserPreferencesSuppressEventSFXReminders`.
    #[serde(rename = "UserPreferencesSuppressEventSFXReminders")]
    UserPreferencesSuppressEventSFXReminders,
    /// `UserPreferencesPreviewCustomTheme`.
    #[serde(rename = "UserPreferencesPreviewCustomTheme")]
    UserPreferencesPreviewCustomTheme,
    /// `UserPreferencesHasCelebrationBadge`.
    #[serde(rename = "UserPreferencesHasCelebrationBadge")]
    UserPreferencesHasCelebrationBadge,
    /// `UserPreferencesUserDebugModePref`.
    #[serde(rename = "UserPreferencesUserDebugModePref")]
    UserPreferencesUserDebugModePref,
    /// `UserPreferencesSRHOverrideActivities`.
    #[serde(rename = "UserPreferencesSRHOverrideActivities")]
    UserPreferencesSRHOverrideActivities,
    /// `UserPreferencesNewLightningReportRunPageEnabled`.
    #[serde(rename = "UserPreferencesNewLightningReportRunPageEnabled")]
    UserPreferencesNewLightningReportRunPageEnabled,
    /// `UserPreferencesReverseOpenActivitiesView`.
    #[serde(rename = "UserPreferencesReverseOpenActivitiesView")]
    UserPreferencesReverseOpenActivitiesView,
    /// `UserPreferencesEmailSummarizationGptConsent`.
    #[serde(rename = "UserPreferencesEmailSummarizationGptConsent")]
    UserPreferencesEmailSummarizationGptConsent,
    /// `UserPreferencesShowTerritoryTimeZoneShifts`.
    #[serde(rename = "UserPreferencesShowTerritoryTimeZoneShifts")]
    UserPreferencesShowTerritoryTimeZoneShifts,
    /// `UserPreferencesHasSentWarningEmail`.
    #[serde(rename = "UserPreferencesHasSentWarningEmail")]
    UserPreferencesHasSentWarningEmail,
    /// `UserPreferencesHasSentWarningEmail238`.
    #[serde(rename = "UserPreferencesHasSentWarningEmail238")]
    UserPreferencesHasSentWarningEmail238,
    /// `UserPreferencesHasSentWarningEmail240`.
    #[serde(rename = "UserPreferencesHasSentWarningEmail240")]
    UserPreferencesHasSentWarningEmail240,
    /// `UserPreferencesDismissPersonalSpaceLegalMessage`.
    #[serde(rename = "UserPreferencesDismissPersonalSpaceLegalMessage")]
    UserPreferencesDismissPersonalSpaceLegalMessage,
    /// `UserPreferencesNativeEmailClient`.
    #[serde(rename = "UserPreferencesNativeEmailClient")]
    UserPreferencesNativeEmailClient,
    /// `UserPreferencesDismissReuseUpdateReminderModal`.
    #[serde(rename = "UserPreferencesDismissReuseUpdateReminderModal")]
    UserPreferencesDismissReuseUpdateReminderModal,
    /// `UserPreferencesBRELookupTableWelcomeMat`.
    #[serde(rename = "UserPreferencesBRELookupTableWelcomeMat")]
    UserPreferencesBRELookupTableWelcomeMat,
    /// `UserPreferencesHideBrowseProductRedirectConfirmation`.
    #[serde(rename = "UserPreferencesHideBrowseProductRedirectConfirmation")]
    UserPreferencesHideBrowseProductRedirectConfirmation,
    /// `UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal`.
    #[serde(rename = "UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal")]
    UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal,
    /// `UserPreferencesAIRelationshipResearchUserConsent`.
    #[serde(rename = "UserPreferencesAIRelationshipResearchUserConsent")]
    UserPreferencesAIRelationshipResearchUserConsent,
    /// `UserPreferencesHideOnlineSalesAppWelcomeMat`.
    #[serde(rename = "UserPreferencesHideOnlineSalesAppWelcomeMat")]
    UserPreferencesHideOnlineSalesAppWelcomeMat,
    /// `UserPreferencesHideManagedEcaMobilePubModal`.
    #[serde(rename = "UserPreferencesHideManagedEcaMobilePubModal")]
    UserPreferencesHideManagedEcaMobilePubModal,
    /// `UserPreferencesGenAISummarizationUserConsent`.
    #[serde(rename = "UserPreferencesGenAISummarizationUserConsent")]
    UserPreferencesGenAISummarizationUserConsent,
    /// `UserPreferencesHideFlowTypeChangeConfirmationModal`.
    #[serde(rename = "UserPreferencesHideFlowTypeChangeConfirmationModal")]
    UserPreferencesHideFlowTypeChangeConfirmationModal,
    /// `UserPreferencesShowForecastingRoundedAmounts`.
    #[serde(rename = "UserPreferencesShowForecastingRoundedAmounts")]
    UserPreferencesShowForecastingRoundedAmounts,
    /// `HasUserVerifiedPhone`.
    #[serde(rename = "HasUserVerifiedPhone")]
    HasUserVerifiedPhone,
    /// `HasUserVerifiedEmail`.
    #[serde(rename = "HasUserVerifiedEmail")]
    HasUserVerifiedEmail,
    /// `IsPartner`.
    #[serde(rename = "IsPartner")]
    IsPartner,
    /// `ContactId`.
    #[serde(rename = "ContactId")]
    ContactId,
    /// `AccountId`.
    #[serde(rename = "AccountId")]
    AccountId,
    /// `CallCenterId`.
    #[serde(rename = "CallCenterId")]
    CallCenterId,
    /// `Extension`.
    #[serde(rename = "Extension")]
    Extension,
    /// `PortalRole`.
    #[serde(rename = "PortalRole")]
    PortalRole,
    /// `IsPortalEnabled`.
    #[serde(rename = "IsPortalEnabled")]
    IsPortalEnabled,
    /// `IsPortalSelfRegistered`.
    #[serde(rename = "IsPortalSelfRegistered")]
    IsPortalSelfRegistered,
    /// `FederationIdentifier`.
    #[serde(rename = "FederationIdentifier")]
    FederationIdentifier,
    /// `AboutMe`.
    #[serde(rename = "AboutMe")]
    AboutMe,
    /// `FullPhotoUrl`.
    #[serde(rename = "FullPhotoUrl")]
    FullPhotoUrl,
    /// `SmallPhotoUrl`.
    #[serde(rename = "SmallPhotoUrl")]
    SmallPhotoUrl,
    /// `IsExtIndicatorVisible`.
    #[serde(rename = "IsExtIndicatorVisible")]
    IsExtIndicatorVisible,
    /// `OutOfOfficeMessage`.
    #[serde(rename = "OutOfOfficeMessage")]
    OutOfOfficeMessage,
    /// `MediumPhotoUrl`.
    #[serde(rename = "MediumPhotoUrl")]
    MediumPhotoUrl,
    /// `DigestFrequency`.
    #[serde(rename = "DigestFrequency")]
    DigestFrequency,
    /// `DefaultGroupNotificationFrequency`.
    #[serde(rename = "DefaultGroupNotificationFrequency")]
    DefaultGroupNotificationFrequency,
    /// `JigsawImportLimitOverride`.
    #[serde(rename = "JigsawImportLimitOverride")]
    JigsawImportLimitOverride,
    /// `IsPrmSuperUser`.
    #[serde(rename = "IsPrmSuperUser")]
    IsPrmSuperUser,
    /// `LastViewedDate`.
    #[serde(rename = "LastViewedDate")]
    LastViewedDate,
    /// `LastReferencedDate`.
    #[serde(rename = "LastReferencedDate")]
    LastReferencedDate,
    /// `BannerPhotoUrl`.
    #[serde(rename = "BannerPhotoUrl")]
    BannerPhotoUrl,
    /// `SmallBannerPhotoUrl`.
    #[serde(rename = "SmallBannerPhotoUrl")]
    SmallBannerPhotoUrl,
    /// `MediumBannerPhotoUrl`.
    #[serde(rename = "MediumBannerPhotoUrl")]
    MediumBannerPhotoUrl,
    /// `IsProfilePhotoActive`.
    #[serde(rename = "IsProfilePhotoActive")]
    IsProfilePhotoActive,
    /// `IndividualId`.
    #[serde(rename = "IndividualId")]
    IndividualId,
}

impl RecordField for UserField {
    type Record = User;
    const ALL: &'static [Self] = &[
        Self::Id,
        Self::Username,
        Self::LastName,
        Self::FirstName,
        Self::Name,
        Self::CompanyName,
        Self::Division,
        Self::Department,
        Self::Title,
        Self::Street,
        Self::City,
        Self::State,
        Self::PostalCode,
        Self::Country,
        Self::Latitude,
        Self::Longitude,
        Self::GeocodeAccuracy,
        Self::Address,
        Self::Email,
        Self::EmailPreferencesAutoBcc,
        Self::EmailPreferencesAutoBccStayInTouch,
        Self::EmailPreferencesStayInTouchReminder,
        Self::SenderEmail,
        Self::SenderName,
        Self::Signature,
        Self::StayInTouchSubject,
        Self::StayInTouchSignature,
        Self::StayInTouchNote,
        Self::Phone,
        Self::Fax,
        Self::MobilePhone,
        Self::Alias,
        Self::CommunityNickname,
        Self::BadgeText,
        Self::IsActive,
        Self::TimeZoneSidKey,
        Self::UserRoleId,
        Self::LocaleSidKey,
        Self::ReceivesInfoEmails,
        Self::ReceivesAdminInfoEmails,
        Self::EmailEncodingKey,
        Self::DefaultCurrencyIsoCode,
        Self::CurrencyIsoCode,
        Self::ProfileId,
        Self::UserType,
        Self::StartDay,
        Self::EndDay,
        Self::LanguageLocaleKey,
        Self::EmployeeNumber,
        Self::DelegatedApproverId,
        Self::ManagerId,
        Self::LastLoginDate,
        Self::LastPasswordChangeDate,
        Self::CreatedDate,
        Self::CreatedById,
        Self::LastModifiedDate,
        Self::LastModifiedById,
        Self::SystemModstamp,
        Self::PasswordExpirationDate,
        Self::NumberOfFailedLogins,
        Self::SuAccessExpirationDate,
        Self::OfflineTrialExpirationDate,
        Self::OfflinePdaTrialExpirationDate,
        Self::UserPermissionsMarketingUser,
        Self::UserPermissionsOfflineUser,
        Self::UserPermissionsAvantgoUser,
        Self::UserPermissionsCallCenterAutoLogin,
        Self::UserPermissionsSFContentUser,
        Self::UserPermissionsKnowledgeUser,
        Self::UserPermissionsInteractionUser,
        Self::UserPermissionsSupportUser,
        Self::UserPermissionsJigsawProspectingUser,
        Self::UserPermissionsWorkDotComUserFeature,
        Self::ForecastEnabled,
        Self::UserPreferencesActivityRemindersPopup,
        Self::UserPreferencesEventRemindersCheckboxDefault,
        Self::UserPreferencesTaskRemindersCheckboxDefault,
        Self::UserPreferencesReminderSoundOff,
        Self::UserPreferencesDisableAllFeedsEmail,
        Self::UserPreferencesDisableFollowersEmail,
        Self::UserPreferencesDisableProfilePostEmail,
        Self::UserPreferencesDisableChangeCommentEmail,
        Self::UserPreferencesDisableLaterCommentEmail,
        Self::UserPreferencesDisProfPostCommentEmail,
        Self::UserPreferencesContentNoEmail,
        Self::UserPreferencesContentEmailAsAndWhen,
        Self::UserPreferencesApexPagesDeveloperMode,
        Self::UserPreferencesReceiveNoNotificationsAsApprover,
        Self::UserPreferencesReceiveNotificationsAsDelegatedApprover,
        Self::UserPreferencesHideCSNGetChatterMobileTask,
        Self::UserPreferencesDisableMentionsPostEmail,
        Self::UserPreferencesDisMentionsCommentEmail,
        Self::UserPreferencesHideCSNDesktopTask,
        Self::UserPreferencesHideChatterOnboardingSplash,
        Self::UserPreferencesHideSecondChatterOnboardingSplash,
        Self::UserPreferencesDisCommentAfterLikeEmail,
        Self::UserPreferencesDisableLikeEmail,
        Self::UserPreferencesSortFeedByComment,
        Self::UserPreferencesDisableMessageEmail,
        Self::UserPreferencesDismissRecordChannelsSuggestedObjects,
        Self::UserPreferencesJigsawListUser,
        Self::UserPreferencesDisableBookmarkEmail,
        Self::UserPreferencesDisableSharePostEmail,
        Self::UserPreferencesActionLauncherEinsteinGptConsent,
        Self::UserPreferencesAssistiveActionsEnabledInActionLauncher,
        Self::UserPreferencesEnableAutoSubForFeeds,
        Self::UserPreferencesDisableFileShareNotificationsForApi,
        Self::UserPreferencesEnableLwrLexPilot,
        Self::UserPreferencesShowTitleToExternalUsers,
        Self::UserPreferencesShowManagerToExternalUsers,
        Self::UserPreferencesShowEmailToExternalUsers,
        Self::UserPreferencesShowWorkPhoneToExternalUsers,
        Self::UserPreferencesShowMobilePhoneToExternalUsers,
        Self::UserPreferencesShowFaxToExternalUsers,
        Self::UserPreferencesShowStreetAddressToExternalUsers,
        Self::UserPreferencesShowCityToExternalUsers,
        Self::UserPreferencesShowStateToExternalUsers,
        Self::UserPreferencesShowPostalCodeToExternalUsers,
        Self::UserPreferencesShowCountryToExternalUsers,
        Self::UserPreferencesShowProfilePicToGuestUsers,
        Self::UserPreferencesShowTitleToGuestUsers,
        Self::UserPreferencesShowCityToGuestUsers,
        Self::UserPreferencesShowStateToGuestUsers,
        Self::UserPreferencesShowPostalCodeToGuestUsers,
        Self::UserPreferencesShowCountryToGuestUsers,
        Self::UserPreferencesShowForecastingChangeSignals,
        Self::UserPreferencesLiveAgentMiawSetupDeflection,
        Self::UserPreferencesHideS1BrowserUI,
        Self::UserPreferencesDisableEndorsementEmail,
        Self::UserPreferencesPathAssistantCollapsed,
        Self::UserPreferencesCacheDiagnostics,
        Self::UserPreferencesShowEmailToGuestUsers,
        Self::UserPreferencesShowManagerToGuestUsers,
        Self::UserPreferencesShowWorkPhoneToGuestUsers,
        Self::UserPreferencesShowMobilePhoneToGuestUsers,
        Self::UserPreferencesShowFaxToGuestUsers,
        Self::UserPreferencesShowStreetAddressToGuestUsers,
        Self::UserPreferencesLightningExperiencePreferred,
        Self::UserPreferencesPreviewLightning,
        Self::UserPreferencesHideEndUserOnboardingAssistantModal,
        Self::UserPreferencesHideLightningMigrationModal,
        Self::UserPreferencesHideSfxWelcomeMat,
        Self::UserPreferencesHideBiggerPhotoCallout,
        Self::UserPreferencesGlobalNavBarWTShown,
        Self::UserPreferencesGlobalNavGridMenuWTShown,
        Self::UserPreferencesCreateLEXAppsWTShown,
        Self::UserPreferencesFavoritesWTShown,
        Self::UserPreferencesRecordHomeSectionCollapseWTShown,
        Self::UserPreferencesRecordHomeReservedWTShown,
        Self::UserPreferencesFavoritesShowTopFavorites,
        Self::UserPreferencesMyS1WelcomeSplashShown,
        Self::UserPreferencesExcludeMailAppAttachments,
        Self::UserPreferencesSuppressTaskSFXReminders,
        Self::UserPreferencesSuppressEventSFXReminders,
        Self::UserPreferencesPreviewCustomTheme,
        Self::UserPreferencesHasCelebrationBadge,
        Self::UserPreferencesUserDebugModePref,
        Self::UserPreferencesSRHOverrideActivities,
        Self::UserPreferencesNewLightningReportRunPageEnabled,
        Self::UserPreferencesReverseOpenActivitiesView,
        Self::UserPreferencesEmailSummarizationGptConsent,
        Self::UserPreferencesShowTerritoryTimeZoneShifts,
        Self::UserPreferencesHasSentWarningEmail,
        Self::UserPreferencesHasSentWarningEmail238,
        Self::UserPreferencesHasSentWarningEmail240,
        Self::UserPreferencesDismissPersonalSpaceLegalMessage,
        Self::UserPreferencesNativeEmailClient,
        Self::UserPreferencesDismissReuseUpdateReminderModal,
        Self::UserPreferencesBRELookupTableWelcomeMat,
        Self::UserPreferencesHideBrowseProductRedirectConfirmation,
        Self::UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal,
        Self::UserPreferencesAIRelationshipResearchUserConsent,
        Self::UserPreferencesHideOnlineSalesAppWelcomeMat,
        Self::UserPreferencesHideManagedEcaMobilePubModal,
        Self::UserPreferencesGenAISummarizationUserConsent,
        Self::UserPreferencesHideFlowTypeChangeConfirmationModal,
        Self::UserPreferencesShowForecastingRoundedAmounts,
        Self::HasUserVerifiedPhone,
        Self::HasUserVerifiedEmail,
        Self::IsPartner,
        Self::ContactId,
        Self::AccountId,
        Self::CallCenterId,
        Self::Extension,
        Self::PortalRole,
        Self::IsPortalEnabled,
        Self::IsPortalSelfRegistered,
        Self::FederationIdentifier,
        Self::AboutMe,
        Self::FullPhotoUrl,
        Self::SmallPhotoUrl,
        Self::IsExtIndicatorVisible,
        Self::OutOfOfficeMessage,
        Self::MediumPhotoUrl,
        Self::DigestFrequency,
        Self::DefaultGroupNotificationFrequency,
        Self::JigsawImportLimitOverride,
        Self::IsPrmSuperUser,
        Self::LastViewedDate,
        Self::LastReferencedDate,
        Self::BannerPhotoUrl,
        Self::SmallBannerPhotoUrl,
        Self::MediumBannerPhotoUrl,
        Self::IsProfilePhotoActive,
        Self::IndividualId,
    ];

    fn descriptor(self) -> &'static SObjectFieldDescriptor {
        match self {
            Self::Id => &FIELDS[0],
            Self::Username => &FIELDS[1],
            Self::LastName => &FIELDS[2],
            Self::FirstName => &FIELDS[3],
            Self::Name => &FIELDS[4],
            Self::CompanyName => &FIELDS[5],
            Self::Division => &FIELDS[6],
            Self::Department => &FIELDS[7],
            Self::Title => &FIELDS[8],
            Self::Street => &FIELDS[9],
            Self::City => &FIELDS[10],
            Self::State => &FIELDS[11],
            Self::PostalCode => &FIELDS[12],
            Self::Country => &FIELDS[13],
            Self::Latitude => &FIELDS[14],
            Self::Longitude => &FIELDS[15],
            Self::GeocodeAccuracy => &FIELDS[16],
            Self::Address => &FIELDS[17],
            Self::Email => &FIELDS[18],
            Self::EmailPreferencesAutoBcc => &FIELDS[19],
            Self::EmailPreferencesAutoBccStayInTouch => &FIELDS[20],
            Self::EmailPreferencesStayInTouchReminder => &FIELDS[21],
            Self::SenderEmail => &FIELDS[22],
            Self::SenderName => &FIELDS[23],
            Self::Signature => &FIELDS[24],
            Self::StayInTouchSubject => &FIELDS[25],
            Self::StayInTouchSignature => &FIELDS[26],
            Self::StayInTouchNote => &FIELDS[27],
            Self::Phone => &FIELDS[28],
            Self::Fax => &FIELDS[29],
            Self::MobilePhone => &FIELDS[30],
            Self::Alias => &FIELDS[31],
            Self::CommunityNickname => &FIELDS[32],
            Self::BadgeText => &FIELDS[33],
            Self::IsActive => &FIELDS[34],
            Self::TimeZoneSidKey => &FIELDS[35],
            Self::UserRoleId => &FIELDS[36],
            Self::LocaleSidKey => &FIELDS[37],
            Self::ReceivesInfoEmails => &FIELDS[38],
            Self::ReceivesAdminInfoEmails => &FIELDS[39],
            Self::EmailEncodingKey => &FIELDS[40],
            Self::DefaultCurrencyIsoCode => &FIELDS[41],
            Self::CurrencyIsoCode => &FIELDS[42],
            Self::ProfileId => &FIELDS[43],
            Self::UserType => &FIELDS[44],
            Self::StartDay => &FIELDS[45],
            Self::EndDay => &FIELDS[46],
            Self::LanguageLocaleKey => &FIELDS[47],
            Self::EmployeeNumber => &FIELDS[48],
            Self::DelegatedApproverId => &FIELDS[49],
            Self::ManagerId => &FIELDS[50],
            Self::LastLoginDate => &FIELDS[51],
            Self::LastPasswordChangeDate => &FIELDS[52],
            Self::CreatedDate => &FIELDS[53],
            Self::CreatedById => &FIELDS[54],
            Self::LastModifiedDate => &FIELDS[55],
            Self::LastModifiedById => &FIELDS[56],
            Self::SystemModstamp => &FIELDS[57],
            Self::PasswordExpirationDate => &FIELDS[58],
            Self::NumberOfFailedLogins => &FIELDS[59],
            Self::SuAccessExpirationDate => &FIELDS[60],
            Self::OfflineTrialExpirationDate => &FIELDS[61],
            Self::OfflinePdaTrialExpirationDate => &FIELDS[62],
            Self::UserPermissionsMarketingUser => &FIELDS[63],
            Self::UserPermissionsOfflineUser => &FIELDS[64],
            Self::UserPermissionsAvantgoUser => &FIELDS[65],
            Self::UserPermissionsCallCenterAutoLogin => &FIELDS[66],
            Self::UserPermissionsSFContentUser => &FIELDS[67],
            Self::UserPermissionsKnowledgeUser => &FIELDS[68],
            Self::UserPermissionsInteractionUser => &FIELDS[69],
            Self::UserPermissionsSupportUser => &FIELDS[70],
            Self::UserPermissionsJigsawProspectingUser => &FIELDS[71],
            Self::UserPermissionsWorkDotComUserFeature => &FIELDS[72],
            Self::ForecastEnabled => &FIELDS[73],
            Self::UserPreferencesActivityRemindersPopup => &FIELDS[74],
            Self::UserPreferencesEventRemindersCheckboxDefault => &FIELDS[75],
            Self::UserPreferencesTaskRemindersCheckboxDefault => &FIELDS[76],
            Self::UserPreferencesReminderSoundOff => &FIELDS[77],
            Self::UserPreferencesDisableAllFeedsEmail => &FIELDS[78],
            Self::UserPreferencesDisableFollowersEmail => &FIELDS[79],
            Self::UserPreferencesDisableProfilePostEmail => &FIELDS[80],
            Self::UserPreferencesDisableChangeCommentEmail => &FIELDS[81],
            Self::UserPreferencesDisableLaterCommentEmail => &FIELDS[82],
            Self::UserPreferencesDisProfPostCommentEmail => &FIELDS[83],
            Self::UserPreferencesContentNoEmail => &FIELDS[84],
            Self::UserPreferencesContentEmailAsAndWhen => &FIELDS[85],
            Self::UserPreferencesApexPagesDeveloperMode => &FIELDS[86],
            Self::UserPreferencesReceiveNoNotificationsAsApprover => &FIELDS[87],
            Self::UserPreferencesReceiveNotificationsAsDelegatedApprover => &FIELDS[88],
            Self::UserPreferencesHideCSNGetChatterMobileTask => &FIELDS[89],
            Self::UserPreferencesDisableMentionsPostEmail => &FIELDS[90],
            Self::UserPreferencesDisMentionsCommentEmail => &FIELDS[91],
            Self::UserPreferencesHideCSNDesktopTask => &FIELDS[92],
            Self::UserPreferencesHideChatterOnboardingSplash => &FIELDS[93],
            Self::UserPreferencesHideSecondChatterOnboardingSplash => &FIELDS[94],
            Self::UserPreferencesDisCommentAfterLikeEmail => &FIELDS[95],
            Self::UserPreferencesDisableLikeEmail => &FIELDS[96],
            Self::UserPreferencesSortFeedByComment => &FIELDS[97],
            Self::UserPreferencesDisableMessageEmail => &FIELDS[98],
            Self::UserPreferencesDismissRecordChannelsSuggestedObjects => &FIELDS[99],
            Self::UserPreferencesJigsawListUser => &FIELDS[100],
            Self::UserPreferencesDisableBookmarkEmail => &FIELDS[101],
            Self::UserPreferencesDisableSharePostEmail => &FIELDS[102],
            Self::UserPreferencesActionLauncherEinsteinGptConsent => &FIELDS[103],
            Self::UserPreferencesAssistiveActionsEnabledInActionLauncher => &FIELDS[104],
            Self::UserPreferencesEnableAutoSubForFeeds => &FIELDS[105],
            Self::UserPreferencesDisableFileShareNotificationsForApi => &FIELDS[106],
            Self::UserPreferencesEnableLwrLexPilot => &FIELDS[107],
            Self::UserPreferencesShowTitleToExternalUsers => &FIELDS[108],
            Self::UserPreferencesShowManagerToExternalUsers => &FIELDS[109],
            Self::UserPreferencesShowEmailToExternalUsers => &FIELDS[110],
            Self::UserPreferencesShowWorkPhoneToExternalUsers => &FIELDS[111],
            Self::UserPreferencesShowMobilePhoneToExternalUsers => &FIELDS[112],
            Self::UserPreferencesShowFaxToExternalUsers => &FIELDS[113],
            Self::UserPreferencesShowStreetAddressToExternalUsers => &FIELDS[114],
            Self::UserPreferencesShowCityToExternalUsers => &FIELDS[115],
            Self::UserPreferencesShowStateToExternalUsers => &FIELDS[116],
            Self::UserPreferencesShowPostalCodeToExternalUsers => &FIELDS[117],
            Self::UserPreferencesShowCountryToExternalUsers => &FIELDS[118],
            Self::UserPreferencesShowProfilePicToGuestUsers => &FIELDS[119],
            Self::UserPreferencesShowTitleToGuestUsers => &FIELDS[120],
            Self::UserPreferencesShowCityToGuestUsers => &FIELDS[121],
            Self::UserPreferencesShowStateToGuestUsers => &FIELDS[122],
            Self::UserPreferencesShowPostalCodeToGuestUsers => &FIELDS[123],
            Self::UserPreferencesShowCountryToGuestUsers => &FIELDS[124],
            Self::UserPreferencesShowForecastingChangeSignals => &FIELDS[125],
            Self::UserPreferencesLiveAgentMiawSetupDeflection => &FIELDS[126],
            Self::UserPreferencesHideS1BrowserUI => &FIELDS[127],
            Self::UserPreferencesDisableEndorsementEmail => &FIELDS[128],
            Self::UserPreferencesPathAssistantCollapsed => &FIELDS[129],
            Self::UserPreferencesCacheDiagnostics => &FIELDS[130],
            Self::UserPreferencesShowEmailToGuestUsers => &FIELDS[131],
            Self::UserPreferencesShowManagerToGuestUsers => &FIELDS[132],
            Self::UserPreferencesShowWorkPhoneToGuestUsers => &FIELDS[133],
            Self::UserPreferencesShowMobilePhoneToGuestUsers => &FIELDS[134],
            Self::UserPreferencesShowFaxToGuestUsers => &FIELDS[135],
            Self::UserPreferencesShowStreetAddressToGuestUsers => &FIELDS[136],
            Self::UserPreferencesLightningExperiencePreferred => &FIELDS[137],
            Self::UserPreferencesPreviewLightning => &FIELDS[138],
            Self::UserPreferencesHideEndUserOnboardingAssistantModal => &FIELDS[139],
            Self::UserPreferencesHideLightningMigrationModal => &FIELDS[140],
            Self::UserPreferencesHideSfxWelcomeMat => &FIELDS[141],
            Self::UserPreferencesHideBiggerPhotoCallout => &FIELDS[142],
            Self::UserPreferencesGlobalNavBarWTShown => &FIELDS[143],
            Self::UserPreferencesGlobalNavGridMenuWTShown => &FIELDS[144],
            Self::UserPreferencesCreateLEXAppsWTShown => &FIELDS[145],
            Self::UserPreferencesFavoritesWTShown => &FIELDS[146],
            Self::UserPreferencesRecordHomeSectionCollapseWTShown => &FIELDS[147],
            Self::UserPreferencesRecordHomeReservedWTShown => &FIELDS[148],
            Self::UserPreferencesFavoritesShowTopFavorites => &FIELDS[149],
            Self::UserPreferencesMyS1WelcomeSplashShown => &FIELDS[150],
            Self::UserPreferencesExcludeMailAppAttachments => &FIELDS[151],
            Self::UserPreferencesSuppressTaskSFXReminders => &FIELDS[152],
            Self::UserPreferencesSuppressEventSFXReminders => &FIELDS[153],
            Self::UserPreferencesPreviewCustomTheme => &FIELDS[154],
            Self::UserPreferencesHasCelebrationBadge => &FIELDS[155],
            Self::UserPreferencesUserDebugModePref => &FIELDS[156],
            Self::UserPreferencesSRHOverrideActivities => &FIELDS[157],
            Self::UserPreferencesNewLightningReportRunPageEnabled => &FIELDS[158],
            Self::UserPreferencesReverseOpenActivitiesView => &FIELDS[159],
            Self::UserPreferencesEmailSummarizationGptConsent => &FIELDS[160],
            Self::UserPreferencesShowTerritoryTimeZoneShifts => &FIELDS[161],
            Self::UserPreferencesHasSentWarningEmail => &FIELDS[162],
            Self::UserPreferencesHasSentWarningEmail238 => &FIELDS[163],
            Self::UserPreferencesHasSentWarningEmail240 => &FIELDS[164],
            Self::UserPreferencesDismissPersonalSpaceLegalMessage => &FIELDS[165],
            Self::UserPreferencesNativeEmailClient => &FIELDS[166],
            Self::UserPreferencesDismissReuseUpdateReminderModal => &FIELDS[167],
            Self::UserPreferencesBRELookupTableWelcomeMat => &FIELDS[168],
            Self::UserPreferencesHideBrowseProductRedirectConfirmation => &FIELDS[169],
            Self::UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal => &FIELDS[170],
            Self::UserPreferencesAIRelationshipResearchUserConsent => &FIELDS[171],
            Self::UserPreferencesHideOnlineSalesAppWelcomeMat => &FIELDS[172],
            Self::UserPreferencesHideManagedEcaMobilePubModal => &FIELDS[173],
            Self::UserPreferencesGenAISummarizationUserConsent => &FIELDS[174],
            Self::UserPreferencesHideFlowTypeChangeConfirmationModal => &FIELDS[175],
            Self::UserPreferencesShowForecastingRoundedAmounts => &FIELDS[176],
            Self::HasUserVerifiedPhone => &FIELDS[177],
            Self::HasUserVerifiedEmail => &FIELDS[178],
            Self::IsPartner => &FIELDS[179],
            Self::ContactId => &FIELDS[180],
            Self::AccountId => &FIELDS[181],
            Self::CallCenterId => &FIELDS[182],
            Self::Extension => &FIELDS[183],
            Self::PortalRole => &FIELDS[184],
            Self::IsPortalEnabled => &FIELDS[185],
            Self::IsPortalSelfRegistered => &FIELDS[186],
            Self::FederationIdentifier => &FIELDS[187],
            Self::AboutMe => &FIELDS[188],
            Self::FullPhotoUrl => &FIELDS[189],
            Self::SmallPhotoUrl => &FIELDS[190],
            Self::IsExtIndicatorVisible => &FIELDS[191],
            Self::OutOfOfficeMessage => &FIELDS[192],
            Self::MediumPhotoUrl => &FIELDS[193],
            Self::DigestFrequency => &FIELDS[194],
            Self::DefaultGroupNotificationFrequency => &FIELDS[195],
            Self::JigsawImportLimitOverride => &FIELDS[196],
            Self::IsPrmSuperUser => &FIELDS[197],
            Self::LastViewedDate => &FIELDS[198],
            Self::LastReferencedDate => &FIELDS[199],
            Self::BannerPhotoUrl => &FIELDS[200],
            Self::SmallBannerPhotoUrl => &FIELDS[201],
            Self::MediumBannerPhotoUrl => &FIELDS[202],
            Self::IsProfilePhotoActive => &FIELDS[203],
            Self::IndividualId => &FIELDS[204],
        }
    }
}

/// A value of `User.GeocodeAccuracy`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserGeocodeAccuracyValue {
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

impl ListedValue for UserGeocodeAccuracyValue {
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

/// A value of `User.TimeZoneSidKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserTimeZoneSidKeyValue {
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

impl ListedValue for UserTimeZoneSidKeyValue {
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

/// A value of `User.LocaleSidKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserLocaleSidKeyValue {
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

impl ListedValue for UserLocaleSidKeyValue {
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

/// A value of `User.EmailEncodingKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserEmailEncodingKeyValue {
    /// `UTF-8`.
    #[serde(rename = "UTF-8")]
    UTF8,
    /// `ISO-8859-1`.
    #[serde(rename = "ISO-8859-1")]
    ISO88591,
    /// `Shift_JIS`.
    #[serde(rename = "Shift_JIS")]
    ShiftJIS,
    /// `ISO-2022-JP`.
    #[serde(rename = "ISO-2022-JP")]
    ISO2022JP,
    /// `EUC-JP`.
    #[serde(rename = "EUC-JP")]
    EUCJP,
    /// `ks_c_5601-1987`.
    #[serde(rename = "ks_c_5601-1987")]
    KsC56011987,
    /// `Big5`.
    #[serde(rename = "Big5")]
    Big5,
    /// `GB2312`.
    #[serde(rename = "GB2312")]
    GB2312,
    /// `Big5-HKSCS`.
    #[serde(rename = "Big5-HKSCS")]
    Big5HKSCS,
    /// `x-SJIS_0213`.
    #[serde(rename = "x-SJIS_0213")]
    XSJIS0213,
}

impl ListedValue for UserEmailEncodingKeyValue {
    const LISTED: &'static [Self] = &[
        Self::UTF8,
        Self::ISO88591,
        Self::ShiftJIS,
        Self::ISO2022JP,
        Self::EUCJP,
        Self::KsC56011987,
        Self::Big5,
        Self::GB2312,
        Self::Big5HKSCS,
        Self::XSJIS0213,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::UTF8 => "UTF-8",
            Self::ISO88591 => "ISO-8859-1",
            Self::ShiftJIS => "Shift_JIS",
            Self::ISO2022JP => "ISO-2022-JP",
            Self::EUCJP => "EUC-JP",
            Self::KsC56011987 => "ks_c_5601-1987",
            Self::Big5 => "Big5",
            Self::GB2312 => "GB2312",
            Self::Big5HKSCS => "Big5-HKSCS",
            Self::XSJIS0213 => "x-SJIS_0213",
        }
    }
}

/// A value of `User.UserType`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserUserTypeValue {
    /// `Standard`.
    #[serde(rename = "Standard")]
    Standard,
    /// `PowerPartner`.
    #[serde(rename = "PowerPartner")]
    PowerPartner,
    /// `PowerCustomerSuccess`.
    #[serde(rename = "PowerCustomerSuccess")]
    PowerCustomerSuccess,
    /// `CustomerSuccess`.
    #[serde(rename = "CustomerSuccess")]
    CustomerSuccess,
    /// `Guest`.
    #[serde(rename = "Guest")]
    Guest,
    /// `CspLitePortal`.
    #[serde(rename = "CspLitePortal")]
    CspLitePortal,
    /// `CsnOnly`.
    #[serde(rename = "CsnOnly")]
    CsnOnly,
    /// `SelfService`.
    #[serde(rename = "SelfService")]
    SelfService,
}

impl ListedValue for UserUserTypeValue {
    const LISTED: &'static [Self] = &[
        Self::Standard,
        Self::PowerPartner,
        Self::PowerCustomerSuccess,
        Self::CustomerSuccess,
        Self::Guest,
        Self::CspLitePortal,
        Self::CsnOnly,
        Self::SelfService,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::PowerPartner => "PowerPartner",
            Self::PowerCustomerSuccess => "PowerCustomerSuccess",
            Self::CustomerSuccess => "CustomerSuccess",
            Self::Guest => "Guest",
            Self::CspLitePortal => "CspLitePortal",
            Self::CsnOnly => "CsnOnly",
            Self::SelfService => "SelfService",
        }
    }
}

/// A value of `User.StartDay`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserStartDayValue {
    /// `0`.
    #[serde(rename = "0")]
    _0,
    /// `1`.
    #[serde(rename = "1")]
    _1,
    /// `2`.
    #[serde(rename = "2")]
    _2,
    /// `3`.
    #[serde(rename = "3")]
    _3,
    /// `4`.
    #[serde(rename = "4")]
    _4,
    /// `5`.
    #[serde(rename = "5")]
    _5,
    /// `6`.
    #[serde(rename = "6")]
    _6,
    /// `7`.
    #[serde(rename = "7")]
    _7,
    /// `8`.
    #[serde(rename = "8")]
    _8,
    /// `9`.
    #[serde(rename = "9")]
    _9,
    /// `10`.
    #[serde(rename = "10")]
    _10,
    /// `11`.
    #[serde(rename = "11")]
    _11,
    /// `12`.
    #[serde(rename = "12")]
    _12,
    /// `13`.
    #[serde(rename = "13")]
    _13,
    /// `14`.
    #[serde(rename = "14")]
    _14,
    /// `15`.
    #[serde(rename = "15")]
    _15,
    /// `16`.
    #[serde(rename = "16")]
    _16,
    /// `17`.
    #[serde(rename = "17")]
    _17,
    /// `18`.
    #[serde(rename = "18")]
    _18,
    /// `19`.
    #[serde(rename = "19")]
    _19,
    /// `20`.
    #[serde(rename = "20")]
    _20,
    /// `21`.
    #[serde(rename = "21")]
    _21,
    /// `22`.
    #[serde(rename = "22")]
    _22,
    /// `23`.
    #[serde(rename = "23")]
    _23,
}

impl ListedValue for UserStartDayValue {
    const LISTED: &'static [Self] = &[
        Self::_0,
        Self::_1,
        Self::_2,
        Self::_3,
        Self::_4,
        Self::_5,
        Self::_6,
        Self::_7,
        Self::_8,
        Self::_9,
        Self::_10,
        Self::_11,
        Self::_12,
        Self::_13,
        Self::_14,
        Self::_15,
        Self::_16,
        Self::_17,
        Self::_18,
        Self::_19,
        Self::_20,
        Self::_21,
        Self::_22,
        Self::_23,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::_0 => "0",
            Self::_1 => "1",
            Self::_2 => "2",
            Self::_3 => "3",
            Self::_4 => "4",
            Self::_5 => "5",
            Self::_6 => "6",
            Self::_7 => "7",
            Self::_8 => "8",
            Self::_9 => "9",
            Self::_10 => "10",
            Self::_11 => "11",
            Self::_12 => "12",
            Self::_13 => "13",
            Self::_14 => "14",
            Self::_15 => "15",
            Self::_16 => "16",
            Self::_17 => "17",
            Self::_18 => "18",
            Self::_19 => "19",
            Self::_20 => "20",
            Self::_21 => "21",
            Self::_22 => "22",
            Self::_23 => "23",
        }
    }
}

/// A value of `User.EndDay`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserEndDayValue {
    /// `0`.
    #[serde(rename = "0")]
    _0,
    /// `1`.
    #[serde(rename = "1")]
    _1,
    /// `2`.
    #[serde(rename = "2")]
    _2,
    /// `3`.
    #[serde(rename = "3")]
    _3,
    /// `4`.
    #[serde(rename = "4")]
    _4,
    /// `5`.
    #[serde(rename = "5")]
    _5,
    /// `6`.
    #[serde(rename = "6")]
    _6,
    /// `7`.
    #[serde(rename = "7")]
    _7,
    /// `8`.
    #[serde(rename = "8")]
    _8,
    /// `9`.
    #[serde(rename = "9")]
    _9,
    /// `10`.
    #[serde(rename = "10")]
    _10,
    /// `11`.
    #[serde(rename = "11")]
    _11,
    /// `12`.
    #[serde(rename = "12")]
    _12,
    /// `13`.
    #[serde(rename = "13")]
    _13,
    /// `14`.
    #[serde(rename = "14")]
    _14,
    /// `15`.
    #[serde(rename = "15")]
    _15,
    /// `16`.
    #[serde(rename = "16")]
    _16,
    /// `17`.
    #[serde(rename = "17")]
    _17,
    /// `18`.
    #[serde(rename = "18")]
    _18,
    /// `19`.
    #[serde(rename = "19")]
    _19,
    /// `20`.
    #[serde(rename = "20")]
    _20,
    /// `21`.
    #[serde(rename = "21")]
    _21,
    /// `22`.
    #[serde(rename = "22")]
    _22,
    /// `23`.
    #[serde(rename = "23")]
    _23,
}

impl ListedValue for UserEndDayValue {
    const LISTED: &'static [Self] = &[
        Self::_0,
        Self::_1,
        Self::_2,
        Self::_3,
        Self::_4,
        Self::_5,
        Self::_6,
        Self::_7,
        Self::_8,
        Self::_9,
        Self::_10,
        Self::_11,
        Self::_12,
        Self::_13,
        Self::_14,
        Self::_15,
        Self::_16,
        Self::_17,
        Self::_18,
        Self::_19,
        Self::_20,
        Self::_21,
        Self::_22,
        Self::_23,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::_0 => "0",
            Self::_1 => "1",
            Self::_2 => "2",
            Self::_3 => "3",
            Self::_4 => "4",
            Self::_5 => "5",
            Self::_6 => "6",
            Self::_7 => "7",
            Self::_8 => "8",
            Self::_9 => "9",
            Self::_10 => "10",
            Self::_11 => "11",
            Self::_12 => "12",
            Self::_13 => "13",
            Self::_14 => "14",
            Self::_15 => "15",
            Self::_16 => "16",
            Self::_17 => "17",
            Self::_18 => "18",
            Self::_19 => "19",
            Self::_20 => "20",
            Self::_21 => "21",
            Self::_22 => "22",
            Self::_23 => "23",
        }
    }
}

/// A value of `User.LanguageLocaleKey`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserLanguageLocaleKeyValue {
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

impl ListedValue for UserLanguageLocaleKeyValue {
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

/// A value of `User.PortalRole`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserPortalRoleValue {
    /// `Executive`.
    #[serde(rename = "Executive")]
    Executive,
    /// `Manager`.
    #[serde(rename = "Manager")]
    Manager,
    /// `Worker`.
    #[serde(rename = "Worker")]
    Worker,
    /// `PersonAccount`.
    #[serde(rename = "PersonAccount")]
    PersonAccount,
}

impl ListedValue for UserPortalRoleValue {
    const LISTED: &'static [Self] = &[
        Self::Executive,
        Self::Manager,
        Self::Worker,
        Self::PersonAccount,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Executive => "Executive",
            Self::Manager => "Manager",
            Self::Worker => "Worker",
            Self::PersonAccount => "PersonAccount",
        }
    }
}

/// A value of `User.DigestFrequency`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserDigestFrequencyValue {
    /// `D`.
    #[serde(rename = "D")]
    D,
    /// `W`.
    #[serde(rename = "W")]
    W,
    /// `N`.
    #[serde(rename = "N")]
    N,
}

impl ListedValue for UserDigestFrequencyValue {
    const LISTED: &'static [Self] = &[Self::D, Self::W, Self::N];

    fn as_str(self) -> &'static str {
        match self {
            Self::D => "D",
            Self::W => "W",
            Self::N => "N",
        }
    }
}

/// A value of `User.DefaultGroupNotificationFrequency`, a restricted picklist.
///
/// A closed [`ListedValue`]: one variant per value the describe lists and no other, as a create
/// sends it. The record holds a [`Picklist`] of it, which also keeps text a newer release adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum UserDefaultGroupNotificationFrequencyValue {
    /// `P`.
    #[serde(rename = "P")]
    P,
    /// `D`.
    #[serde(rename = "D")]
    D,
    /// `W`.
    #[serde(rename = "W")]
    W,
    /// `N`.
    #[serde(rename = "N")]
    N,
}

impl ListedValue for UserDefaultGroupNotificationFrequencyValue {
    const LISTED: &'static [Self] = &[Self::P, Self::D, Self::W, Self::N];

    fn as_str(self) -> &'static str {
        match self {
            Self::P => "P",
            Self::D => "D",
            Self::W => "W",
            Self::N => "N",
        }
    }
}

/// The facts of `User`.
pub static USER_SOBJECT_DESCRIPTOR: SObjectDescriptor = SObjectDescriptor::new(
    "User",
    "User",
    "sobjects::user",
    "sobject-user",
    SObjectApi::Rest,
)
.with_key_prefix(KeyPrefix::from_static("005"))
.with_createable(true)
.with_updateable(true)
.with_queryable(true)
.with_retrieveable(true)
.with_searchable(true)
.with_triggerable(true)
.with_replicateable(true)
.with_fields(&FIELDS)
.with_child_relationships(&CHILD_RELATIONSHIPS);

/// The facts of each field, in describe order.
static FIELDS: [SObjectFieldDescriptor; 205] = [
    SObjectFieldDescriptor::new("Id", "id", FieldType::Id, "tns:ID")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(18)
        .with_byte_length(18),
    SObjectFieldDescriptor::new("Username", "username", FieldType::String, "xsd:string")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("LastName", "last_name", FieldType::String, "xsd:string")
        .with_extra_type_info("personname")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240)
        .with_compound_field_name("Name"),
    SObjectFieldDescriptor::new("FirstName", "first_name", FieldType::String, "xsd:string")
        .with_extra_type_info("personname")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_compound_field_name("Name"),
    SObjectFieldDescriptor::new("Name", "name", FieldType::String, "xsd:string")
        .with_extra_type_info("personname")
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(121)
        .with_byte_length(363),
    SObjectFieldDescriptor::new(
        "CompanyName",
        "company_name",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new("Division", "division", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Department", "department", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Title", "title", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Street", "street", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(255)
        .with_byte_length(765)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("City", "city", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("State", "state", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("PostalCode", "postal_code", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(20)
        .with_byte_length(60)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Country", "country", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Latitude", "latitude", FieldType::Double, "xsd:double")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_precision(18)
        .with_scale(15)
        .with_compound_field_name("Address"),
    SObjectFieldDescriptor::new("Longitude", "longitude", FieldType::Double, "xsd:double")
        .with_nillable(true)
        .with_createable(true)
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
    .with_createable(true)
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
    SObjectFieldDescriptor::new("Email", "email", FieldType::Email, "xsd:string")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_id_lookup(true)
        .with_length(128)
        .with_byte_length(384),
    SObjectFieldDescriptor::new(
        "EmailPreferencesAutoBcc",
        "email_preferences_auto_bcc",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "EmailPreferencesAutoBccStayInTouch",
        "email_preferences_auto_bcc_stay_in_touch",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "EmailPreferencesStayInTouchReminder",
        "email_preferences_stay_in_touch_reminder",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "SenderEmail",
        "sender_email",
        FieldType::Email,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new("SenderName", "sender_name", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("Signature", "signature", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_length(1333)
        .with_byte_length(3999),
    SObjectFieldDescriptor::new(
        "StayInTouchSubject",
        "stay_in_touch_subject",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(80)
    .with_byte_length(240),
    SObjectFieldDescriptor::new(
        "StayInTouchSignature",
        "stay_in_touch_signature",
        FieldType::TextArea,
        "xsd:string",
    )
    .with_extra_type_info("plaintextarea")
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(512)
    .with_byte_length(1536),
    SObjectFieldDescriptor::new(
        "StayInTouchNote",
        "stay_in_touch_note",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(512)
    .with_byte_length(1536),
    SObjectFieldDescriptor::new("Phone", "phone", FieldType::Phone, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120),
    SObjectFieldDescriptor::new("Fax", "fax", FieldType::Phone, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120),
    SObjectFieldDescriptor::new(
        "MobilePhone",
        "mobile_phone",
        FieldType::Phone,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120),
    SObjectFieldDescriptor::new("Alias", "alias", FieldType::String, "xsd:string")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(8)
        .with_byte_length(24),
    SObjectFieldDescriptor::new(
        "CommunityNickname",
        "community_nickname",
        FieldType::String,
        "xsd:string",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120),
    SObjectFieldDescriptor::new("BadgeText", "badge_text", FieldType::String, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(80)
        .with_byte_length(240),
    SObjectFieldDescriptor::new("IsActive", "is_active", FieldType::Boolean, "xsd:boolean")
        .with_createable(true)
        .with_updateable(true)
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new(
        "TimeZoneSidKey",
        "time_zone_sid_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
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
    SObjectFieldDescriptor::new("UserRoleId", "user_role_id", FieldType::Reference, "tns:ID")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["UserRole"])
        .with_relationship_name("UserRole"),
    SObjectFieldDescriptor::new(
        "LocaleSidKey",
        "locale_sid_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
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
        "ReceivesInfoEmails",
        "receives_info_emails",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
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
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "EmailEncodingKey",
        "email_encoding_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&[
        "UTF-8",
        "ISO-8859-1",
        "Shift_JIS",
        "ISO-2022-JP",
        "EUC-JP",
        "ks_c_5601-1987",
        "Big5",
        "GB2312",
        "Big5-HKSCS",
        "x-SJIS_0213",
    ]),
    SObjectFieldDescriptor::new(
        "DefaultCurrencyIsoCode",
        "default_currency_iso_code",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(3)
    .with_byte_length(9)
    .with_restricted_picklist(true),
    SObjectFieldDescriptor::new(
        "CurrencyIsoCode",
        "currency_iso_code",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(3)
    .with_byte_length(9)
    .with_restricted_picklist(true),
    SObjectFieldDescriptor::new("ProfileId", "profile_id", FieldType::Reference, "tns:ID")
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["Profile"])
        .with_relationship_name("Profile"),
    SObjectFieldDescriptor::new("UserType", "user_type", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_restricted_picklist(true)
        .with_picklist_values(&[
            "Standard",
            "PowerPartner",
            "PowerCustomerSuccess",
            "CustomerSuccess",
            "Guest",
            "CspLitePortal",
            "CsnOnly",
            "SelfService",
        ]),
    SObjectFieldDescriptor::new("StartDay", "start_day", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_restricted_picklist(true)
        .with_picklist_values(&[
            "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15",
            "16", "17", "18", "19", "20", "21", "22", "23",
        ]),
    SObjectFieldDescriptor::new("EndDay", "end_day", FieldType::Picklist, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120)
        .with_restricted_picklist(true)
        .with_picklist_values(&[
            "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15",
            "16", "17", "18", "19", "20", "21", "22", "23",
        ]),
    SObjectFieldDescriptor::new(
        "LanguageLocaleKey",
        "language_locale_key",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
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
        "EmployeeNumber",
        "employee_number",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_id_lookup(true)
    .with_length(20)
    .with_byte_length(60),
    SObjectFieldDescriptor::new(
        "DelegatedApproverId",
        "delegated_approver_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["Group", "User"])
    .with_polymorphic_foreign_key(true),
    SObjectFieldDescriptor::new("ManagerId", "manager_id", FieldType::Reference, "tns:ID")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["User"])
        .with_relationship_name("Manager"),
    SObjectFieldDescriptor::new(
        "LastLoginDate",
        "last_login_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "LastPasswordChangeDate",
        "last_password_change_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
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
        "PasswordExpirationDate",
        "password_expiration_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "NumberOfFailedLogins",
        "number_of_failed_logins",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "SuAccessExpirationDate",
        "su_access_expiration_date",
        FieldType::Date,
        "xsd:date",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "OfflineTrialExpirationDate",
        "offline_trial_expiration_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "OfflinePdaTrialExpirationDate",
        "offline_pda_trial_expiration_date",
        FieldType::DateTime,
        "xsd:dateTime",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsMarketingUser",
        "user_permissions_marketing_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsOfflineUser",
        "user_permissions_offline_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsAvantgoUser",
        "user_permissions_avantgo_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsCallCenterAutoLogin",
        "user_permissions_call_center_auto_login",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsSFContentUser",
        "user_permissions_sf_content_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsKnowledgeUser",
        "user_permissions_knowledge_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsInteractionUser",
        "user_permissions_interaction_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsSupportUser",
        "user_permissions_support_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsJigsawProspectingUser",
        "user_permissions_jigsaw_prospecting_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPermissionsWorkDotComUserFeature",
        "user_permissions_work_dot_com_user_feature",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "ForecastEnabled",
        "forecast_enabled",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesActivityRemindersPopup",
        "user_preferences_activity_reminders_popup",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesEventRemindersCheckboxDefault",
        "user_preferences_event_reminders_checkbox_default",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesTaskRemindersCheckboxDefault",
        "user_preferences_task_reminders_checkbox_default",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesReminderSoundOff",
        "user_preferences_reminder_sound_off",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableAllFeedsEmail",
        "user_preferences_disable_all_feeds_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableFollowersEmail",
        "user_preferences_disable_followers_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableProfilePostEmail",
        "user_preferences_disable_profile_post_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableChangeCommentEmail",
        "user_preferences_disable_change_comment_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableLaterCommentEmail",
        "user_preferences_disable_later_comment_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisProfPostCommentEmail",
        "user_preferences_dis_prof_post_comment_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesContentNoEmail",
        "user_preferences_content_no_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesContentEmailAsAndWhen",
        "user_preferences_content_email_as_and_when",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesApexPagesDeveloperMode",
        "user_preferences_apex_pages_developer_mode",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesReceiveNoNotificationsAsApprover",
        "user_preferences_receive_no_notifications_as_approver",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesReceiveNotificationsAsDelegatedApprover",
        "user_preferences_receive_notifications_as_delegated_approver",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideCSNGetChatterMobileTask",
        "user_preferences_hide_csn_get_chatter_mobile_task",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableMentionsPostEmail",
        "user_preferences_disable_mentions_post_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisMentionsCommentEmail",
        "user_preferences_dis_mentions_comment_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideCSNDesktopTask",
        "user_preferences_hide_csn_desktop_task",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideChatterOnboardingSplash",
        "user_preferences_hide_chatter_onboarding_splash",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideSecondChatterOnboardingSplash",
        "user_preferences_hide_second_chatter_onboarding_splash",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisCommentAfterLikeEmail",
        "user_preferences_dis_comment_after_like_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableLikeEmail",
        "user_preferences_disable_like_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesSortFeedByComment",
        "user_preferences_sort_feed_by_comment",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableMessageEmail",
        "user_preferences_disable_message_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDismissRecordChannelsSuggestedObjects",
        "user_preferences_dismiss_record_channels_suggested_objects",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesJigsawListUser",
        "user_preferences_jigsaw_list_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableBookmarkEmail",
        "user_preferences_disable_bookmark_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableSharePostEmail",
        "user_preferences_disable_share_post_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesActionLauncherEinsteinGptConsent",
        "user_preferences_action_launcher_einstein_gpt_consent",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesAssistiveActionsEnabledInActionLauncher",
        "user_preferences_assistive_actions_enabled_in_action_launcher",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesEnableAutoSubForFeeds",
        "user_preferences_enable_auto_sub_for_feeds",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableFileShareNotificationsForApi",
        "user_preferences_disable_file_share_notifications_for_api",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesEnableLwrLexPilot",
        "user_preferences_enable_lwr_lex_pilot",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowTitleToExternalUsers",
        "user_preferences_show_title_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowManagerToExternalUsers",
        "user_preferences_show_manager_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowEmailToExternalUsers",
        "user_preferences_show_email_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowWorkPhoneToExternalUsers",
        "user_preferences_show_work_phone_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowMobilePhoneToExternalUsers",
        "user_preferences_show_mobile_phone_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowFaxToExternalUsers",
        "user_preferences_show_fax_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowStreetAddressToExternalUsers",
        "user_preferences_show_street_address_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowCityToExternalUsers",
        "user_preferences_show_city_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowStateToExternalUsers",
        "user_preferences_show_state_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowPostalCodeToExternalUsers",
        "user_preferences_show_postal_code_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowCountryToExternalUsers",
        "user_preferences_show_country_to_external_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowProfilePicToGuestUsers",
        "user_preferences_show_profile_pic_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowTitleToGuestUsers",
        "user_preferences_show_title_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowCityToGuestUsers",
        "user_preferences_show_city_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowStateToGuestUsers",
        "user_preferences_show_state_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowPostalCodeToGuestUsers",
        "user_preferences_show_postal_code_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowCountryToGuestUsers",
        "user_preferences_show_country_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowForecastingChangeSignals",
        "user_preferences_show_forecasting_change_signals",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesLiveAgentMiawSetupDeflection",
        "user_preferences_live_agent_miaw_setup_deflection",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideS1BrowserUI",
        "user_preferences_hide_s_1_browser_ui",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDisableEndorsementEmail",
        "user_preferences_disable_endorsement_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesPathAssistantCollapsed",
        "user_preferences_path_assistant_collapsed",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesCacheDiagnostics",
        "user_preferences_cache_diagnostics",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowEmailToGuestUsers",
        "user_preferences_show_email_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowManagerToGuestUsers",
        "user_preferences_show_manager_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowWorkPhoneToGuestUsers",
        "user_preferences_show_work_phone_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowMobilePhoneToGuestUsers",
        "user_preferences_show_mobile_phone_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowFaxToGuestUsers",
        "user_preferences_show_fax_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowStreetAddressToGuestUsers",
        "user_preferences_show_street_address_to_guest_users",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesLightningExperiencePreferred",
        "user_preferences_lightning_experience_preferred",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesPreviewLightning",
        "user_preferences_preview_lightning",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideEndUserOnboardingAssistantModal",
        "user_preferences_hide_end_user_onboarding_assistant_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideLightningMigrationModal",
        "user_preferences_hide_lightning_migration_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideSfxWelcomeMat",
        "user_preferences_hide_sfx_welcome_mat",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideBiggerPhotoCallout",
        "user_preferences_hide_bigger_photo_callout",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesGlobalNavBarWTShown",
        "user_preferences_global_nav_bar_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesGlobalNavGridMenuWTShown",
        "user_preferences_global_nav_grid_menu_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesCreateLEXAppsWTShown",
        "user_preferences_create_lex_apps_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesFavoritesWTShown",
        "user_preferences_favorites_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesRecordHomeSectionCollapseWTShown",
        "user_preferences_record_home_section_collapse_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesRecordHomeReservedWTShown",
        "user_preferences_record_home_reserved_wt_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesFavoritesShowTopFavorites",
        "user_preferences_favorites_show_top_favorites",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesMyS1WelcomeSplashShown",
        "user_preferences_my_s_1_welcome_splash_shown",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesExcludeMailAppAttachments",
        "user_preferences_exclude_mail_app_attachments",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesSuppressTaskSFXReminders",
        "user_preferences_suppress_task_sfx_reminders",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesSuppressEventSFXReminders",
        "user_preferences_suppress_event_sfx_reminders",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesPreviewCustomTheme",
        "user_preferences_preview_custom_theme",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHasCelebrationBadge",
        "user_preferences_has_celebration_badge",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesUserDebugModePref",
        "user_preferences_user_debug_mode_pref",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesSRHOverrideActivities",
        "user_preferences_srh_override_activities",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesNewLightningReportRunPageEnabled",
        "user_preferences_new_lightning_report_run_page_enabled",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesReverseOpenActivitiesView",
        "user_preferences_reverse_open_activities_view",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesEmailSummarizationGptConsent",
        "user_preferences_email_summarization_gpt_consent",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowTerritoryTimeZoneShifts",
        "user_preferences_show_territory_time_zone_shifts",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHasSentWarningEmail",
        "user_preferences_has_sent_warning_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHasSentWarningEmail238",
        "user_preferences_has_sent_warning_email_238",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHasSentWarningEmail240",
        "user_preferences_has_sent_warning_email_240",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDismissPersonalSpaceLegalMessage",
        "user_preferences_dismiss_personal_space_legal_message",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesNativeEmailClient",
        "user_preferences_native_email_client",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesDismissReuseUpdateReminderModal",
        "user_preferences_dismiss_reuse_update_reminder_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesBRELookupTableWelcomeMat",
        "user_preferences_bre_lookup_table_welcome_mat",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideBrowseProductRedirectConfirmation",
        "user_preferences_hide_browse_product_redirect_confirmation",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideOnlineSalesAppTabVisibilityRequirementsModal",
        "user_preferences_hide_online_sales_app_tab_visibility_requirements_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesAIRelationshipResearchUserConsent",
        "user_preferences_ai_relationship_research_user_consent",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideOnlineSalesAppWelcomeMat",
        "user_preferences_hide_online_sales_app_welcome_mat",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideManagedEcaMobilePubModal",
        "user_preferences_hide_managed_eca_mobile_pub_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesGenAISummarizationUserConsent",
        "user_preferences_gen_ai_summarization_user_consent",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesHideFlowTypeChangeConfirmationModal",
        "user_preferences_hide_flow_type_change_confirmation_modal",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "UserPreferencesShowForecastingRoundedAmounts",
        "user_preferences_show_forecasting_rounded_amounts",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true),
    SObjectFieldDescriptor::new(
        "HasUserVerifiedPhone",
        "has_user_verified_phone",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "HasUserVerifiedEmail",
        "has_user_verified_email",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new("IsPartner", "is_partner", FieldType::Boolean, "xsd:boolean")
        .with_defaulted_on_create(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true),
    SObjectFieldDescriptor::new("ContactId", "contact_id", FieldType::Reference, "tns:ID")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["Contact"])
        .with_relationship_name("Contact"),
    SObjectFieldDescriptor::new("AccountId", "account_id", FieldType::Reference, "tns:ID")
        .with_nillable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(18)
        .with_byte_length(18)
        .with_reference_to(&["Account"])
        .with_relationship_name("Account"),
    SObjectFieldDescriptor::new(
        "CallCenterId",
        "call_center_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["CallCenter"]),
    SObjectFieldDescriptor::new("Extension", "extension", FieldType::Phone, "xsd:string")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_groupable(true)
        .with_length(40)
        .with_byte_length(120),
    SObjectFieldDescriptor::new(
        "PortalRole",
        "portal_role",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&["Executive", "Manager", "Worker", "PersonAccount"]),
    SObjectFieldDescriptor::new(
        "IsPortalEnabled",
        "is_portal_enabled",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "IsPortalSelfRegistered",
        "is_portal_self_registered",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "FederationIdentifier",
        "federation_identifier",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_id_lookup(true)
    .with_length(512)
    .with_byte_length(1536),
    SObjectFieldDescriptor::new("AboutMe", "about_me", FieldType::TextArea, "xsd:string")
        .with_extra_type_info("plaintextarea")
        .with_nillable(true)
        .with_createable(true)
        .with_updateable(true)
        .with_filterable(true)
        .with_sortable(true)
        .with_length(1000)
        .with_byte_length(3000),
    SObjectFieldDescriptor::new(
        "FullPhotoUrl",
        "full_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "SmallPhotoUrl",
        "small_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_extra_type_info("imageurl")
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "IsExtIndicatorVisible",
        "is_ext_indicator_visible",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "OutOfOfficeMessage",
        "out_of_office_message",
        FieldType::String,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120),
    SObjectFieldDescriptor::new(
        "MediumPhotoUrl",
        "medium_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_extra_type_info("imageurl")
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "DigestFrequency",
        "digest_frequency",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&["D", "W", "N"]),
    SObjectFieldDescriptor::new(
        "DefaultGroupNotificationFrequency",
        "default_group_notification_frequency",
        FieldType::Picklist,
        "xsd:string",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(40)
    .with_byte_length(120)
    .with_restricted_picklist(true)
    .with_picklist_values(&["P", "D", "W", "N"]),
    SObjectFieldDescriptor::new(
        "JigsawImportLimitOverride",
        "jigsaw_import_limit_override",
        FieldType::Int,
        "xsd:int",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_digits(9),
    SObjectFieldDescriptor::new(
        "IsPrmSuperUser",
        "is_prm_super_user",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_createable(true)
    .with_updateable(true)
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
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
    SObjectFieldDescriptor::new(
        "BannerPhotoUrl",
        "banner_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "SmallBannerPhotoUrl",
        "small_banner_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "MediumBannerPhotoUrl",
        "medium_banner_photo_url",
        FieldType::Url,
        "xsd:string",
    )
    .with_nillable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_length(1024)
    .with_byte_length(3072),
    SObjectFieldDescriptor::new(
        "IsProfilePhotoActive",
        "is_profile_photo_active",
        FieldType::Boolean,
        "xsd:boolean",
    )
    .with_defaulted_on_create(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true),
    SObjectFieldDescriptor::new(
        "IndividualId",
        "individual_id",
        FieldType::Reference,
        "tns:ID",
    )
    .with_nillable(true)
    .with_createable(true)
    .with_updateable(true)
    .with_filterable(true)
    .with_sortable(true)
    .with_groupable(true)
    .with_length(18)
    .with_byte_length(18)
    .with_reference_to(&["Individual"])
    .with_relationship_name("Individual"),
];

/// The named child relationships, ordered by relationship name.
static CHILD_RELATIONSHIPS: [ChildRelationship; 164] = [
    ChildRelationship::new(
        "AcceptedEventRelations",
        "AcceptedEventRelation",
        "RelationId",
    ),
    ChildRelationship::new(
        "AccountCleanInfoReviewers",
        "AccountCleanInfo",
        "LastStatusChangedById",
    ),
    ChildRelationship::new("AccountTeams", "AccountTeamMember", "UserId"),
    ChildRelationship::new(
        "ActionableListAssignments",
        "ActionableListAssignment",
        "AssigneeId",
    ),
    ChildRelationship::new(
        "ActionableListDtastClmnUsrs",
        "ActionableListDtastClmnUsr",
        "UserId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "AdvAcctForecastFactAdjustments",
        "AdvAcctForecastFactAdj",
        "AdjustedById",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "AnalysisConfigurations",
        "AnalysisConfiguration",
        "FolderId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("AnalysisSetups", "AnalysisSetup", "FolderId").with_cascade_delete(true),
    ChildRelationship::new("ApplicationForms", "ApplicationForm", "SubmittedById"),
    ChildRelationship::new(
        "ApprovalSubmissionDetails",
        "ApprovalSubmissionDetail",
        "ActionPerformedById",
    ),
    ChildRelationship::new(
        "ApprovalSubmissions",
        "ApprovalSubmission",
        "RelatedRecordId",
    ),
    ChildRelationship::new("ApprovalWorkItems", "ApprovalWorkItem", "RelatedRecordId"),
    ChildRelationship::new("AssessmentTaskAssignedTo", "AssessmentTask", "AssignedToId"),
    ChildRelationship::new("AssignedUsers", "ServiceRequest", "AssignedUserId"),
    ChildRelationship::new("AssignedWorkItems", "ApprovalWorkItem", "AssignedToId"),
    ChildRelationship::new("Assignees", "ActionableList", "AssigneeId"),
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
    ChildRelationship::new("AuthorNotes", "AuthorNote", "AuthorId").with_restricted_delete(true),
    ChildRelationship::new(
        "AuthorizationFormConsents",
        "AuthorizationFormConsent",
        "ConsentGiverId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "AutomaticAssignees",
        "ActionableList",
        "AutomaticAssigneeId",
    ),
    ChildRelationship::new("Awards", "Award", "UserId").with_restricted_delete(true),
    ChildRelationship::new("Badges", "WorkBadge", "RecipientId").with_restricted_delete(true),
    ChildRelationship::new("BenefitUser", "Benefit", "BenefitManagerId")
        .with_restricted_delete(true),
    ChildRelationship::new("BusinessLicenses", "BusinessLicense", "UserId")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "CDetectedIssueMitigationAuthor",
        "ClinicalDetectedIssueDetail",
        "MitigationAuthorId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "CPPParticipant",
        "CaseProceedingParticipant",
        "ParticipantId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("CarePerfPersonEntities", "CarePerformer", "PersonId")
        .with_restricted_delete(true),
    ChildRelationship::new("CareRequestReviewers", "CareRequestReviewer", "ReviewerId")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "CareTaskDetailDetailRecord",
        "CareTaskDetail",
        "DetailRecordId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("CareTaskOwnedBy", "CareTask", "OwnedById").with_restricted_delete(true),
    ChildRelationship::new("CareTaskRequestedBy", "CareTask", "RequestedById")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "Care_Benefit_Verify_Requests",
        "CareBenefitVerifyRequest",
        "RequestedById",
    ),
    ChildRelationship::new(
        "Care_Benefit_Verify_Requests_User",
        "CareBenefitVerifyRequest",
        "AssignedToId",
    ),
    ChildRelationship::new("Carts", "WebCart", "AccountId"),
    ChildRelationship::new(
        "ChgAdvsryBoardManagers",
        "ChgAdvsryBoardDef",
        "ChgAdvsryBoardManagerId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("ClaimTeamMembers", "ClaimTeamMember", "UserId")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "ClinicalDetectedIssue_Identifiers",
        "ClinicalDetectedIssue",
        "IdentifiedById",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "CollaborationLockedWebCarts",
        "WebCart",
        "CollaborationLockedById",
    ),
    ChildRelationship::new("CombinedAttachments", "CombinedAttachment", "ParentId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "CommSubscriptionConsents",
        "CommSubscriptionConsent",
        "ConsentGiverId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("ConsentedUser", "VideoCall", "ConsentedUserId"),
    ChildRelationship::new(
        "ContactCleanInfoReviewers",
        "ContactCleanInfo",
        "LastStatusChangedById",
    ),
    ChildRelationship::new("ContactRequests", "ContactRequest", "WhoId"),
    ChildRelationship::new("ContactorUser", "SustainabilityStakeholder", "ContactId")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "ContentDocumentLinks",
        "ContentDocumentLink",
        "LinkedEntityId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("Contexts", "VoiceChnlInteractionEvent", "ContextId"),
    ChildRelationship::new("ContractsSigned", "Contract", "CompanySignedId"),
    ChildRelationship::new("ConversationEntries", "ConversationEntry", "ActorId"),
    ChildRelationship::new(
        "ConversationParticipants",
        "ConversationParticipant",
        "ParticipantEntityId",
    ),
    ChildRelationship::new(
        "DSumAuthenticatorDomain",
        "DiagnosticSummary",
        "AuthenticatorId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("DataflowRequested", "DataflowRequest", "RequestorId"),
    ChildRelationship::new(
        "DeclinedEventRelations",
        "DeclinedEventRelation",
        "RelationId",
    ),
    ChildRelationship::new("DelegatedUsers", "User", "DelegatedApproverId"),
    ChildRelationship::new("DeliveredToShipments", "Shipment", "DeliveredToId"),
    ChildRelationship::new(
        "DevelopmentApprovedWorkItems",
        "WorkItem",
        "DevelopmentApprovedById",
    ),
    ChildRelationship::new("DevopsActivityLogs", "DevopsActivityLog", "PerformedById"),
    ChildRelationship::new(
        "DigitalVerificationDesignatedVerifier",
        "DigitalVerification",
        "DesignatedVerifierId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "DigitalVerificationVerifiedBy",
        "DigitalVerification",
        "VerifiedById",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "DocumentChecklistItemUploadedBy",
        "DocumentChecklistItem",
        "UploadedById",
    ),
    ChildRelationship::new(
        "DocumentChecklistItemValidatedBy",
        "DocumentChecklistItem",
        "ValidatedById",
    ),
    ChildRelationship::new("DocumentChecklistWho", "DocumentChecklistItem", "WhoId"),
    ChildRelationship::new("DocumentRecipients", "DocumentRecipient", "RecipientId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "EmailMessageRelations",
        "EmailMessageRelation",
        "RelationId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "EntityCreators",
        "NetworkActivityAudit",
        "EntityCreatedById",
    ),
    ChildRelationship::new("EsignUser", "UserEsignVendorIdentifier", "UserId")
        .with_cascade_delete(true),
    ChildRelationship::new("EventRelations", "EventRelation", "RelationId")
        .with_cascade_delete(true),
    ChildRelationship::new("ExternalDataUserAuths", "ExternalDataUserAuth", "UserId"),
    ChildRelationship::new("FeedSubscriptions", "EntitySubscription", "SubscriberId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "FeedSubscriptionsForEntity",
        "EntitySubscription",
        "ParentId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("Feeds", "UserFeed", "ParentId").with_cascade_delete(true),
    ChildRelationship::new("FileDeletedBy", "AuditTrailFileExport", "FileDeletedById"),
    ChildRelationship::new(
        "FirstReviewerCareRequests",
        "CareRequest",
        "FirstReviewerId",
    ),
    ChildRelationship::new(
        "FlowOrchestrationWorkItems",
        "FlowOrchestrationWorkItem",
        "RelatedRecordId",
    ),
    ChildRelationship::new("GivenThanks", "WorkThanks", "GiverId").with_restricted_delete(true),
    ChildRelationship::new(
        "GroupMembershipRequests",
        "CollaborationGroupMemberRequest",
        "RequesterId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("GroupMemberships", "CollaborationGroupMember", "MemberId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "HealthcarePractitionerFacilities",
        "HealthcarePractitionerFacility",
        "TerminationRequestedById",
    ),
    ChildRelationship::new(
        "HealthcareProvidersUser",
        "HealthcareProvider",
        "RelatedUserId",
    ),
    ChildRelationship::new("Histories", "UserHistory", "UserId").with_cascade_delete(true),
    ChildRelationship::new("Host", "VideoCall", "HostId"),
    ChildRelationship::new("Incidents_AssignedUser", "Incident", "AssignedUserId"),
    ChildRelationship::new("Incidents_ReportedBy", "Incident", "ReportedById"),
    ChildRelationship::new(
        "InfoAuthRequestConsenters",
        "InfoAuthorizationRequest",
        "ConsenterId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "InfoAuthRequestPertainsTo",
        "InfoAuthorizationRequest",
        "PertainsToId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "InfoAuthRequestRequesters",
        "InfoAuthorizationRequest",
        "RequesterId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "InitiatedCartActivityLogs",
        "WebCartActivityLog",
        "InitiatedById",
    ),
    ChildRelationship::new("InstalledMobileApps", "InstalledMobileApp", "UserId")
        .with_cascade_delete(true),
    ChildRelationship::new("InsuranceContracts", "InsuranceContract", "UnderwriterId"),
    ChildRelationship::new(
        "InsurancePolicyTeamMembers",
        "InsurancePolicyTeamMember",
        "UserId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "IntegrationProviderDcsnRqmts",
        "IntegrationProviderDcsnRqmt",
        "RunAsUserId",
    ),
    ChildRelationship::new(
        "InternalAttendees",
        "EngagementAttendee",
        "InternalAttendeeId",
    ),
    ChildRelationship::new(
        "LeadCleanInfoReviewers",
        "LeadCleanInfo",
        "LastStatusChangedById",
    ),
    ChildRelationship::new("ListEmails", "ListEmail", "RelatedToId"),
    ChildRelationship::new(
        "LiveChatTranscriptEvents",
        "LiveChatTranscriptEvent",
        "AgentId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("LiveChatTranscripts", "LiveAgentSession", "AgentId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "MReconciliation_Users",
        "MedicationReconciliation",
        "ConductedById",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("ManagedUsers", "User", "ManagerId"),
    ChildRelationship::new(
        "MedTherapyReview_Surrogates",
        "MedicationTherapyReview",
        "SurrogateDecisionMakerId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "MedTherapyReview_Users",
        "MedicationTherapyReview",
        "ConductedById",
    )
    .with_restricted_delete(true),
    ChildRelationship::new(
        "MedicalDirectorCareRequests",
        "CareRequest",
        "MedicalDirectorId",
    ),
    ChildRelationship::new(
        "MedicationDispense_SubstitutedBy",
        "MedicationDispense",
        "SubstitutedById",
    ),
    ChildRelationship::new(
        "MessagingEndUsers",
        "MessagingEndUser",
        "AuthenticatedEndUserId",
    ),
    ChildRelationship::new("NetworkMemberUsers", "NetworkMember", "MemberId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "NetworkUserHistoryRecentToUser",
        "NetworkUserHistoryRecent",
        "NetworkUserId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "OffersRespondedByUser",
        "SfdcPartnerSbscrOffer",
        "RespondingUserId",
    ),
    ChildRelationship::new(
        "OmniInteractionAccessConfigs",
        "OmniInteractionAccessConfig",
        "SetupOwnerId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("Omni_DataPacks", "OmniDataPack", "MultiPackUpdatedById"),
    ChildRelationship::new(
        "OriginalDenialMedicalDirectorCareRequests",
        "CareRequest",
        "OriginalDenialMedicalDirectorId",
    ),
    ChildRelationship::new(
        "OutgoingEmailRelations",
        "OutgoingEmailRelation",
        "RelationId",
    ),
    ChildRelationship::new("OwnedContentDocuments", "OwnedContentDocument", "OwnerId")
        .with_cascade_delete(true),
    ChildRelationship::new("ParentEntities", "NetworkActivityAudit", "ParentEntityId"),
    ChildRelationship::new("ParentId", "DelegatedAccount", "ManagedById").with_cascade_delete(true),
    ChildRelationship::new(
        "PermissionSetAssignments",
        "PermissionSetAssignment",
        "AssigneeId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "PermissionSetLicenseAssignments",
        "PermissionSetLicenseAssign",
        "AssigneeId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("PersonEducations", "PersonEducation", "UserId")
        .with_restricted_delete(true),
    ChildRelationship::new("PersonRecord", "UserEmailPreferredPerson", "PersonRecordId")
        .with_cascade_delete(true),
    ChildRelationship::new("PrivacyHoldReferences", "PrivacyHold", "ReferenceRecordId")
        .with_cascade_delete(true),
    ChildRelationship::new("Problems", "Problem", "ResolvedById"),
    ChildRelationship::new("Problems_AssignedUser", "Problem", "AssignedUserId"),
    ChildRelationship::new("Problems_ReportedBy", "Problem", "ReportedById"),
    ChildRelationship::new(
        "ProductFulfillmentLocations",
        "ProductFulfillmentLocation",
        "UserId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "ReceivedByProductTransfers",
        "ProductTransfer",
        "ReceivedById",
    ),
    ChildRelationship::new(
        "RecordActionHistories",
        "RecordActionHistory",
        "ParentRecordId",
    ),
    ChildRelationship::new("RecordActions", "RecordAction", "RecordId").with_cascade_delete(true),
    ChildRelationship::new("RecordAlertParent", "RecordAlert", "ParentId")
        .with_restricted_delete(true),
    ChildRelationship::new("RecordAlertWhat", "RecordAlert", "WhatId").with_restricted_delete(true),
    ChildRelationship::new("RelatedPersons", "VideoCallParticipant", "RelatedPersonId"),
    ChildRelationship::new("ReopenedByUsers", "CareRequestExtension", "ReopenedById"),
    ChildRelationship::new("ReportedByUsers", "ServiceRequest", "ReportedById")
        .with_restricted_delete(true),
    ChildRelationship::new("ReviewedWorkItems", "ApprovalWorkItem", "ReviewedById"),
    ChildRelationship::new("ServiceResources", "ServiceResource", "RelatedRecordId")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "SessionPermSetActivations",
        "SessionPermSetActivation",
        "UserId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "SharedCartCollaborators",
        "WebCartCollaborator",
        "SharedById",
    ),
    ChildRelationship::new("Shares", "UserShare", "UserId").with_cascade_delete(true),
    ChildRelationship::new("Sources", "VoiceChnlInteractionEvent", "SourceId")
        .with_cascade_delete(true),
    ChildRelationship::new("SurveyInvitations", "SurveyInvitation", "ParticipantId")
        .with_cascade_delete(true),
    ChildRelationship::new("SurveySubjectEntities", "SurveySubject", "SubjectId"),
    ChildRelationship::new("SwarmMembers", "SwarmMember", "RelatedRecordId")
        .with_cascade_delete(true),
    ChildRelationship::new("Swarms", "Swarm", "RelatedRecordId").with_cascade_delete(true),
    ChildRelationship::new(
        "TCCommunicatorReference",
        "TrackedCommunication",
        "CommunicatorReferenceId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new(
        "TCRequesterReference",
        "TrackedCommunication",
        "RequesterReferenceId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("TCSubject", "TrackedCommunication", "SubjectId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "UndecidedEventRelations",
        "UndecidedEventRelation",
        "RelationId",
    ),
    ChildRelationship::new("UserAccountTeams", "UserAccountTeamMember", "UserId")
        .with_cascade_delete(true),
    ChildRelationship::new("UserCareProgramEnrollees", "CareProgramEnrollee", "UserId"),
    ChildRelationship::new(
        "UserCareProgramTeamMembers",
        "CareProgramTeamMember",
        "UserId",
    )
    .with_restricted_delete(true),
    ChildRelationship::new("UserEntityAccessRights", "UserEntityAccess", "UserId"),
    ChildRelationship::new("UserFieldAccessRights", "UserFieldAccess", "UserId"),
    ChildRelationship::new("UserLogins", "UserLogin", "UserId"),
    ChildRelationship::new("UserPreferences", "UserPreference", "UserId").with_cascade_delete(true),
    ChildRelationship::new("UserProfileSkillChildren", "ProfileSkillUser", "UserId")
        .with_cascade_delete(true),
    ChildRelationship::new(
        "UserProfileSkillUserEndorsements",
        "ProfileSkillEndorsement",
        "UserId",
    )
    .with_cascade_delete(true),
    ChildRelationship::new("UserSites", "Site", "AdminId"),
    ChildRelationship::new("UserSurveyInvitations", "SurveyInvitation", "UserId")
        .with_cascade_delete(true),
    ChildRelationship::new("Users", "Employee2", "UserId"),
    ChildRelationship::new("VerifiedDocuments", "IdentityDocument", "VerifiedById")
        .with_restricted_delete(true),
    ChildRelationship::new(
        "VerifiedPersonDisabilities",
        "PersonDisability",
        "VerifyingUserId",
    ),
    ChildRelationship::new("VisitUser", "Visit", "UserId"),
    ChildRelationship::new("Visitors", "Visitor", "AssigneeId").with_cascade_delete(true),
    ChildRelationship::new("VoiceCalls", "VoiceCall", "UserId"),
    ChildRelationship::new("VoiceVendorLines", "VoiceVendorLine", "UserId"),
    ChildRelationship::new(
        "WebCartCollaborations",
        "WebCartCollaborator",
        "CollaboratorId",
    ),
    ChildRelationship::new("WorkItems", "WorkItem", "AssignedToId"),
];

/// The typed references of [`User`]: one zero-sized type per reference field whose one target is an object of this crate, behind that object's feature.
pub mod references {
    /// `ManagerId` to `User`, followed in SOQL as `Manager`.
    #[cfg(feature = "sobject-user")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Manager;

    #[cfg(feature = "sobject-user")]
    impl super::super::Reference for Manager {
        type From = super::User;
        type To = super::super::user::User;
        const FIELD: super::UserField = super::UserField::ManagerId;
        const RELATIONSHIP_NAME: &'static str = "Manager";
    }

    /// `CreatedById` to `User`, followed in SOQL as `CreatedBy`.
    #[cfg(feature = "sobject-user")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct CreatedBy;

    #[cfg(feature = "sobject-user")]
    impl super::super::Reference for CreatedBy {
        type From = super::User;
        type To = super::super::user::User;
        const FIELD: super::UserField = super::UserField::CreatedById;
        const RELATIONSHIP_NAME: &'static str = "CreatedBy";
    }

    /// `LastModifiedById` to `User`, followed in SOQL as `LastModifiedBy`.
    #[cfg(feature = "sobject-user")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct LastModifiedBy;

    #[cfg(feature = "sobject-user")]
    impl super::super::Reference for LastModifiedBy {
        type From = super::User;
        type To = super::super::user::User;
        const FIELD: super::UserField = super::UserField::LastModifiedById;
        const RELATIONSHIP_NAME: &'static str = "LastModifiedBy";
    }
}

/// The typed child relationships of [`User`]: one zero-sized type per named child relationship whose child is an object of this crate, behind the child's feature.
pub mod children {
    /// The `User` records of a `User`, as the child subquery `DelegatedUsers` reads them.
    #[cfg(feature = "sobject-user")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DelegatedUsers;

    #[cfg(feature = "sobject-user")]
    impl super::super::Children for DelegatedUsers {
        type Parent = super::User;
        type Child = super::super::user::User;
        const RELATIONSHIP_NAME: &'static str = "DelegatedUsers";
        const FIELD: super::super::user::UserField =
            super::super::user::UserField::DelegatedApproverId;
    }

    /// The `User` records of a `User`, as the child subquery `ManagedUsers` reads them.
    #[cfg(feature = "sobject-user")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ManagedUsers;

    #[cfg(feature = "sobject-user")]
    impl super::super::Children for ManagedUsers {
        type Parent = super::User;
        type Child = super::super::user::User;
        const RELATIONSHIP_NAME: &'static str = "ManagedUsers";
        const FIELD: super::super::user::UserField = super::super::user::UserField::ManagerId;
    }

    /// The `PermissionSetAssignment` records of a `User`, as the child subquery `PermissionSetAssignments` reads them.
    #[cfg(all(
        feature = "sobject-user",
        feature = "sobject-permission-set-assignment"
    ))]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct PermissionSetAssignments;

    #[cfg(all(
        feature = "sobject-user",
        feature = "sobject-permission-set-assignment"
    ))]
    impl super::super::Children for PermissionSetAssignments {
        type Parent = super::User;
        type Child = super::super::permission_set_assignment::PermissionSetAssignment;
        const RELATIONSHIP_NAME: &'static str = "PermissionSetAssignments";
        const FIELD: super::super::permission_set_assignment::PermissionSetAssignmentField =
            super::super::permission_set_assignment::PermissionSetAssignmentField::AssigneeId;
    }
}
