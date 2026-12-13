//! A document read into the typed struct and written back is the same document: an element
//! that states `xsi:nil` keeps the attribute, and nothing is turned into a value it did not
//! have.

use busbar_sf_types::metadata::reports::Report;
use busbar_sf_types::traits::XmlSerializable;

const METADATA: &str = "http://soap.sforce.com/2006/04/metadata";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// A report with one block whose `blockId` is `block_id`.
fn report(block_id: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Report xmlns="{METADATA}" xmlns:xsi="{XSI}">
    <blockInfo>
        {block_id}
        <joinTable>a</joinTable>
    </blockInfo>
    <format>MultiBlock</format>
    <name>R</name>
    <reportType>Opportunity</reportType>
</Report>"#
    )
}

fn written(block_id: &str) -> String {
    Report::from_metadata_xml(&report(block_id))
        .unwrap_or_else(|error| panic!("{block_id}: {error}"))
        .to_metadata_xml()
        .unwrap_or_else(|error| panic!("{block_id}: {error}"))
}

#[test]
fn a_nil_block_id_is_written_back_as_nil() {
    let xml = written(r#"<blockId xsi:nil="true"/>"#);
    assert!(xml.contains(r#"<blockId xsi:nil="true"/>"#), "{xml}");
    assert!(xml.contains(r#"xmlns:xsi="#), "{xml}");
}

#[test]
fn a_nil_block_id_is_not_a_block_id_of_empty_text() {
    let nil = Report::from_metadata_xml(&report(r#"<blockId xsi:nil="true"/>"#)).expect("reads");
    let empty = Report::from_metadata_xml(&report("<blockId/>")).expect("reads");
    assert_ne!(nil, empty);
}

#[test]
fn a_block_id_with_text_is_written_back_unchanged() {
    let xml = written("<blockId>B1</blockId>");
    assert!(xml.contains("<blockId>B1</blockId>"), "{xml}");
}

#[test]
fn a_written_nil_block_id_reads_back_as_the_same_report() {
    let first = Report::from_metadata_xml(&report(r#"<blockId xsi:nil="true"/>"#)).expect("reads");
    let again =
        Report::from_metadata_xml(&first.to_metadata_xml().expect("writes")).expect("reads");
    assert_eq!(first, again);
}
