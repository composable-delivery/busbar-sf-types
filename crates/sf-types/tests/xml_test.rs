//! Tests for XML serialization and deserialization
//!
//! This test file verifies that the XmlSerializable trait correctly:
//! 1. Serializes structs to XML with proper Salesforce namespace
//! 2. Deserializes XML back to structs (roundtrip)
//! 3. Handles the XML declaration properly

use std::fs;

use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::AccountPlanSettings;

mod fixture_files;

use fixture_files::fixture_path;

#[test]
fn test_to_metadata_xml_includes_xml_declaration() {
    let settings = AccountPlanSettings {
        full_name: None,
        enable_account_plan: Some(true),
    };

    let xml = settings
        .to_metadata_xml()
        .expect("Failed to serialize to XML");

    // Check that XML declaration is present
    assert!(
        xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"),
        "XML should start with declaration"
    );
}

#[test]
fn test_to_metadata_xml_includes_namespace() {
    let settings = AccountPlanSettings {
        full_name: None,
        enable_account_plan: Some(true),
    };

    let xml = settings
        .to_metadata_xml()
        .expect("Failed to serialize to XML");

    // Check that namespace is present in the root element
    assert!(
        xml.contains("xmlns=\"http://soap.sforce.com/2006/04/metadata\""),
        "XML should include Salesforce metadata namespace"
    );
}

#[test]
fn test_to_metadata_xml_uses_correct_root_element() {
    let settings = AccountPlanSettings {
        full_name: None,
        enable_account_plan: Some(true),
    };

    let xml = settings
        .to_metadata_xml()
        .expect("Failed to serialize to XML");

    // Check that the correct root element is used
    assert!(
        xml.contains("<AccountPlanSettings"),
        "XML should use AccountPlanSettings as root element"
    );
    assert!(
        xml.contains("</AccountPlanSettings>"),
        "XML should close AccountPlanSettings root element"
    );
}

#[test]
fn test_to_metadata_xml_serializes_fields() {
    let settings = AccountPlanSettings {
        full_name: None,
        enable_account_plan: Some(true),
    };

    let xml = settings
        .to_metadata_xml()
        .expect("Failed to serialize to XML");

    // Check that fields are serialized with camelCase
    assert!(
        xml.contains("<enableAccountPlan>"),
        "XML should contain enableAccountPlan field"
    );
    assert!(xml.contains("true"), "XML should contain the field value");
}

#[test]
fn test_from_metadata_xml_deserializes_correctly() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<AccountPlanSettings xmlns="http://soap.sforce.com/2006/04/metadata">
    <enableAccountPlan>true</enableAccountPlan>
</AccountPlanSettings>"#;

    let settings =
        AccountPlanSettings::from_metadata_xml(xml).expect("Failed to deserialize from XML");

    assert_eq!(settings.enable_account_plan, Some(true));
}

#[test]
fn test_from_metadata_xml_handles_false_value() {
    let xml = fs::read_to_string(fixture_path("retrieved/68.0/settings/AccountPlan.settings"))
        .expect("the fixture is readable");

    let settings =
        AccountPlanSettings::from_metadata_xml(&xml).expect("Failed to deserialize from XML");

    assert_eq!(settings.enable_account_plan, Some(false));
}

#[test]
fn test_roundtrip_serialization() {
    // Create a struct
    let original = AccountPlanSettings {
        full_name: None,
        enable_account_plan: Some(true),
    };

    // Serialize to XML
    let xml = original.to_metadata_xml().expect("Failed to serialize");

    // Deserialize back
    let deserialized = AccountPlanSettings::from_metadata_xml(&xml).expect("Failed to deserialize");

    // Check that values match
    assert_eq!(
        original.enable_account_plan,
        deserialized.enable_account_plan
    );
}

#[test]
fn test_from_metadata_xml_without_namespace() {
    // quick-xml should handle XML without namespace gracefully
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<AccountPlanSettings>
    <enableAccountPlan>true</enableAccountPlan>
</AccountPlanSettings>"#;

    let settings = AccountPlanSettings::from_metadata_xml(xml)
        .expect("Failed to deserialize XML without namespace");

    assert_eq!(settings.enable_account_plan, Some(true));
}

#[test]
fn test_from_metadata_xml_handles_default_values() {
    // When field is missing, it should use the default value
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<AccountPlanSettings xmlns="http://soap.sforce.com/2006/04/metadata">
</AccountPlanSettings>"#;

    let settings = AccountPlanSettings::from_metadata_xml(xml)
        .expect("Failed to deserialize XML with missing fields");

    // Default value for optional field is None
    assert_eq!(settings.enable_account_plan, None);
}

#[test]
fn test_xml_error_display() {
    use busbar_sf_types::traits::XmlError;

    let error = XmlError::Serialize("secret cause".into());
    assert_eq!(error.to_string(), "the value does not serialize to XML");
    let source = std::error::Error::source(&error).expect("the cause is the source");
    assert_eq!(source.to_string(), "secret cause");

    let error = XmlError::Deserialize("secret cause".into());
    assert_eq!(error.to_string(), "the document does not deserialize");
    let source = std::error::Error::source(&error).expect("the cause is the source");
    assert_eq!(source.to_string(), "secret cause");
}

#[test]
fn an_error_from_reading_a_document_holds_no_document_text_and_has_a_source() {
    use busbar_sf_types::traits::XmlSerializable;

    const MARKER: &str = "SECRET-MARKER-91c2";
    let xml = format!(
        "<AccountSettings xmlns=\"http://soap.sforce.com/2006/04/metadata\">\
         <enableAccountDiscovery>{MARKER}</enableAccountDiscovery></AccountSettings>"
    );
    let error = busbar_sf_types::settings::org_settings::AccountSettings::from_metadata_xml(&xml)
        .expect_err("not a boolean");
    assert_eq!(error.to_string(), "the document does not deserialize");
    assert!(std::error::Error::source(&error).is_some());
}
