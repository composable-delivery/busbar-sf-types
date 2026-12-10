//! A document that omits a required enum element of the type it reads is refused with an error
//! that names the element, an absent required struct still reads as its `Default` with the
//! first declared value of each required enum in it, and an enum element that documents omit
//! is optional: absent it reads as `None` and is written back without the element. So is an
//! enum element of a request that callers omit.

use busbar_sf_types::common::PeriodTypes;
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus, ApexTrigger};
use busbar_sf_types::metadata::deploy::{DeployOptions, TestLevel};
use busbar_sf_types::settings::org_settings::{
    CaseSubjectOption, ForecastRangeSettings, ForecastingSettings,
};
use busbar_sf_types::settings::scratch_def::ScratchOrgSettings;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use std::error::Error;
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}">
    {body}
</{root}>"#
    )
}

/// The text of the error that `error` wraps.
fn cause(error: &XmlError) -> String {
    error
        .source()
        .map(ToString::to_string)
        .unwrap_or_else(|| panic!("{error} has no source"))
}

#[test]
fn a_document_without_a_required_enum_element_is_refused_naming_the_element() {
    let xml = document("ApexTrigger", "<apiVersion>66.0</apiVersion>");
    let error = ApexTrigger::from_metadata_xml(&xml).expect_err("no status");
    assert!(matches!(error, XmlError::Deserialize(_)), "{error:?}");
    assert_eq!(cause(&error), "missing field `status`");
}

#[test]
fn a_json_value_without_a_required_enum_member_is_refused_naming_the_member() {
    let error =
        serde_json::from_str::<ApexTrigger>(r#"{"apiVersion": "66.0"}"#).expect_err("no status");
    assert!(
        error.to_string().starts_with("missing field `status`"),
        "{error}"
    );
}

/// The refusal is for the absence, not for the first declared value: a document that states
/// that value is read.
#[test]
fn a_document_that_states_the_first_declared_value_is_read() {
    let first = ApexCodeUnitStatus::default();
    assert_eq!(first, ApexCodeUnitStatus::Inactive);
    let xml = document(
        "ApexTrigger",
        "<apiVersion>66.0</apiVersion><status>Inactive</status>",
    );
    let trigger = ApexTrigger::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(trigger.status, first);
}

#[test]
fn an_enum_element_that_documents_omit_reads_as_none_and_is_written_without_the_element() {
    let xml = document("ApexClass", "<apiVersion>53.0</apiVersion>");
    let class = ApexClass::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(class.status, None);
    let written = class.to_metadata_xml().expect("a writable class");
    assert!(
        written.contains("<apiVersion>53.0</apiVersion>"),
        "{written}"
    );
    assert!(!written.contains("status"), "{written}");
    let reread = ApexClass::from_metadata_xml(&written).expect("the written document parses");
    assert_eq!(reread, class);
    let json = serde_json::to_value(&class).expect("serializes");
    assert_eq!(json.get("status"), None, "{json}");
}

#[test]
fn an_enum_element_that_documents_omit_is_read_and_written_when_present() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml",
    ))
    .expect("the fixture is readable");
    let class = ApexClass::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));
    let written = class.to_metadata_xml().expect("a writable class");
    assert!(written.contains("<status>Active</status>"), "{written}");
}

/// `DeployOptions` is the argument of the Metadata API call `deploy()`, which accepts a request
/// without `testLevel`.
#[test]
fn deploy_options_without_a_test_level_read_as_none_and_are_written_without_the_element() {
    let options: DeployOptions =
        serde_json::from_str(r#"{"checkOnly": true}"#).expect("valid deploy options");
    assert_eq!(options.test_level, None);
    assert!(options.check_only);
    assert_eq!(DeployOptions::default().test_level, None);
    let xml = quick_xml::se::to_string_with_root("deployOptions", &options).expect("serializes");
    assert!(xml.contains("<checkOnly>true</checkOnly>"), "{xml}");
    assert!(!xml.contains("testLevel"), "{xml}");
    let json = serde_json::to_value(&options).expect("serializes");
    assert_eq!(json.get("testLevel"), None, "{json}");
}

#[test]
fn deploy_options_with_a_test_level_read_and_write_it() {
    let options: DeployOptions =
        serde_json::from_str(r#"{"testLevel": "RunLocalTests"}"#).expect("valid deploy options");
    assert_eq!(options.test_level, Some(TestLevel::RunLocalTests));
    let xml = quick_xml::se::to_string_with_root("deployOptions", &options).expect("serializes");
    assert!(
        xml.contains("<testLevel>RunLocalTests</testLevel>"),
        "{xml}"
    );
}

/// The refusal is for an enum that is a field of the type being read. A required field that is
/// a struct still reads as its `Default` when absent, and that `Default` holds the first
/// declared value of each required enum of the struct, which the document does not state.
#[test]
fn an_absent_required_struct_reads_as_its_default_with_the_first_value_of_its_required_enum() {
    let xml = document(
        "ForecastingSettings",
        "<enableForecasts>true</enableForecasts>",
    );
    let settings = ForecastingSettings::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(
        settings.global_forecast_range_settings,
        ForecastRangeSettings::default()
    );
    assert_eq!(
        settings.global_forecast_range_settings.period_type,
        PeriodTypes::Month
    );
    assert_eq!(PeriodTypes::default(), PeriodTypes::Month);
}

/// The same struct, present without its required enum, is refused.
#[test]
fn a_present_struct_without_its_required_enum_element_is_refused() {
    let xml = document(
        "ForecastingSettings",
        "<globalForecastRangeSettings><beginning>0</beginning></globalForecastRangeSettings>",
    );
    let error = ForecastingSettings::from_metadata_xml(&xml).expect_err("no periodType");
    assert_eq!(cause(&error), "missing field `periodType`");
}

/// `SocialCustomerServiceSettings` is the one settings type with a required enum field of its
/// own. A scratch org definition that states some of its settings and not `caseSubjectOption`
/// is refused.
#[test]
fn a_partial_scratch_definition_of_social_customer_service_settings_is_refused() {
    let partial = r#"{"socialCustomerServiceSettings": {"enableSocialApprovals": true}}"#;
    let error = serde_json::from_str::<ScratchOrgSettings>(partial).expect_err("no option");
    assert!(
        error
            .to_string()
            .starts_with("missing field `caseSubjectOption`"),
        "{error}"
    );
    let stated = r#"{"socialCustomerServiceSettings": {"caseSubjectOption": "BuildCustom", "enableSocialApprovals": true}}"#;
    let settings: ScratchOrgSettings = serde_json::from_str(stated).expect("a valid definition");
    let social = settings
        .social_customer_service_settings
        .expect("the settings are present");
    assert_eq!(social.case_subject_option, CaseSubjectOption::BuildCustom);
    assert_eq!(social.enable_social_approvals, Some(true));
}

/// A class written without a status, as the document that the correction of `ApexClass.status`
/// cites is.
#[test]
fn a_class_without_a_status_is_read_with_none() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>53.0</apiVersion>
</ApexClass>"#;
    let class = ApexClass::from_metadata_xml(xml).expect("a valid document");
    assert_eq!(class.status, None);
}
