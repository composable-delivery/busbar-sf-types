//! The typed value an org returns for each built component, compared with the typed value
//! that was sent.
//!
//! The retrieved documents are the `retrieved/<version>` directories of the fixtures checkout
//! of `busbar-sf-types`, read for API versions 66.0, 67.0 and 68.0. Each is read with
//! `XmlSerializable::from_metadata_xml` and compared with the `built_*` value of this crate
//! after the differences the org made are applied to that value in Rust. Each test states those
//! differences, so an element the org adds, drops or changes that is not stated fails the test.
//!
//! The location of a document inside a version directory is the path of the last file of the
//! component in `components()`.

use std::borrow::Borrow;
use std::fmt::Debug;
use std::path::PathBuf;
use std::sync::LazyLock;

use busbar_sf_types::common::{ActionOverride, ActionOverrideType, FormFactor, ReportSummaryType};
use busbar_sf_types::component::MetadataType;
use busbar_sf_types::metadata::apex::{ApexCodeUnitStatus, ApexTestSuite, ApexTrigger};
use busbar_sf_types::metadata::automation::Workflow;
use busbar_sf_types::metadata::custommetadata::CustomMetadata;
use busbar_sf_types::metadata::integration::{ConnectedApp, ConnectedAppOauthPolicy};
use busbar_sf_types::metadata::objects::{
    CustomObject, FieldManageability, SearchLayouts, SetupObjectVisibility, SharingModel,
};
use busbar_sf_types::metadata::reports::{Report, ReportFolder, ReportParam};
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::xsi_value::XsiValue;
use fixture_components::apex::{built_suite, built_trigger, SUITE_MEMBER, TRIGGER_MEMBER};
use fixture_components::connected_app::{built_connected_app, APP_MEMBER};
use fixture_components::custom_metadata::{
    built_empty_record, built_filled_record, EMPTY_MEMBER, FILLED_MEMBER,
};
use fixture_components::objects::{
    built_record_object, built_value_type, DAY_FIELD, DECIMAL_FIELD, DUE_FIELD, EMAIL_FIELD,
    FLAG_FIELD, MOMENT_FIELD, PHONE_FIELD, RECORD_OBJECT_MEMBER, URL_FIELD, VALUE_TYPE_MEMBER,
    WHOLE_FIELD, WORDS_FIELD,
};
use fixture_components::reports::{
    built_joined_report, built_report_folder, built_summary_report, FOLDER_MEMBER, JOINED_MEMBER,
    SUMMARY_MEMBER,
};
use fixture_components::workflow::{built_workflow, WORKFLOW_MEMBER};
use fixture_components::{components, Component};

/// The API versions the components were retrieved at.
const VERSIONS: [&str; 3] = ["66.0", "67.0", "68.0"];

/// The consumer key the org generated for `Built_App`. A consumer key is public, and every
/// retrieved version returns the same one.
const CONSUMER_KEY: &str =
    "3MVG9jnfMRddeUxTU6xdO9lk_9idOsKr2FAIjNKDAt5TyDUNTNYvZvjjdaNLu0.UIYB4U8dukTsx.Bvh8fTVO";

/// The components, built once.
static COMPONENTS: LazyLock<Vec<Component>> =
    LazyLock::new(|| components().expect("the components build"));

/// Returns the directory that holds the retrieved documents of `version`.
///
/// # Panics
///
/// Panics when the fixtures checkout is absent, so that a missing checkout fails the tests
/// rather than skipping them.
fn retrieved_directory(version: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/tests/fixtures/retrieved")
        .join(version);
    assert!(
        directory.is_dir(),
        "the retrieved documents of {version} are not at {}; the fixtures checkout of \
         crates/sf-types/tests/fixtures is absent or not initialised (run \
         `git submodule update --init crates/sf-types/tests/fixtures`)",
        directory.display()
    );
    directory
}

