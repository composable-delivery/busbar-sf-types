//! A list of enum values reads each item from the text of its element and writes one element per
//! item, as a single enum field does. A value that is not declared, empty text included, is an
//! error: of a document, one that holds the path of the element, the text and the enum that
//! declares the values, and of JSON, one whose message holds the text and lists the declared
//! values.

use busbar_sf_types::common::{FormFactor, ReportSummaryType};
use busbar_sf_types::declared_enum::DeclaredEnum;
use busbar_sf_types::descriptor::UndeclaredValue;
use busbar_sf_types::metadata::applications::CustomApplication;
use busbar_sf_types::metadata::reports::{Report, ReportColumn, ReportFormat};
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use std::error::Error;
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// A report whose third column states two summary types and whose format is `Summary`.
const FLOW_SCREEN_REPORT: &str =
    "retrieved/68.0/reports/unfiled$public/flow_screen_prebuilt_report.report";

/// A report whose fourth column states one summary type and whose others state none.
const INDIVIDUAL_CONTACTS_REPORT: &str =
    "retrieved/68.0/reports/NPSP_Health_Check/Individual_Contacts_by_Account_Type.report";

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}">
    {body}
</{root}>"#
    )
}

/// A `Report` whose single column holds `column`, with the `format` a report must state.
fn report(column: &str) -> String {
    document(
        "Report",
        &format!("<columns>{column}</columns><format>Tabular</format>"),
    )
}

fn parse_column(column: &str) -> ReportColumn {
    let mut report = Report::from_metadata_xml(&report(column))
        .unwrap_or_else(|error| panic!("{column:?}: {error}"));
    assert_eq!(report.columns.len(), 1, "{column:?}");
    report.columns.remove(0)
}

/// The one undeclared value a `Report` whose single column holds `column` is refused for.
fn column_refusal(column: &str) -> UndeclaredValue {
    refusal(Report::from_metadata_xml(&report(column)), column)
}

/// The one undeclared value a read of `what` is refused for. The message of the refusal lists
/// the path of the element and holds nothing of its text.
fn refusal<T: std::fmt::Debug>(result: Result<T, XmlError>, what: &str) -> UndeclaredValue {
    let error = result.expect_err(what);
    assert!(error.source().is_none(), "{what:?}: {error:?}");
    let message = error.to_string();
    match error {
        XmlError::UndeclaredValues(mut values) if values.len() == 1 => {
            let value = values.remove(0);
            assert_eq!(
                message,
                format!(
                    "the document holds enum values the type does not declare, in: {}",
                    value.path()
                ),
                "{what:?}"
            );
            value
        }
        other => panic!("{what:?}: not refused for one undeclared value: {other:?}"),
    }
}

/// Asserts that `value` says `text`, in the element at `path`, is not a value of the enum `T`:
/// it holds the path, the text and the enum, whose declared values are every value `T`
/// declares.
fn assert_undeclared_value<T: DeclaredEnum>(value: &UndeclaredValue, path: &str, text: &str) {
    assert_eq!(value.path(), path, "{text:?}");
    assert_eq!(value.text(), text);
    assert!(!T::DECLARED.is_empty());
    assert_eq!(value.enum_type().declared_values(), T::DECLARED, "{text:?}");
}

/// Asserts that the message of a JSON read says `text` is not a value of the enum `T`: it holds
/// the text and every value `T` declares.
fn assert_names_undeclared<T: DeclaredEnum>(message: &str, text: &str) {
    assert!(
        message.contains(&format!("unknown variant `{text}`, expected one of ")),
        "{text:?}: {message}"
    );
    assert!(!T::DECLARED.is_empty());
    for declared in T::DECLARED {
        assert!(
            message.contains(&format!("`{declared}`")),
            "{text:?}: {declared} is not in: {message}"
        );
    }
}

