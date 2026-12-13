//! `nil_required_elements` and the refusal of the strict parse, against inline metadata
//! documents.
//!
//! Where a test states what a typed read does with the same document, it reads the document
//! too, so the function and the reader cannot drift apart unnoticed.

use busbar_sf_types::descriptor::{nil_required_elements, Described, TypeDescriptor};
use busbar_sf_types::dyn_component::{
    parse_component, parse_component_strict, ParseComponentError,
};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::custommetadata::CustomMetadata;
use busbar_sf_types::traits::XmlSerializable;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}" xmlns:xsi="{XSI}">
    {body}
</{root}>"#
    )
}

fn paths(descriptor: &'static TypeDescriptor, xml: &str) -> Vec<String> {
    nil_required_elements(descriptor, xml)
        .expect("the document is well-formed")
        .iter()
        .map(|element| element.path().to_owned())
        .collect()
}

/// A record whose value names its field with a nil element: `field` is a required string.
fn record_with_nil_field() -> String {
    document(
        "CustomMetadata",
        r#"<label>L</label>
    <values>
        <field xsi:nil="true"/>
        <value xsi:nil="true"/>
    </values>"#,
    )
}

#[test]
fn a_nil_required_string_is_reported_and_an_xsi_value_is_not() {
    let xml = record_with_nil_field();
    assert_eq!(
        paths(CustomMetadata::DESCRIPTOR, &xml),
        ["CustomMetadata/values/field"]
    );
}

/// What the report guards against: the reader takes the nil string for an empty one.
#[test]
fn a_typed_read_takes_a_nil_required_string_for_an_empty_string() {
    let record = CustomMetadata::from_metadata_xml(&record_with_nil_field()).expect("reads");
    assert_eq!(record.values.len(), 1);
    assert_eq!(record.values[0].field, "");
}

#[test]
fn the_strict_parse_refuses_a_nil_required_element_and_the_lenient_parse_does_not() {
    let xml = record_with_nil_field();
    let Err(ParseComponentError::NilRequired(elements)) =
        parse_component_strict("CustomMetadata", &xml)
    else {
        panic!("the strict parse refuses a nil required element");
    };
    assert_eq!(elements.len(), 1);
    assert_eq!(elements[0].path(), "CustomMetadata/values/field");
    assert!(parse_component("CustomMetadata", &xml).is_ok());
}

#[test]
fn the_message_lists_the_paths() {
    let error = parse_component_strict("CustomMetadata", &record_with_nil_field())
        .expect_err("the document is refused");
    assert_eq!(
        error.to_string(),
        "the document states xsi:nil for elements the type requires a value of: \
         CustomMetadata/values/field"
    );
}

#[test]
fn a_nil_required_number_is_reported() {
    let xml = document("ApexClass", r#"<apiVersion xsi:nil="true"/>"#);
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexClass/apiVersion"]);
}

#[test]
fn a_nil_optional_element_is_not_reported_and_reads_as_none() {
    let xml = document(
        "ApexClass",
        r#"<apiVersion>66.0</apiVersion>
    <status xsi:nil="true"/>"#,
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), [""; 0]);
    let class = ApexClass::from_metadata_xml(&xml).expect("reads");
    assert_eq!(class.status, None);
    assert!(parse_component_strict("ApexClass", &xml).is_ok());
}

#[test]
fn a_nil_item_of_a_list_is_reported() {
    let xml = document(
        "ApexClass",
        r#"<apiVersion>66.0</apiVersion>
    <packageVersions xsi:nil="true"/>"#,
    );
    assert_eq!(
        paths(ApexClass::DESCRIPTOR, &xml),
        ["ApexClass/packageVersions"]
    );
}

#[test]
fn nil_stated_false_and_another_attribute_named_nil_are_not_reported() {
    for attribute in [r#"xsi:nil="false""#, r#"nil="true""#] {
        let xml = document(
            "ApexClass",
            &format!("<apiVersion {attribute}>66.0</apiVersion>"),
        );
        assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), [""; 0], "{attribute}");
    }
}

#[test]
fn nil_stated_as_one_is_reported() {
    let xml = document("ApexClass", r#"<apiVersion xsi:nil="1"/>"#);
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexClass/apiVersion"]);
}

/// An undeclared element is reported as undeclared, and nothing of it as nil.
#[test]
fn an_undeclared_element_is_refused_as_undeclared_before_a_nil_one() {
    let xml = document(
        "ApexClass",
        r#"<apiVersion xsi:nil="true"/>
    <notAField xsi:nil="true"/>"#,
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexClass/apiVersion"]);
    assert!(matches!(
        parse_component_strict("ApexClass", &xml),
        Err(ParseComponentError::Undeclared(_))
    ));
}
