//! The types and elements that the omissions file declares: each is read from a fixture
//! document, written back, and updated with one changed value.

use busbar_sf_types::descriptor::{undeclared_elements, Described};
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::features::{
    FeatureParameterBoolean, FeatureParameterDataflowDirection,
};
use busbar_sf_types::metadata::lwc::{
    LightningComponentBundle, TargetConfig, TargetConfigProperty,
};
use busbar_sf_types::metadata::objects::CustomObjectTranslation;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use std::sync::LazyLock;

// The fixtures are files of the checkout of sf-metadata-fixtures under `tests/fixtures`, which
// the published package leaves out. A test fails when one of them is absent;
// `git submodule update --init` fetches the checkout. They are read when a test runs, so that
// this file compiles without them.

/// The text of the file `path` of the retrieve at 68.0.
fn retrieved(path: &str) -> String {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/retrieved/68.0")
        .join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// A bundle with two properties that carry only attributes, and `objects` after them.
static BUNDLE_WITH_PROPERTIES: LazyLock<String> =
    LazyLock::new(|| retrieved("lwc/rd2ChangeLog/rd2ChangeLog.js-meta.xml"));
/// A bundle whose target configuration holds an `actionType`.
static BUNDLE_WITH_ACTION_TYPE: LazyLock<String> =
    LazyLock::new(|| retrieved("lwc/refundPayment/refundPayment.js-meta.xml"));
/// A bundle with `objects` before its `property` elements.
static BUNDLE_WITH_OBJECTS_FIRST: LazyLock<String> =
    LazyLock::new(|| retrieved("lwc/potentialDuplicates/potentialDuplicates.js-meta.xml"));
static FEATURE_PARAMETER_BOOLEAN: LazyLock<String> =
    LazyLock::new(|| retrieved("featureParameters/IsEnabled_GiftEntry.featureParameterBoolean"));
static FEATURE_PARAMETER_INTEGER_UNDER_BOOLEAN_ROOT: LazyLock<String> =
    LazyLock::new(|| retrieved("featureParameters/Data_CountErrorLog.featureParameterInteger"));
/// A translation whose quick action has one parameter with a nil value. The retrieve holds no
/// translation of a quick action parameter; the omissions file cites the public document that
/// has this shape.
const OBJECT_TRANSLATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomObjectTranslation xmlns="http://soap.sforce.com/2006/04/metadata">
    <fields>
        <label>Importe</label>
        <name>Amount__c</name>
    </fields>
    <quickActions>
        <label>Preguntar</label>
        <name>Ask</name>
        <quickActionParametersTranslation>
            <name>User Utterance</name>
            <value xsi:nil="true" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"/>
        </quickActionParametersTranslation>
    </quickActions>
</CustomObjectTranslation>
"#;

#[test]
fn a_boolean_feature_parameter_reads_and_writes_back() {
    let read = FeatureParameterBoolean::from_metadata_xml(FEATURE_PARAMETER_BOOLEAN.as_str())
        .expect("the fixture reads");
    assert_eq!(
        read.dataflow_direction,
        Some(FeatureParameterDataflowDirection::SubscriberToLmo)
    );
    assert_eq!(read.master_label.as_deref(), Some("Is Gift Entry Enabled"));
    assert_eq!(read.value, Some(false));
    let written = read.to_metadata_xml().expect("the value writes");
    assert!(written.contains("<dataflowDirection>SubscriberToLmo</dataflowDirection>"));
    assert!(written.contains("<value>false</value>"));
    assert_eq!(
        FeatureParameterBoolean::from_metadata_xml(&written).expect("the text reads"),
        read
    );
}

#[test]
fn both_dataflow_directions_round_trip() {
    for (text, direction) in [
        (
            "LmoToSubscriber",
            FeatureParameterDataflowDirection::LmoToSubscriber,
        ),
        (
            "SubscriberToLmo",
            FeatureParameterDataflowDirection::SubscriberToLmo,
        ),
    ] {
        let xml = FEATURE_PARAMETER_BOOLEAN.replace("SubscriberToLmo", text);
        let read = FeatureParameterBoolean::from_metadata_xml(&xml).expect("the document reads");
        assert_eq!(read.dataflow_direction, Some(direction), "{text}");
        assert!(
            read.to_metadata_xml()
                .expect("the value writes")
                .contains(&format!("<dataflowDirection>{text}</dataflowDirection>")),
            "{text}"
        );
    }
}

#[test]
fn a_boolean_feature_parameter_is_updated_in_place() {
    let mut document =
        Document::parse(FEATURE_PARAMETER_BOOLEAN.as_str()).expect("the fixture parses");
    let mut value: FeatureParameterBoolean = document.read().expect("the fixture reads");
    value.value = Some(true);
    document.update(&value).expect("the update is accepted");
    assert_eq!(
        document.to_xml(),
        FEATURE_PARAMETER_BOOLEAN.replace("<value>false</value>", "<value>true</value>")
    );
}

#[test]
fn an_integer_under_a_boolean_root_is_not_a_boolean() {
    let xml = FEATURE_PARAMETER_INTEGER_UNDER_BOOLEAN_ROOT
        .replace("FeatureParameterInteger", "FeatureParameterBoolean");
    assert!(
        xml.contains("<value>-1</value>"),
        "the fixture holds -1: {xml}"
    );
    // The same document with a boolean reads, so the integer is what the reader refuses.
    let boolean = xml.replace("<value>-1</value>", "<value>true</value>");
    let read = FeatureParameterBoolean::from_metadata_xml(&boolean).expect("a boolean reads");
    assert_eq!(read.value, Some(true));
    let error =
        FeatureParameterBoolean::from_metadata_xml(&xml).expect_err("an integer is not a boolean");
    assert!(matches!(error, XmlError::Deserialize(_)), "{error:?}");
}

#[test]
fn a_quick_action_parameter_translation_reads_and_writes_back() {
    let read =
        CustomObjectTranslation::from_metadata_xml(OBJECT_TRANSLATION).expect("the fixture reads");
    let [action] = read.quick_actions.as_slice() else {
        panic!("one quick action: {:?}", read.quick_actions);
    };
    let parameters = action
        .quick_action_parameters_translation
        .as_deref()
        .expect("the quick action has parameters");
    let [parameter] = parameters else {
        panic!("one parameter: {parameters:?}");
    };
    assert_eq!(parameter.name, "User Utterance");
    let value = parameter.value.as_ref().expect("the value is read");
    assert!(value.is_nil(), "{value:?}");
    assert_eq!(value.as_str(), None);
    let written = read.to_metadata_xml().expect("the value writes");
    assert!(written.contains("<name>User Utterance</name>"), "{written}");
    assert!(written.contains("<value xsi:nil=\"true\"/>"), "{written}");
    assert_eq!(
        CustomObjectTranslation::from_metadata_xml(&written).expect("the text reads"),
        read
    );
}

#[test]
fn a_quick_action_parameter_translation_is_updated_in_place() {
    let mut document = Document::parse(OBJECT_TRANSLATION).expect("the fixture parses");
    let mut value: CustomObjectTranslation = document.read().expect("the fixture reads");
    value.quick_actions[0]
        .quick_action_parameters_translation
        .as_mut()
        .expect("parameters")[0]
        .name = "Spoken Utterance".to_owned();
    document.update(&value).expect("the update is accepted");
    assert_eq!(
        document.to_xml(),
        OBJECT_TRANSLATION.replace(
            "<name>User Utterance</name>",
            "<name>Spoken Utterance</name>"
        )
    );
}

fn configs(bundle: &LightningComponentBundle) -> &[TargetConfig] {
    &bundle
        .target_configs
        .as_ref()
        .expect("the bundle has target configurations")
        .target_config
}

#[test]
fn target_configurations_read_with_their_attributes_and_children() {
    let bundle = LightningComponentBundle::from_metadata_xml(BUNDLE_WITH_PROPERTIES.as_str())
        .expect("it reads");
    let [config] = configs(&bundle) else {
        panic!("one target configuration");
    };
    assert_eq!(config.targets, "lightning__RecordPage");
    assert_eq!(
        config.objects.as_ref().map(|o| o.object.as_slice()),
        Some(["npe03__Recurring_Donation__c".to_owned()].as_slice())
    );
    let properties = config.property.as_deref().expect("properties");
    let [limit, filter] = properties else {
        panic!("two properties: {properties:?}");
    };
    assert_eq!(limit.name, "recordLimit");
    assert_eq!(limit.label, "Record Limit");
    assert_eq!(limit.r#type, "Integer");
    assert_eq!(limit.default.as_deref(), Some("3"));
    assert_eq!(limit.min.as_deref(), Some("1"));
    assert_eq!(limit.datasource, None);
    assert_eq!(filter.default, None);
    assert!(filter
        .description
        .as_deref()
        .is_some_and(|text| text.starts_with("Select Change Types")));

    let action = LightningComponentBundle::from_metadata_xml(BUNDLE_WITH_ACTION_TYPE.as_str())
        .expect("the action bundle reads");
    assert_eq!(
        configs(&action)[0].action_type.as_deref(),
        Some("ScreenAction")
    );
    assert_eq!(configs(&action)[0].targets, "lightning__RecordAction");
}

#[test]
fn target_configurations_are_written_as_attributes_and_read_back() {
    for text in [
        BUNDLE_WITH_PROPERTIES.as_str(),
        BUNDLE_WITH_ACTION_TYPE.as_str(),
        BUNDLE_WITH_OBJECTS_FIRST.as_str(),
    ] {
        let bundle = LightningComponentBundle::from_metadata_xml(text).expect("it reads");
        let written = bundle.to_metadata_xml().expect("it writes");
        assert!(
            written.contains("<targetConfig targets=\""),
            "targets is an attribute: {written}"
        );
        assert!(!written.contains("<targets>@"), "{written}");
        assert_eq!(
            LightningComponentBundle::from_metadata_xml(&written).expect("it reads again"),
            bundle
        );
    }
    let bundle = LightningComponentBundle::from_metadata_xml(BUNDLE_WITH_PROPERTIES.as_str())
        .expect("it reads");
    let written = bundle.to_metadata_xml().expect("it writes");
    assert!(
        written.contains(
            r#"<property default="3" description="Maximum number of records to display." label="Record Limit" min="1" name="recordLimit" type="Integer"/>"#
        ),
        "{written}"
    );
}

#[test]
fn an_unchanged_attribute_keeps_its_bytes_under_update() {
    let mut document = Document::parse(BUNDLE_WITH_PROPERTIES.as_str()).expect("it parses");
    let value: LightningComponentBundle = document.read().expect("it reads");
    document.update(&value).expect("the update is accepted");
    assert_eq!(document.to_xml(), BUNDLE_WITH_PROPERTIES.as_str());

    // Another element changes; the attributes, which keep their order in the document and
    // which the struct writes in another order, are not rewritten.
    let mut value = value;
    value.is_exposed = Some(false);
    document.update(&value).expect("the update is accepted");
    let expected = BUNDLE_WITH_PROPERTIES.replace(
        "<isExposed>true</isExposed>",
        "<isExposed>false</isExposed>",
    );
    assert_eq!(document.to_xml(), expected);
}

#[test]
fn a_changed_attribute_is_rewritten_in_place() {
    let mut document = Document::parse(BUNDLE_WITH_PROPERTIES.as_str()).expect("it parses");
    let mut value: LightningComponentBundle = document.read().expect("it reads");
    let config = &mut value
        .target_configs
        .as_mut()
        .expect("configs")
        .target_config[0];
    config.targets = "lightning__AppPage".to_owned();
    let property: &mut TargetConfigProperty = &mut config.property.as_mut().expect("properties")[0];
    property.min = Some("5".to_owned());
    document.update(&value).expect("the update is accepted");
    assert_eq!(
        document.to_xml(),
        BUNDLE_WITH_PROPERTIES
            .replace(
                r#"<targetConfig targets="lightning__RecordPage">"#,
                r#"<targetConfig targets="lightning__AppPage">"#
            )
            .replace(r#"min="1""#, r#"min="5""#)
    );
}

#[test]
fn an_attribute_removed_and_one_added_are_updated_in_place() {
    let mut document = Document::parse(BUNDLE_WITH_PROPERTIES.as_str()).expect("it parses");
    let mut value: LightningComponentBundle = document.read().expect("it reads");
    let property = &mut value
        .target_configs
        .as_mut()
        .expect("configs")
        .target_config[0]
        .property
        .as_mut()
        .expect("properties")[1];
    property.default = Some("Upgrade".to_owned());
    property.description = None;
    document.update(&value).expect("the update is accepted");
    let text = document.to_xml();
    assert_eq!(
        text,
        BUNDLE_WITH_PROPERTIES
            .replace(
                r#" description="Select Change Types to display by entering semicolon separated values. For example, Upgrade;Downgrade;Custom Type.""#,
                ""
            )
            .replace(r#"type="String"/>"#, r#"type="String" default="Upgrade"/>"#)
    );
    let read: LightningComponentBundle = document.read().expect("the result reads");
    assert_eq!(read, value);
}

#[test]
fn an_optional_list_that_is_present_and_empty_is_updated() {
    let mut document = Document::parse(BUNDLE_WITH_PROPERTIES.as_str()).expect("it parses");
    let mut value: LightningComponentBundle = document.read().expect("it reads");
    let config = &mut value
        .target_configs
        .as_mut()
        .expect("configs")
        .target_config[0];
    config.property = Some(Vec::new());
    document.update(&value).expect("the update is accepted");
    let read: LightningComponentBundle = document.read().expect("the result reads");
    let config = &read.target_configs.expect("configs").target_config[0];
    assert!(config.property.as_ref().is_none_or(Vec::is_empty));
    assert!(!document.to_xml().contains("<property"));
}

#[test]
fn the_descriptor_says_which_fields_are_attributes() {
    let config = TargetConfig::DESCRIPTOR;
    let targets = config.field("@targets").expect("an attribute field");
    assert!(targets.is_attribute());
    assert_eq!(targets.attribute_name(), Some("targets"));
    assert_eq!(targets.rust_name(), "targets");
    let objects = config.field("objects").expect("an element field");
    assert!(!objects.is_attribute());
    assert_eq!(objects.attribute_name(), None);
    assert!(
        config.field("targets").is_none(),
        "no child element targets"
    );
}

#[test]
fn an_attribute_member_is_not_undeclared_content() {
    for text in [
        BUNDLE_WITH_PROPERTIES.as_str(),
        BUNDLE_WITH_ACTION_TYPE.as_str(),
        BUNDLE_WITH_OBJECTS_FIRST.as_str(),
    ] {
        let found = undeclared_elements(LightningComponentBundle::DESCRIPTOR, text)
            .expect("the document is checked");
        assert!(found.is_empty(), "{found:?}");
    }
}

#[test]
fn an_attribute_the_type_does_not_declare_is_reported_and_so_is_an_element_of_an_attributes_name() {
    let with_attribute = BUNDLE_WITH_PROPERTIES.replace(
        r#"<targetConfig targets="lightning__RecordPage">"#,
        r#"<targetConfig targets="lightning__RecordPage" unknown="x">"#,
    );
    let found = undeclared_elements(LightningComponentBundle::DESCRIPTOR, &with_attribute)
        .expect("the document is checked");
    let paths: Vec<&str> = found.iter().map(|attribute| attribute.path()).collect();
    assert_eq!(
        paths,
        ["LightningComponentBundle/targetConfigs/targetConfig/@unknown"]
    );

    let with_element = BUNDLE_WITH_PROPERTIES.replace(
        r#"<targetConfig targets="lightning__RecordPage">"#,
        r#"<targetConfig targets="lightning__RecordPage"><targets>x</targets>"#,
    );
    let found = undeclared_elements(LightningComponentBundle::DESCRIPTOR, &with_element)
        .expect("the document is checked");
    let paths: Vec<&str> = found.iter().map(|element| element.path()).collect();
    assert_eq!(
        paths,
        ["LightningComponentBundle/targetConfigs/targetConfig/targets"]
    );
}

#[test]
fn json_names_an_attribute_with_the_at_sign_its_serde_name_has() {
    let bundle = LightningComponentBundle::from_metadata_xml(BUNDLE_WITH_ACTION_TYPE.as_str())
        .expect("it reads");
    let json = serde_json::to_value(&bundle).expect("it serializes");
    assert_eq!(
        json["targetConfigs"]["targetConfig"][0]["@targets"],
        "lightning__RecordAction"
    );
    let back: LightningComponentBundle = serde_json::from_value(json).expect("it deserializes");
    assert_eq!(back, bundle);
}