#[test]
fn no_items_is_an_empty_list() {
    let xml = fs::read_to_string(fixture_path(INDIVIDUAL_CONTACTS_REPORT))
        .expect("the fixture is readable");
    let report = Report::from_metadata_xml(&xml).expect("a valid document");
    let column = &report.columns[0];
    assert!(column.aggregate_types.is_empty());
    assert_eq!(column.field, "FIRST_NAME");
}

#[test]
fn one_item_is_a_list_of_one() {
    let xml = fs::read_to_string(fixture_path(INDIVIDUAL_CONTACTS_REPORT))
        .expect("the fixture is readable");
    let report = Report::from_metadata_xml(&xml).expect("a valid document");
    let column = &report.columns[3];
    assert_eq!(column.aggregate_types, [ReportSummaryType::Sum]);
    assert_eq!(column.field, "Account.npe01__SYSTEMIsIndividual__c");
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
         <columns><aggregateTypes>Average</aggregateTypes><field>C</field></columns>\
         <format>Tabular</format>",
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

/// The path of an item of the one column of [`report`].
const ITEM_PATH: &str = "Report/columns/aggregateTypes";

/// An item that is not a declared value is an error that holds its path, its text and the
/// enum that declares the values, whatever the items around it.
#[test]
fn an_undeclared_item_is_an_error_that_holds_it_and_the_enum_that_declares_the_values() {
    let value = column_refusal(
        "<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Mean</aggregateTypes><field>X</field>",
    );
    assert_undeclared_value::<ReportSummaryType>(&value, ITEM_PATH, "Mean");
}

/// The element's name is not mistaken for the item: the item is the element's text.
#[test]
fn the_element_name_is_not_a_variant() {
    let column = parse_column("<aggregateTypes>Average</aggregateTypes><field>X</field>");
    assert_eq!(column.aggregate_types, [ReportSummaryType::Average]);
    let value = column_refusal("<aggregateTypes>aggregateTypes</aggregateTypes><field>X</field>");
    assert_undeclared_value::<ReportSummaryType>(&value, ITEM_PATH, "aggregateTypes");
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

/// An enum value is not trimmed, for a list item as for a single field: padded text is not the
/// declared value it pads.
#[test]
fn an_item_is_not_trimmed() {
    let value = column_refusal("<aggregateTypes> Sum </aggregateTypes><field>X</field>");
    assert_undeclared_value::<ReportSummaryType>(&value, ITEM_PATH, " Sum ");
}

#[test]
fn a_list_is_written_as_one_element_per_item() {
    let xml =
        fs::read_to_string(fixture_path(FLOW_SCREEN_REPORT)).expect("the fixture is readable");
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
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/reports/unfiled$public/Top_level_report_cZJ.report",
    ))
    .expect("the fixture is readable");
    let parsed = Report::from_metadata_xml(&xml).expect("valid");
    assert!(!parsed.columns.is_empty());
    let written = parsed.to_metadata_xml().expect("a writable report");
    assert!(!written.contains("aggregateTypes"), "{written}");
}

#[test]
fn a_list_on_another_type_is_read_and_written() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/applications/standard__LightningSales.app",
    ))
    .expect("the fixture is readable");
    let parsed = CustomApplication::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(
        parsed.form_factors,
        [FormFactor::Small, FormFactor::Medium, FormFactor::Large]
    );
    assert_eq!(parsed.label.as_deref(), Some("Sales"));
    let written = parsed.to_metadata_xml().expect("a writable application");
    assert!(
        written.contains(
            "<formFactors>Small</formFactors><formFactors>Medium</formFactors>\
             <formFactors>Large</formFactors>"
        ),
        "{written}"
    );
    let reparsed = CustomApplication::from_metadata_xml(&written).expect("parses");
    assert_eq!(reparsed, parsed);
}

#[test]
fn a_single_enum_field_still_reads_its_text() {
    let xml =
        fs::read_to_string(fixture_path(FLOW_SCREEN_REPORT)).expect("the fixture is readable");
    let parsed = Report::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(parsed.format, ReportFormat::Summary);
}

