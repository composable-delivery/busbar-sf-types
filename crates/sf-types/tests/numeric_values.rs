//! A number the Metadata API schema types is read and written as the kind it gives: `int` as
//! `i32`, `long` as `i64` and `double` as [`Decimal`], which keeps the scale a document wrote.

use std::fs;

use busbar_sf_types::metadata::ai::AIWorksheetTemplate;
use busbar_sf_types::metadata::apex::{ApexClass, ApexComponent};
use busbar_sf_types::metadata::identity::Certificate;
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::Decimal;

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

fn apex_class(api_version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="{NAMESPACE}">
    <apiVersion>{api_version}</apiVersion>
    <status>Active</status>
</ApexClass>"#
    )
}

#[test]
fn a_decimal_is_written_with_the_scale_it_was_read_with() {
    for written in ["53.0", "53", "1.50", "0.10", "66.0"] {
        let class = ApexClass::from_metadata_xml(&apex_class(written))
            .unwrap_or_else(|error| panic!("{written}: {error}"));
        let xml = class.to_metadata_xml().expect("the class is written");
        assert!(
            xml.contains(&format!("<apiVersion>{written}</apiVersion>")),
            "{written}: {xml}"
        );
    }
}

#[test]
fn decimals_with_one_value_and_another_scale_are_equal() {
    let with_scale = ApexClass::from_metadata_xml(&apex_class("53.0")).expect("a valid document");
    let without = ApexClass::from_metadata_xml(&apex_class("53")).expect("a valid document");
    assert_eq!(with_scale, without);
    assert_eq!(
        with_scale.api_version,
        "53.0".parse::<Decimal>().expect("a decimal")
    );
}

#[test]
fn a_decimal_is_not_a_float() {
    let class = ApexClass::from_metadata_xml(&apex_class("0.1")).expect("a valid document");
    assert_eq!(class.api_version.to_string(), "0.1");
    assert!(ApexClass::from_metadata_xml(&apex_class("abc")).is_err());
}

#[test]
fn an_optional_decimal_reads_an_empty_element_as_absent() {
    let component = |element: &str| {
        format!(r#"<ApexComponent xmlns="{NAMESPACE}">{element}<label>L</label></ApexComponent>"#)
    };
    let empty = ApexComponent::from_metadata_xml(&component("<apiVersion></apiVersion>"))
        .expect("an empty element is absent");
    assert_eq!(empty.api_version, None);
    let present = ApexComponent::from_metadata_xml(&component("<apiVersion>59.0</apiVersion>"))
        .expect("a valid document");
    assert_eq!(
        present.api_version,
        Some("59.0".parse().expect("a decimal"))
    );
    let xml = present.to_metadata_xml().expect("the component is written");
    assert!(xml.contains("<apiVersion>59.0</apiVersion>"), "{xml}");
    assert!(ApexComponent::from_metadata_xml(&component("<apiVersion>x</apiVersion>")).is_err());
}

fn certificate(key_size: &str) -> String {
    format!(r#"<Certificate xmlns="{NAMESPACE}"><keySize>{key_size}</keySize></Certificate>"#)
}

#[test]
fn an_int_is_read_and_written_as_an_integer() {
    let parsed = Certificate::from_metadata_xml(&certificate("2048")).expect("a valid document");
    assert_eq!(parsed.key_size, Some(2048));
    let xml = parsed
        .to_metadata_xml()
        .expect("the certificate is written");
    assert!(xml.contains("<keySize>2048</keySize>"), "{xml}");
}

#[test]
fn an_int_refuses_a_decimal_point_and_text() {
    for refused in ["5.0", "abc", "2147483648"] {
        let error = Certificate::from_metadata_xml(&certificate(refused))
            .expect_err(&format!("{refused} is not an i32"));
        assert!(!error.to_string().is_empty(), "{refused}");
    }
}

#[test]
fn a_long_holds_a_value_above_the_largest_int() {
    let above = i64::from(i32::MAX) + 1;
    let xml = format!(
        r#"<AIWorksheetTemplate xmlns="{NAMESPACE}"><usageCount>{above}</usageCount></AIWorksheetTemplate>"#
    );
    let parsed = AIWorksheetTemplate::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(parsed.usage_count, Some(above));
    let written = parsed.to_metadata_xml().expect("the template is written");
    assert!(
        written.contains(&format!("<usageCount>{above}</usageCount>")),
        "{written}"
    );
}

#[test]
fn the_json_of_a_decimal_is_the_string_as_written() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml",
    ))
    .expect("the fixture is readable");
    let class = ApexClass::from_metadata_xml(&xml).expect("a valid document");
    let json = serde_json::to_value(&class).expect("the class serializes");
    assert_eq!(json["apiVersion"], "53.0");
    let back: ApexClass = serde_json::from_value(json).expect("the string is read back");
    assert_eq!(back.api_version.to_string(), "53.0");
    let without_scale: ApexClass = serde_json::from_value(serde_json::json!({
        "apiVersion": "53",
        "status": "Active"
    }))
    .expect("a decimal as text");
    assert_eq!(
        serde_json::to_value(&without_scale).expect("the class serializes")["apiVersion"],
        "53"
    );
}