/// Returns the document the org returned for the component `member` that the manifest lists as
/// `manifest_type`, retrieved at `version` and read as `T`.
fn returned<T: XmlSerializable>(version: &str, manifest_type: &str, member: &str) -> T {
    let component = COMPONENTS
        .iter()
        .find(|component| {
            component.manifest_type() == manifest_type && component.member() == member
        })
        .unwrap_or_else(|| panic!("no component {member} of type {manifest_type}"));
    let document = component
        .files()
        .last()
        .unwrap_or_else(|| panic!("the component {member} has no file"));
    let path = retrieved_directory(version).join(document.path());
    let xml = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is not read: {error}", path.display()));
    T::from_metadata_xml(&xml).unwrap_or_else(|error| {
        panic!(
            "{} does not read as the typed value: {error}",
            path.display()
        )
    })
}

/// Asserts that the document of `member`, listed in the manifest as `manifest_type`, is
/// returned at each of [`VERSIONS`] as `expected_at` gives for that version, and returns the
/// value read at each version.
///
/// `manifest_type` is the type the manifest lists the component as, which is not
/// `T::METADATA_TYPE_NAME` for a folder: a report folder is listed as `Report`.
fn assert_returned_listed_as<T, E>(
    manifest_type: &str,
    member: &str,
    expected_at: impl Fn(&str) -> E,
) -> Vec<(&'static str, T)>
where
    T: XmlSerializable + PartialEq + Debug,
    E: Borrow<T>,
{
    VERSIONS
        .into_iter()
        .map(|version| {
            let read: T = returned(version, manifest_type, member);
            assert_eq!(&read, expected_at(version).borrow(), "{version}: {member}");
            (version, read)
        })
        .collect()
}

/// Asserts that the document of `member`, listed in the manifest as the type `T`, is returned
/// at each of [`VERSIONS`] as `expected`.
fn assert_returned_as<T>(member: &str, expected: &T) -> Vec<(&'static str, T)>
where
    T: MetadataType + XmlSerializable + PartialEq + Debug,
{
    assert_returned_listed_as(T::METADATA_TYPE_NAME, member, |_| expected)
}

/// Returns the report parameters named by `pairs`, each a name and a value.
fn params(pairs: &[(&str, &str)]) -> Vec<ReportParam> {
    pairs
        .iter()
        .map(|(name, value)| ReportParam {
            name: (*name).to_owned(),
            value: (*value).to_owned(),
        })
        .collect()
}

/// The actions the org returns an override of for every custom object, in its order.
const OVERRIDDEN_ACTIONS: [&str; 10] = [
    "Accept",
    "CancelEdit",
    "Clone",
    "Delete",
    "Edit",
    "List",
    "New",
    "SaveEdit",
    "Tab",
    "View",
];

/// The form factors the org returns an override for, for each of [`OVERRIDDEN_ACTIONS`]: none,
/// `Large` and `Small`.
const OVERRIDDEN_FORM_FACTORS: [Option<FormFactor>; 3] =
    [None, Some(FormFactor::Large), Some(FormFactor::Small)];

/// Returns the action overrides the org returns: for each of [`OVERRIDDEN_ACTIONS`], an
/// override of type `Default` for each of [`OVERRIDDEN_FORM_FACTORS`]. For the action that
/// `sent` overrides, `sent` comes first and replaces the default of its form factor.
fn returned_action_overrides(sent: &ActionOverride) -> Vec<ActionOverride> {
    let mut overrides = Vec::new();
    for action in OVERRIDDEN_ACTIONS {
        let sent_here = sent.action_name.as_deref() == Some(action);
        if sent_here {
            overrides.push(sent.clone());
        }
        for form_factor in OVERRIDDEN_FORM_FACTORS {
            if sent_here && form_factor == sent.form_factor {
                continue;
            }
            overrides.push(ActionOverride {
                action_name: Some(action.to_owned()),
                form_factor,
                r#type: Some(ActionOverrideType::Default),
                ..ActionOverride::default()
            });
        }
    }
    overrides
}

/// Returns `sent`, the custom object `Built_Record__c`, with the differences of the org.
fn returned_record_object(sent: &CustomObject) -> CustomObject {
    let sent_override = sent
        .action_overrides
        .first()
        .expect("the object sends one action override");
    let mut object = sent.clone();
    object.action_overrides = returned_action_overrides(sent_override);
    object.allow_in_chatter_groups = Some(false);
    object.compact_layout_assignment = Some("SYSTEM".to_owned());
    object.enable_activities = Some(false);
    object.enable_bulk_api = Some(true);
    object.enable_feeds = Some(false);
    object.enable_history = Some(false);
    object.enable_licensing = Some(false);
    object.enable_reports = Some(false);
    object.enable_search = Some(false);
    object.enable_sharing = Some(true);
    object.enable_streaming_api = Some(true);
    object.external_sharing_model = Some(SharingModel::Private);
    for field in &mut object.fields {
        field.required = Some(false);
        field.track_trending = Some(false);
        if field.full_name.as_deref() != Some(DUE_FIELD) {
            field.external_id = Some(false);
            field.unique = Some(false);
        }
    }
    object
        .name_field
        .as_mut()
        .expect("the object sends a name field")
        .full_name = None;
    object.search_layouts = Some(SearchLayouts::default());
    object.visibility = Some(SetupObjectVisibility::Public);
    object
}

/// `Built_Record__c` is returned with its sent action override kept and every default of the
/// org added.
#[test]
fn custom_object_gains_the_defaults_of_the_org() {
    let sent = built_record_object();
    let expected = returned_record_object(&sent);
    for (version, read) in assert_returned_as(RECORD_OBJECT_MEMBER, &expected) {
        let new_large = read
            .action_overrides
            .iter()
            .find(|candidate| candidate.content.is_some())
            .unwrap_or_else(|| panic!("{version}: no override with content"));
        assert_eq!(
            new_large.r#type,
            Some(ActionOverrideType::LightningComponent),
            "{version}"
        );
    }
}

/// The fields of `Built_Value__mdt` that the org returns with `required` false: every field
/// but the checkbox and the long text area.
const MDT_REQUIRED_FALSE: [&str; 8] = [
    DAY_FIELD,
    DECIMAL_FIELD,
    EMAIL_FIELD,
    MOMENT_FIELD,
    PHONE_FIELD,
    URL_FIELD,
    WHOLE_FIELD,
    WORDS_FIELD,
];

/// The fields of `Built_Value__mdt` that the org returns with `externalId` and `unique` false.
const MDT_EXTERNAL_ID_AND_UNIQUE_FALSE: [&str; 4] =
    [DECIMAL_FIELD, EMAIL_FIELD, WHOLE_FIELD, WORDS_FIELD];

/// Returns `sent`, the custom metadata type `Built_Value__mdt`, with the differences of the org.
fn returned_value_type(sent: &CustomObject) -> CustomObject {
    let mut object = sent.clone();
    object.fields.sort_by(|a, b| a.full_name.cmp(&b.full_name));
    for field in &mut object.fields {
        let name = field.full_name.as_deref().expect("a field has a name");
        field.field_manageability = Some(FieldManageability::DeveloperControlled);
        if MDT_REQUIRED_FALSE.contains(&name) {
            field.required = Some(false);
        }
        if MDT_EXTERNAL_ID_AND_UNIQUE_FALSE.contains(&name) {
            field.external_id = Some(false);
            field.unique = Some(false);
        }
    }
    object.visibility = Some(SetupObjectVisibility::Public);
    object
}

/// `Built_Value__mdt` is returned with its fields sorted by name and the defaults of the org.
#[test]
fn metadata_type_is_sorted_and_gains_defaults() {
    let expected = returned_value_type(&built_value_type());
    assert_returned_as(VALUE_TYPE_MEMBER, &expected);
}

/// Returns `sent`, a custom metadata record, with its values in the order of their field
/// names, which is how the org returns them.
fn with_values_sorted_by_field(sent: &CustomMetadata) -> CustomMetadata {
    let mut record = sent.clone();
    record.values.sort_by(|a, b| a.field.cmp(&b.field));
    record
}

/// `Built_Value.Filled` is returned sorted, with the `xsd:int` 42 as the `xsd:double` 42.0.
#[test]
fn filled_record_returns_the_int_as_a_double() {
    let mut expected = with_values_sorted_by_field(&built_filled_record());
    for value in expected
        .values
        .iter_mut()
        .filter(|v| v.field == WHOLE_FIELD)
    {
        value.value = Some(XsiValue::double(42.0));
    }
    for (version, read) in assert_returned_as(FILLED_MEMBER, &expected) {
        let whole = read
            .values
            .iter()
            .find(|value| value.field == WHOLE_FIELD)
            .and_then(|value| value.value.as_ref());
        assert_eq!(whole, Some(&XsiValue::double(42.0)), "{version}");
    }
}

/// `Built_Value.Empty` is returned sorted, with its nil values still nil.
#[test]
fn empty_record_is_sorted_and_stays_nil() {
    let expected = with_values_sorted_by_field(&built_empty_record());
    for (version, read) in assert_returned_as(EMPTY_MEMBER, &expected) {
        for value in &read.values {
            let value_read = value.value.as_ref().expect("a value is returned");
            if value.field == FLAG_FIELD {
                assert_eq!(value_read.as_bool(), Some(false), "{version}");
            } else {
                assert!(value_read.is_nil(), "{version}: {}", value.field);
            }
        }
    }
}

/// The workflow is returned as sent, with `reevaluateOnChange` false on the field update.
#[test]
fn workflow_gains_reevaluate_on_change() {
    let mut expected = built_workflow();
    for update in &mut expected.field_updates {
        update.reevaluate_on_change = Some(false);
    }
    assert_returned_as::<Workflow>(WORKFLOW_MEMBER, &expected);
}

/// The test suite is returned as sent.
#[test]
fn test_suite_is_returned_as_sent() {
    assert_returned_as::<ApexTestSuite>(SUITE_MEMBER, &built_suite());
}

/// The trigger is returned as sent, `Inactive`.
#[test]
fn trigger_is_returned_inactive() {
    let expected = built_trigger().expect("the trigger builds");
    for (version, read) in assert_returned_as::<ApexTrigger>(TRIGGER_MEMBER, &expected) {
        assert_eq!(read.status, ApexCodeUnitStatus::Inactive, "{version}");
    }
}

/// The report folder is returned without its `accessType`.
#[test]
fn report_folder_loses_its_access_type() {
    let expected = ReportFolder {
        access_type: None,
        ..built_report_folder()
    };
    assert_returned_listed_as::<ReportFolder, _>(Report::METADATA_TYPE_NAME, FOLDER_MEMBER, |_| {
        &expected
    });
}

/// The summary report is returned with the org's parameters and totals, aggregates kept.
#[test]
fn summary_report_gains_parameters_and_totals() {
    let mut expected = built_summary_report();
    expected.params = params(&[("terr", "all"), ("co", "1")]);
    expected.show_grand_total = Some(true);
    expected.show_sub_totals = Some(true);
    for (version, read) in assert_returned_as(SUMMARY_MEMBER, &expected) {
        assert_eq!(
            read.columns[1].aggregate_types,
            [
                ReportSummaryType::Sum,
                ReportSummaryType::Average,
                ReportSummaryType::Maximum,
                ReportSummaryType::Minimum,
            ],
            "{version}: the aggregates of the employee count"
        );
    }
}

/// The joined report is returned with the org's parameters and totals; block ids are kept.
#[test]
fn joined_report_gains_parameters_and_totals() {
    let block_parameters = [
        params(&[
            ("role_territory", "role"),
            ("terr", "all"),
            ("open", "all"),
            ("probability", ">0"),
            ("co", "1"),
        ]),
        params(&[("units", "m"), ("co", "1")]),
    ];
    let mut expected = built_joined_report();
    for (block, block_params) in expected.block.iter_mut().zip(block_parameters) {
        block.params = block_params;
        block.show_details = None;
        block.show_grand_total = Some(true);
        block.show_sub_totals = Some(true);
    }
    expected.params = params(&[("lsk", "1")]);
    expected.show_details = Some(false);
    for (version, read) in assert_returned_as::<Report>(JOINED_MEMBER, &expected) {
        let block_info = read
            .block_info
            .as_ref()
            .expect("the joined report has block info");
        assert!(
            block_info.block_id.is_nil(),
            "{version}: the report's own block id is nil"
        );
        let ids: Vec<Option<&str>> = read
            .block
            .iter()
            .map(|block| {
                block
                    .block_info
                    .as_ref()
                    .and_then(|info| info.block_id.text.as_deref())
            })
            .collect();
        assert_eq!(ids, [Some("B1"), Some("B2")], "{version}: the block ids");
    }
}

/// The OAuth settings the org returns for `Built_App`, which differ by the API version of the
/// retrieve.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OauthSettings {
    /// Retrieved at 66.0 or 67.0: the org leaves out `isDPopEnabled`, `isDeviceFlowEnabled`,
    /// `isEnforceRefreshTokenTTL`, `isIpBindingEnabled` and `isPKImTLSEnabled`.
    UpTo67,
    /// Retrieved at 68.0: the org returns those five settings too.
    From68,
}

impl OauthSettings {
    /// Returns the settings the org returns at `version`.
    ///
    /// # Panics
    ///
    /// Panics for a version other than 66.0, 67.0 and 68.0, which no retrieve covers.
    fn of(version: &str) -> Self {
        match version {
            "66.0" | "67.0" => Self::UpTo67,
            "68.0" => Self::From68,
            other => panic!("no retrieve of API version {other}"),
        }
    }
}

/// Returns `sent`, the connected app `Built_App`, with the differences of the org at `settings`.
fn returned_connected_app(sent: &ConnectedApp, settings: OauthSettings) -> ConnectedApp {
    let mut app = sent.clone();
    let config = app
        .oauth_config
        .as_mut()
        .expect("the app sends an OAuth configuration");
    config.consumer_key = Some(CONSUMER_KEY.to_owned());
    config.is_admin_approved = Some(false);
    config.is_client_credential_enabled = Some(false);
    config.is_code_credential_enabled = Some(false);
    config.is_code_credential_post_only = Some(false);
    config.is_consumer_secret_optional = Some(false);
    config.is_introspect_all_tokens = Some(false);
    config.is_named_user_jwt_enabled = Some(false);
    config.is_pkce_required = Some(true);
    config.is_refresh_token_rotation_enabled = Some(true);
    config.is_secret_required_for_refresh_token = Some(false);
    config.is_secret_required_for_token_exchange = Some(false);
    config.is_token_exchange_enabled = Some(false);
    match settings {
        OauthSettings::UpTo67 => config.is_d_pop_enabled = None,
        OauthSettings::From68 => {
            config.is_device_flow_enabled = Some(false);
            config.is_enforce_refresh_token_ttl = Some(true);
            config.is_ip_binding_enabled = Some(false);
            config.is_pk_im_tls_enabled = Some(false);
        }
    }
    app.oauth_policy = Some(ConnectedAppOauthPolicy {
        ip_relaxation: "ENFORCE".to_owned(),
        is_token_exchange_flow_enabled: Some(false),
        refresh_token_policy: "infinite".to_owned(),
        single_logout_url: None,
    });
    app
}

/// The connected app is sent without a consumer key and returned with one and the org's settings.
#[test]
fn connected_app_gains_a_consumer_key_and_settings() {
    let sent = built_connected_app();
    let sent_config = sent
        .oauth_config
        .as_ref()
        .expect("the app sends an OAuth configuration");
    assert_eq!(
        sent_config.consumer_key, None,
        "sent without a consumer key"
    );
    assert_returned_listed_as::<ConnectedApp, _>(
        ConnectedApp::METADATA_TYPE_NAME,
        APP_MEMBER,
        |version| returned_connected_app(&sent, OauthSettings::of(version)),
    );
}