/// Every declared value reads to its own variant, in XML and in JSON, and is written as its
/// text.
#[test]
fn every_declared_value_reads_to_its_own_variant() {
    assert!(!ReportFormat::DECLARED.is_empty());
    for text in ReportFormat::DECLARED {
        let xml = document("Report", &format!("<format>{text}</format>"));
        let parsed = Report::from_metadata_xml(&xml).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(ReportFormat::declared(text), Some(parsed.format), "{text}");
        assert_eq!(parsed.format.as_str(), *text);
        let written = parsed.to_metadata_xml().expect("a writable report");
        assert!(
            written.contains(&format!("<format>{text}</format>")),
            "{written}"
        );

        let json: ReportFormat =
            serde_json::from_value(serde_json::json!(text)).expect("deserializes");
        assert_eq!(json, parsed.format, "{text}");
        assert_eq!(
            serde_json::to_value(json).expect("serializes"),
            serde_json::json!(text)
        );
    }
}

/// A single enum field refuses a value it does not declare, in XML and in JSON. The error of
/// the XML read holds the path of the element, the exact text, references resolved, and the
/// enum that declares the values; the message of the JSON read holds the text and lists the
/// declared values.
#[test]
fn a_single_enum_field_refuses_an_undeclared_value_and_names_it() {
    let text = "Matrix & Pivot <2027>";
    let escaped = "Matrix &amp; Pivot &lt;2027&gt;";
    let xml = document("Report", &format!("<format>{escaped}</format>"));
    let value = refusal(Report::from_metadata_xml(&xml), text);
    assert_undeclared_value::<ReportFormat>(&value, "Report/format", text);

    let message = serde_json::from_value::<ReportFormat>(serde_json::json!(text))
        .expect_err(text)
        .to_string();
    assert_eq!(
        message,
        "unknown variant `Matrix & Pivot <2027>`, expected one of \
         `MultiBlock`, `Matrix`, `Summary`, `Tabular`"
    );
    assert_names_undeclared::<ReportFormat>(&message, text);
}

/// A `match` with an arm for each declared value and no wildcard: it compiles only while the
/// enum has no other variant.
#[test]
fn a_match_on_the_declared_values_is_exhaustive() {
    for text in ReportFormat::DECLARED {
        let format = ReportFormat::declared(text).expect("a declared value");
        let matched = match format {
            ReportFormat::MultiBlock => "MultiBlock",
            ReportFormat::Matrix => "Matrix",
            ReportFormat::Summary => "Summary",
            ReportFormat::Tabular => "Tabular",
        };
        assert_eq!(matched, *text);
    }
}

/// Empty or whitespace-only text is not a value of a required enum field: it is an error.
#[test]
fn a_single_enum_field_refuses_empty_text() {
    for format in ["<format></format>", "<format/>", "<format>  </format>"] {
        let xml = document("Report", format);
        let result = Report::from_metadata_xml(&xml);
        assert!(result.is_err(), "{format:?}: {result:?}");
    }
    for text in ["", "  "] {
        let result = serde_json::from_value::<ReportFormat>(serde_json::json!(text));
        assert!(result.is_err(), "{text:?}: {result:?}");
    }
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
fn json_refuses_an_undeclared_item_and_names_it() {
    let message = serde_json::from_str::<ReportColumn>(r#"{"aggregateTypes":["Sum","Mean"]}"#)
        .expect_err("`Mean` is not declared")
        .to_string();
    assert_names_undeclared::<ReportSummaryType>(&message, "Mean");
}

#[test]
fn json_refuses_an_empty_or_blank_item() {
    for item in ["", " ", "\n\t"] {
        let json = serde_json::json!({ "aggregateTypes": ["Sum", item] });
        let result = serde_json::from_value::<ReportColumn>(json);
        assert!(result.is_err(), "{item:?}: {result:?}");
    }
}
