//! A value that states its XML Schema type is read and written with the same `xsi:type`
//! attribute, `xsi:nil` attribute and text, and a document that can hold one declares the `xsi`
//! and `xsd` namespaces on its root element.

use std::fs;

use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::custommetadata::CustomMetadata;
use busbar_sf_types::metadata::objects::{
    CustomObjectTranslation, QuickActionParametersTranslation, QuickActionTranslation,
};
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::xsi_value::XsiValue;

mod fixture_files;

use fixture_files::fixture_path;

const METADATA: &str = "http://soap.sforce.com/2006/04/metadata";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const XSD: &str = "http://www.w3.org/2001/XMLSchema";

/// A record whose single value is the element `value`, with the namespaces Salesforce declares.
fn record(value: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomMetadata xmlns="{METADATA}" xmlns:xsi="{XSI}" xmlns:xsd="{XSD}">
    <label>Label</label>
    <values>
        <field>Field__c</field>
        {value}
    </values>
</CustomMetadata>"#
    )
}

fn parse(value: &str) -> XsiValue {
    let mut parsed = CustomMetadata::from_metadata_xml(&record(value))
        .unwrap_or_else(|error| panic!("{value}: {error}"));
    assert_eq!(parsed.values.len(), 1, "{value}");
    parsed
        .values
        .remove(0)
        .value
        .unwrap_or_else(|| panic!("{value}: no value"))
}

/// Parses `value`, writes the record, and returns the written text.
fn written(value: &str) -> String {
    CustomMetadata::from_metadata_xml(&record(value))
        .unwrap_or_else(|error| panic!("{value}: {error}"))
        .to_metadata_xml()
        .unwrap_or_else(|error| panic!("{value}: {error}"))
}

/// Asserts that `value` is written as the same element, and that the written document reads
/// back as the same record.
fn assert_round_trips(value: &str) {
    let xml = written(value);
    assert!(xml.contains(value), "{value} is not in {xml}");
    assert_eq!(
        CustomMetadata::from_metadata_xml(&xml).expect("the written document reads back"),
        CustomMetadata::from_metadata_xml(&record(value)).expect("parses"),
        "{value}"
    );
}

/// Reads the retrieved record `file` of the custom metadata directory of the 68.0 retrieve.
fn retrieved_record(file: &str) -> CustomMetadata {
    let xml = fs::read_to_string(fixture_path(&format!(
        "retrieved/68.0/customMetadata/{file}"
    )))
    .expect("the fixture is readable");
    CustomMetadata::from_metadata_xml(&xml).unwrap_or_else(|error| panic!("{file}: {error}"))
}

/// The value the record states for `field`.
fn value_of<'a>(record: &'a CustomMetadata, field: &str) -> &'a XsiValue {
    let entry = record
        .values
        .iter()
        .find(|entry| entry.field == field)
        .unwrap_or_else(|| panic!("the record has no value for {field}"));
    entry
        .value
        .as_ref()
        .unwrap_or_else(|| panic!("{field} has no value element"))
}

/// Asserts that `record` is written with `element`, and that the written document reads back
/// as the same record.
fn assert_record_round_trips(record: &CustomMetadata, element: &str) {
    let xml = record.to_metadata_xml().expect("the record is writable");
    assert!(xml.contains(element), "{element} is not in {xml}");
    assert_eq!(
        &CustomMetadata::from_metadata_xml(&xml).expect("the written document reads back"),
        record,
        "{element}"
    );
}

#[test]
fn a_string_round_trips() {
    let record = retrieved_record("Data_Import_Object_Mapping.Payment.md");
    let parsed = value_of(&record, "Data_Import_Object_Mapping_Set__c");
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:string"));
    assert_eq!(parsed.text.as_deref(), Some("Default_Object_Mapping_Set"));
    assert_eq!(parsed.xsi_nil, None);
    assert_eq!(parsed.as_str(), Some("Default_Object_Mapping_Set"));
    assert_record_round_trips(
        &record,
        r#"<value xsi:type="xsd:string">Default_Object_Mapping_Set</value>"#,
    );
}