/// The JSON values of `apiVersion` that the schema of `ApexClass` admits are the ones its
/// deserializer reads.
#[cfg(feature = "schemars")]
#[test]
fn the_schema_of_a_decimal_field_admits_what_the_deserializer_reads() {
    let schema = busbar_sf_types::schema_registry::schema_for_type("ApexClass")
        .expect("the registry has ApexClass");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");
    let mut disagreements = Vec::new();
    let mut not_admitted = Vec::new();
    for value in [
        serde_json::json!("53.0"),
        serde_json::json!(53.0),
        serde_json::json!(53),
        serde_json::json!("abc"),
        serde_json::json!(""),
        serde_json::json!(" 1"),
        serde_json::json!("-1.50"),
        serde_json::json!("1e5"),
        serde_json::json!("1."),
        serde_json::json!(".5"),
        serde_json::json!("+1"),
        serde_json::json!(null),
        serde_json::json!("1_0"),
        serde_json::json!("1.e5"),
        serde_json::json!("."),
        serde_json::json!("-"),
        serde_json::json!("1e+5"),
        serde_json::json!("1E-5"),
        serde_json::json!("00.5"),
        serde_json::json!("-.5"),
        serde_json::json!("1 "),
        serde_json::json!("1e"),
        serde_json::json!("1.5.5"),
        serde_json::json!("--1"),
        serde_json::json!("0x1"),
        serde_json::json!("NaN"),
    ] {
        let document = serde_json::json!({"apiVersion": value, "status": "Active"});
        let admitted = validator.is_valid(&document);
        let read = serde_json::from_value::<ApexClass>(document).is_ok();
        match (admitted, read) {
            (true, false) => disagreements.push(format!("{value}: admitted, not read")),
            (false, true) => not_admitted.push(value.to_string()),
            _ => {}
        }
    }
    // A pattern cannot state every text `Decimal` reads, so the schema may refuse a text the
    // deserializer reads (a digit separator) and never admits one it refuses.
    assert!(disagreements.is_empty(), "{}", disagreements.join("\n"));
    assert_eq!(not_admitted, ["\"1_0\""]);
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_of_a_decimal_field_is_text_with_a_pattern() {
    let schema = busbar_sf_types::schema_registry::schema_for_type("ApexClass")
        .expect("the registry has ApexClass");
    let field = &schema["properties"]["apiVersion"];
    assert_eq!(field["type"], serde_json::json!("string"));
    assert!(field["pattern"].is_string(), "{field}");
    // The schema `schemars` has for `Decimal` also admits a JSON number, which this crate's
    // `Decimal` does not read.
    let decimal = serde_json::to_value(schemars::schema_for!(Decimal)).expect("a schema");
    assert_eq!(decimal["type"], serde_json::json!(["string", "number"]));
}
