//! A list of enum values reads each item from the text of its element and writes one element per
//! item, as a single enum field does.

use busbar_sf_types::common::{FormFactor, ReportSummaryType};
use busbar_sf_types::metadata::applications::CustomApplication;
use busbar_sf_types::metadata::reports::{Report, ReportColumn, ReportFormat};
use busbar_sf_types::traits::XmlSerializable;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}">
    {body}
</{root}>"#
    )
}

/// A `Report` whose single column holds `column`.
fn report(column: &str) -> String {
    document("Report", &format!("<columns>{column}</columns>"))
}

fn parse_column(column: &str) -> ReportColumn {
    let mut report = Report::from_metadata_xml(&report(column))
        .unwrap_or_else(|error| panic!("{column:?}: {error}"));
    assert_eq!(report.columns.len(), 1, "{column:?}");
    report.columns.remove(0)
}

#[test]
fn no_items_is_an_empty_list() {
    let column = parse_column("<field>X</field>");
    assert!(column.aggregate_types.is_empty());
    assert_eq!(column.field, "X");
}

#[test]
fn one_item_is_a_list_of_one() {
    let column = parse_column("<aggregateTypes>Sum</aggregateTypes><field>X</field>");
    assert_eq!(column.aggregate_types, [ReportSummaryType::Sum]);
    assert_eq!(column.field, "X");
}

#[test]
fn several_items_keep_their_order() {
    let column = parse_column(
        "<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>\
         <aggregateTypes>Maximum</aggregateTypes><field>X</field>",
    );
    assert_eq!(
        column.aggregate_types,
        [
            ReportSummaryType::Sum,
            ReportSummaryType::Average,
            ReportSummaryType::Maximum
        ]
    );
}

/// The elements of the parent before and after the items still parse.
#[test]
fn items_between_other_elements_are_read_with_them() {
    let column = parse_column(
        "<isExtendedColumn>true</isExtendedColumn>\
         <aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>\
         <aggregateTypes>Minimum</aggregateTypes>\
         <field>X</field><showChanges>false</showChanges>",
    );
    assert_eq!(
        column.aggregate_types,
        [
            ReportSummaryType::Sum,
            ReportSummaryType::Average,
            ReportSummaryType::Minimum
        ]
    );
    assert_eq!(column.field, "X");
    assert_eq!(column.is_extended_column, Some(true));
    assert_eq!(column.show_changes, Some(false));
}

#[test]
fn the_list_on_a_second_column_is_read_separately() {
    let xml = document(
        "Report",
        "<columns><aggregateTypes>Sum</aggregateTypes><field>A</field></columns>\
         <columns><field>B</field></columns>\
         <columns><aggregateTypes>Average</aggregateTypes><field>C</field></columns>",
    );
    let parsed = Report::from_metadata_xml(&xml).expect("a valid document");
    let lists: Vec<&[ReportSummaryType]> = parsed
        .columns
        .iter()
        .map(|column| column.aggregate_types.as_slice())
        .collect();
    assert_eq!(
        lists,
        [
            &[ReportSummaryType::Sum][..],
            &[][..],
            &[ReportSummaryType::Average][..]
        ]
    );
}

#[test]
fn an_unknown_variant_is_an_error() {
    let xml = report(
        "<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Mean</aggregateTypes><field>X</field>",
    );
    let error = Report::from_metadata_xml(&xml).expect_err("Mean is not a variant");
    assert_eq!(error.to_string(), "the document does not deserialize");
    let cause = std::error::Error::source(&error).expect("the cause is the source");
    assert!(cause.to_string().contains("Mean"), "{cause}");
}

/// The element's name is not mistaken for the item.
#[test]
fn the_element_name_is_not_a_variant() {
    let xml = report("<aggregateTypes>aggregateTypes</aggregateTypes><field>X</field>");
    assert!(Report::from_metadata_xml(&xml).is_err());
}

#[test]
fn an_empty_item_is_an_error() {
    for item in [
        "<aggregateTypes></aggregateTypes>",
        "<aggregateTypes/>",
        "<aggregateTypes>  </aggregateTypes>",
    ] {
        let xml = report(&format!(
            "<aggregateTypes>Sum</aggregateTypes>{item}<field>X</field>"
        ));
        assert!(Report::from_metadata_xml(&xml).is_err(), "{item:?}");
    }
}

/// An enum value is not trimmed, for a list item as for a single field.
#[test]
fn an_item_is_not_trimmed() {
    let xml = report("<aggregateTypes> Sum </aggregateTypes><field>X</field>");
    assert!(Report::from_metadata_xml(&xml).is_err());
}

#[test]
fn a_list_is_written_as_one_element_per_item() {
    let xml = report(
        "<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>\
         <field>X</field>",
    );
    let parsed = Report::from_metadata_xml(&xml).expect("a valid document");
    let written = parsed.to_metadata_xml().expect("a writable report");
    assert!(
        written.contains(
            "<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>"
        ),
        "{written}"
    );
    let reparsed = Report::from_metadata_xml(&written).expect("the written document parses");
    assert_eq!(reparsed, parsed);
}

#[test]
fn an_empty_list_writes_no_element() {
    let parsed = Report::from_metadata_xml(&report("<field>X</field>")).expect("valid");
    let written = parsed.to_metadata_xml().expect("a writable report");
    assert!(!written.contains("aggregateTypes"), "{written}");
}

#[test]
fn a_list_on_another_type_is_read_and_written() {
    let xml = document(
        "CustomApplication",
        "<label>L</label><formFactors>Small</formFactors><formFactors>Large</formFactors>\
         <description>D</description>",
    );
    let parsed = CustomApplication::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(parsed.form_factors, [FormFactor::Small, FormFactor::Large]);
    assert_eq!(parsed.label.as_deref(), Some("L"));
    let written = parsed.to_metadata_xml().expect("a writable application");
    assert!(
        written.contains("<formFactors>Small</formFactors><formFactors>Large</formFactors>"),
        "{written}"
    );
    let reparsed = CustomApplication::from_metadata_xml(&written).expect("parses");
    assert_eq!(reparsed, parsed);
}

#[test]
fn a_single_enum_field_still_reads_its_text() {
    let xml = document("Report", "<format>Summary</format>");
    let parsed = Report::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(parsed.format, ReportFormat::Summary);
}

/// JSON carries the list as an array of strings, as it always has.
#[test]
fn json_is_an_array_of_strings() {
    let column = ReportColumn {
        aggregate_types: vec![ReportSummaryType::Sum, ReportSummaryType::Average],
        field: "X".to_owned(),
        ..ReportColumn::default()
    };
    let value = serde_json::to_value(&column).expect("serializes");
    assert_eq!(
        value["aggregateTypes"],
        serde_json::json!(["Sum", "Average"])
    );
    let back: ReportColumn = serde_json::from_value(value).expect("deserializes");
    assert_eq!(back, column);

    let application: CustomApplication =
        serde_json::from_str(r#"{"formFactors":["Small","Large"]}"#).expect("deserializes");
    assert_eq!(
        application.form_factors,
        [FormFactor::Small, FormFactor::Large]
    );
    let value = serde_json::to_value(&application).expect("serializes");
    assert_eq!(value["formFactors"], serde_json::json!(["Small", "Large"]));
}

#[test]
fn json_still_refuses_an_unknown_variant() {
    let result = serde_json::from_str::<ReportColumn>(r#"{"aggregateTypes":["Mean"]}"#);
    assert!(result.is_err());
}