#[test]
fn a_boolean_round_trips() {
    let record = retrieved_record("Data_Import_Object_Mapping.Payment.md");
    let parsed = value_of(&record, "Is_Deleted__c");
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:boolean"));
    assert_eq!(parsed.text.as_deref(), Some("false"));
    assert_eq!(parsed.as_bool(), Some(false));
    assert_eq!(parsed.as_str(), None);
    assert_record_round_trips(&record, r#"<value xsi:type="xsd:boolean">false</value>"#);

    let record = retrieved_record("GetStartedChecklistItem.Add_User.md");
    let parsed = value_of(&record, "Has_Link__c");
    assert_eq!(parsed.as_bool(), Some(true));
    assert_record_round_trips(&record, r#"<value xsi:type="xsd:boolean">true</value>"#);
}

#[test]
fn an_int_round_trips() {
    let value = r#"<value xsi:type="xsd:int">42</value>"#;
    let parsed = parse(value);
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:int"));
    assert_eq!(parsed.as_i32(), Some(42));
    assert_round_trips(value);
}

#[test]
fn a_double_round_trips_with_its_text_as_written() {
    let record = retrieved_record("GetStartedChecklistItem.Add_User.md");
    let parsed = value_of(&record, "Position__c");
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:double"));
    assert_eq!(parsed.text.as_deref(), Some("1.0"));
    assert_eq!(parsed.as_f64(), Some(1.0));
    assert_record_round_trips(&record, r#"<value xsi:type="xsd:double">1.0</value>"#);
}

#[test]
fn a_date_round_trips() {
    let value = r#"<value xsi:type="xsd:date">2024-01-15</value>"#;
    let parsed = parse(value);
    assert_eq!(parsed.as_date(), Some(jiff::civil::date(2024, 1, 15)));
    assert_round_trips(value);
}

#[test]
fn a_date_time_round_trips() {
    let value = r#"<value xsi:type="xsd:dateTime">2024-01-15T10:30:00.000Z</value>"#;
    let parsed = parse(value);
    assert_eq!(
        parsed.as_timestamp(),
        Some("2024-01-15T10:30:00Z".parse().expect("a timestamp"))
    );
    assert_round_trips(value);
}

#[test]
fn a_nil_value_keeps_its_attribute() {
    let record = retrieved_record("Data_Import_Object_Mapping.Payment.md");
    let parsed = value_of(&record, "Predecessor__c");
    assert_eq!(parsed.xsi_nil.as_deref(), Some("true"));
    assert_eq!(parsed.xsi_type, None);
    assert_eq!(parsed.text, None);
    assert!(parsed.is_nil());
    assert_record_round_trips(&record, r#"<value xsi:nil="true"/>"#);
}

#[test]
fn quick_xml_delivers_an_attribute_name_without_its_prefix() {
    #[derive(serde::Deserialize, Default)]
    #[serde(default)]
    struct Probe {
        #[serde(rename = "@xsi:type")]
        prefixed: Option<String>,
        #[serde(rename = "@type")]
        local: Option<String>,
    }
    let read = |xml: &str| -> Probe { quick_xml::de::from_str(xml).expect("a probe") };

    let with_prefix =
        read(r#"<v xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="a"/>"#);
    assert_eq!(with_prefix.prefixed, None);
    assert_eq!(with_prefix.local.as_deref(), Some("a"));

    let plain = read(r#"<v type="b"/>"#);
    assert_eq!(plain.prefixed, None);
    assert_eq!(plain.local.as_deref(), Some("b"));
}

#[test]
fn the_attributes_are_read_as_xsi_type_and_xsi_nil() {
    let parsed = parse(r#"<value xsi:type="xsd:boolean" xsi:nil="false">false</value>"#);
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:boolean"));
    assert_eq!(parsed.xsi_nil.as_deref(), Some("false"));
}

#[test]
fn the_typed_readings_collapse_surrounding_whitespace_and_as_str_does_not() {
    let typed = |xsi_type: &str, text: &str| {
        parse(&format!(r#"<value xsi:type="{xsi_type}">{text}</value>"#))
    };
    assert_eq!(typed("xsd:boolean", " true\n").as_bool(), Some(true));
    assert_eq!(typed("xsd:int", " 1 ").as_i32(), Some(1));
    assert_eq!(typed("xsd:double", "\t2.5 ").as_f64(), Some(2.5));
    assert_eq!(
        typed("xsd:date", " 2024-01-15 ").as_date(),
        Some(jiff::civil::date(2024, 1, 15))
    );
    assert_eq!(
        typed("xsd:dateTime", "\n2024-01-15T10:30:00Z\n").as_timestamp(),
        Some("2024-01-15T10:30:00Z".parse().expect("a timestamp"))
    );
    assert_eq!(typed("xsd:string", " a ").as_str(), Some(" a "));
}

#[test]
fn a_value_is_built_with_a_constructor_and_setters() {
    let value = XsiValue::new()
        .with_xsi_type("xsd:int")
        .with_xsi_nil("false")
        .with_text("7");
    assert_eq!(value.xsi_type.as_deref(), Some("xsd:int"));
    assert_eq!(value.xsi_nil.as_deref(), Some("false"));
    assert_eq!(value.text.as_deref(), Some("7"));
    assert_eq!(value.as_i32(), Some(7));
}

#[test]
fn a_value_that_states_no_type_has_no_typed_reading() {
    let value = "<value>plain</value>";
    let parsed = parse(value);
    assert_eq!(parsed.xsi_type, None);
    assert_eq!(parsed.text.as_deref(), Some("plain"));
    assert_eq!(parsed.as_str(), None);
    assert_eq!(parsed.as_bool(), None);
    assert_round_trips(value);
}

#[test]
fn a_typed_reading_is_none_when_the_text_is_not_of_the_type() {
    let parsed = parse(r#"<value xsi:type="xsd:int">abc</value>"#);
    assert_eq!(parsed.as_i32(), None);
    assert_eq!(parsed.text.as_deref(), Some("abc"));
}

#[test]
fn an_empty_string_has_no_text_and_is_written_as_an_empty_element() {
    let parsed = parse(r#"<value xsi:type="xsd:string"></value>"#);
    assert_eq!(parsed.xsi_type.as_deref(), Some("xsd:string"));
    assert_eq!(parsed.text, None);
    assert_eq!(parsed.as_str(), Some(""));

    let xml = written(r#"<value xsi:type="xsd:string"></value>"#);
    assert!(
        xml.contains(r#"<value xsi:type="xsd:string"/>"#),
        "unexpected {xml}"
    );
    assert_eq!(
        CustomMetadata::from_metadata_xml(&xml).expect("reads back"),
        CustomMetadata::from_metadata_xml(&record(r#"<value xsi:type="xsd:string"></value>"#))
            .expect("parses")
    );
}

#[test]
fn a_written_record_declares_the_namespaces_after_the_metadata_namespace() {
    let xml = retrieved_record("Data_Import_Object_Mapping.Payment.md")
        .to_metadata_xml()
        .expect("the record is writable");
    let root =
        format!(r#"<CustomMetadata xmlns="{METADATA}" xmlns:xsi="{XSI}" xmlns:xsd="{XSD}">"#);
    assert!(xml.contains(&root), "unexpected root in {xml}");
}

#[test]
fn a_type_that_cannot_hold_a_value_is_written_with_the_metadata_namespace_only() {
    let class = ApexClass {
        full_name: Some("Greeter".to_owned()),
        ..ApexClass::default()
    };
    let xml = class.to_metadata_xml().expect("writes");
    assert!(
        xml.starts_with(&format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ApexClass xmlns=\"{METADATA}\">"
        )),
        "unexpected {xml}"
    );
    assert!(!xml.contains("xmlns:"), "unexpected {xml}");
}

#[test]
fn json_keeps_both_attributes_and_the_text() {
    let value = XsiValue::new()
        .with_xsi_type("xsd:boolean")
        .with_xsi_nil("false")
        .with_text("false");
    let json = serde_json::to_value(&value).expect("serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "@xsi:type": "xsd:boolean",
            "@xsi:nil": "false",
            "$text": "false"
        })
    );
    assert_eq!(
        serde_json::from_value::<XsiValue>(json).expect("deserializes"),
        value
    );
}

#[test]
fn json_of_a_whole_record_round_trips() {
    let empty =
        CustomMetadata::from_metadata_xml(&record(r#"<value xsi:type="xsd:string"></value>"#))
            .expect("parses");
    let json = serde_json::to_string(&empty).expect("serializes");
    let back: CustomMetadata = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back, empty);

    let nil =
        CustomMetadata::from_metadata_xml(&record(r#"<value xsi:nil="true"/>"#)).expect("parses");
    let back: CustomMetadata =
        serde_json::from_str(&serde_json::to_string(&nil).expect("serializes")).expect("reads");
    assert_eq!(back, nil);
}

/// Two translations whose `quickActionParametersTranslation` has a nil `value`: one declares
/// the `xsi` prefix on the element, the other on the root.
const NIL_TRANSLATIONS: [(&str, &str); 2] = [
    (
        "prefix declared on the value",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomObjectTranslation xmlns="http://soap.sforce.com/2006/04/metadata">
    <quickActions>
        <label>Preguntar</label>
        <name>Ask</name>
        <quickActionParametersTranslation>
            <name>User Utterance</name>
            <value xsi:nil="true" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"/>
        </quickActionParametersTranslation>
    </quickActions>
</CustomObjectTranslation>
"#,
    ),
    (
        "prefix declared on the root",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomObjectTranslation xmlns="http://soap.sforce.com/2006/04/metadata" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <quickActions>
        <label>Preguntar</label>
        <name>Ask</name>
        <quickActionParametersTranslation>
            <name>User Utterance</name>
            <value xsi:nil="true"/>
        </quickActionParametersTranslation>
    </quickActions>
</CustomObjectTranslation>
"#,
    ),
];

#[test]
fn a_nil_value_of_a_quick_action_parameter_is_written_back_as_nil() {
    for (path, xml) in NIL_TRANSLATIONS {
        let parsed = CustomObjectTranslation::from_metadata_xml(xml)
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let parameters = parsed
            .quick_actions
            .iter()
            .flat_map(|action| action.quick_action_parameters_translation.iter().flatten())
            .collect::<Vec<_>>();
        assert_eq!(parameters.len(), 1, "{path}");
        let value = parameters[0].value.as_ref().expect("the value is read");
        assert!(value.is_nil(), "{path}: {value:?}");

        let written = parsed
            .to_metadata_xml()
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            written.matches("xsi:nil=\"true\"").count(),
            xml.matches("xsi:nil=\"true\"").count(),
            "{path}: {written}"
        );
        assert_eq!(
            CustomObjectTranslation::from_metadata_xml(&written).expect("reads back"),
            parsed,
            "{path}"
        );
    }
}

/// A translation with one quick action that has one parameter, whose `value` is `value`.
fn translation_with(value: Option<XsiValue>, label: &str) -> CustomObjectTranslation {
    let parameter = QuickActionParametersTranslation {
        name: "p".to_owned(),
        value,
    };
    let action = QuickActionTranslation {
        label: label.to_owned(),
        name: "a".to_owned(),
        quick_action_parameters_translation: Some(vec![parameter]),
        ..Default::default()
    };
    CustomObjectTranslation {
        quick_actions: vec![action],
        ..Default::default()
    }
}

const ROOT: &str = "<CustomObjectTranslation xmlns=\"http://soap.sforce.com/2006/04/metadata\"";

/// The start tag of the root element of `xml`, without its closing `>` or `/>`.
fn root_tag(xml: &str) -> &str {
    let line = xml
        .lines()
        .nth(1)
        .expect("a root element on the second line");
    let tag = line.split_once('>').map_or(line, |(tag, _)| tag);
    tag.trim_end_matches('/')
}

#[test]
fn a_translation_with_no_xsi_attribute_declares_no_namespace() {
    let written = translation_with(None, "label")
        .to_metadata_xml()
        .expect("writes");
    assert_eq!(root_tag(&written), ROOT, "{written}");
    let written = CustomObjectTranslation::default()
        .to_metadata_xml()
        .expect("writes");
    assert_eq!(root_tag(&written), ROOT, "{written}");
}

#[test]
fn a_nil_value_makes_the_translation_declare_the_xsi_namespace_only() {
    let translation = translation_with(Some(XsiValue::new().with_xsi_nil("true")), "label");
    let written = translation.to_metadata_xml().expect("writes");
    let root = format!("<CustomObjectTranslation xmlns=\"{METADATA}\" xmlns:xsi=\"{XSI}\"");
    assert_eq!(root_tag(&written), root, "{written}");
    assert!(written.contains("<value xsi:nil=\"true\"/>"), "{written}");
    assert_eq!(
        CustomObjectTranslation::from_metadata_xml(&written).expect("reads back"),
        translation
    );
}

#[test]
fn an_xsd_typed_value_makes_the_translation_declare_both_namespaces() {
    let value = XsiValue::new().with_xsi_type("xsd:string").with_text("x");
    let translation = translation_with(Some(value), "label");
    let written = translation.to_metadata_xml().expect("writes");
    let root = format!(
        "<CustomObjectTranslation xmlns=\"{METADATA}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\""
    );
    assert_eq!(root_tag(&written), root, "{written}");
    assert_eq!(
        CustomObjectTranslation::from_metadata_xml(&written).expect("reads back"),
        translation
    );
}

#[test]
fn text_that_looks_like_an_xsi_attribute_declares_no_namespace() {
    let label = "xsi:nil=\"true\" xsi:type=\"xsd:string\"";
    let translation = translation_with(None, label);
    let written = translation.to_metadata_xml().expect("writes");
    assert_eq!(root_tag(&written), ROOT, "{written}");
    assert_eq!(
        CustomObjectTranslation::from_metadata_xml(&written).expect("reads back"),
        translation
    );
}

/// An org writes a record without values with the metadata namespace alone.
#[test]
fn a_custom_metadata_record_with_no_values_declares_neither_namespace() {
    let written = CustomMetadata::default().to_metadata_xml().expect("writes");
    let root = format!("<CustomMetadata xmlns=\"{METADATA}\"");
    assert_eq!(root_tag(&written), root, "{written}");
}
