//! A list whose items have other elements of the same parent between them is read in full, in
//! document order. The Metadata API does not promise the order of a parent's elements.

use busbar_sf_types::common::ReportSummaryType;
use busbar_sf_types::metadata::permissions::{PermissionSet, PermissionSetGroup};
use busbar_sf_types::metadata::reports::Report;
use busbar_sf_types::traits::{XmlSerializable, SEPARATED_LIST_MAX_EVENTS};

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}">
    {body}
</{root}>"#
    )
}

#[test]
fn structs_separated_by_another_element() {
    let xml = document(
        "PermissionSet",
        "<fieldPermissions><editable>true</editable><field>Account.A</field></fieldPermissions>\
         <label>L</label>\
         <fieldPermissions><editable>false</editable><field>Account.B</field></fieldPermissions>\
         <description>D</description>\
         <fieldPermissions><editable>true</editable><field>Account.C</field></fieldPermissions>",
    );
    let set = PermissionSet::from_metadata_xml(&xml).expect("a valid document");
    let fields: Vec<(&str, bool)> = set
        .field_permissions
        .iter()
        .map(|permission| (permission.field.as_str(), permission.editable))
        .collect();
    assert_eq!(
        fields,
        [
            ("Account.A", true),
            ("Account.B", false),
            ("Account.C", true)
        ]
    );
    assert_eq!(set.label, "L");
    assert_eq!(set.description.as_deref(), Some("D"));
}

#[test]
fn strings_separated_by_another_element() {
    let xml = document(
        "PermissionSetGroup",
        "<permissionSets>One</permissionSets>\
         <label>L</label>\
         <permissionSets>Two</permissionSets>\
         <status>Updated</status>\
         <permissionSets>Three</permissionSets>",
    );
    let group = PermissionSetGroup::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(group.permission_sets, ["One", "Two", "Three"]);
    assert_eq!(group.label, "L");
    assert_eq!(group.status.as_deref(), Some("Updated"));
}

#[test]
fn enums_separated_by_another_element() {
    let xml = document(
        "Report",
        "<columns>\
         <aggregateTypes>Sum</aggregateTypes><field>X</field>\
         <aggregateTypes>Average</aggregateTypes>\
         <showChanges>false</showChanges>\
         <aggregateTypes>Maximum</aggregateTypes>\
         </columns>\
         <format>Tabular</format>",
    );
    let report = Report::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(report.columns.len(), 1);
    let column = &report.columns[0];
    assert_eq!(
        column.aggregate_types,
        [
            ReportSummaryType::Sum,
            ReportSummaryType::Average,
            ReportSummaryType::Maximum
        ]
    );
    assert_eq!(column.field, "X");
    assert_eq!(column.show_changes, Some(false));
}

#[test]
fn two_lists_of_one_parent_interleaved() {
    let xml = document(
        "PermissionSet",
        "<fieldPermissions><field>Account.A</field></fieldPermissions>\
         <objectPermissions><object>Account</object></objectPermissions>\
         <fieldPermissions><field>Account.B</field></fieldPermissions>\
         <objectPermissions><object>Contact</object></objectPermissions>\
         <fieldPermissions><field>Account.C</field></fieldPermissions>\
         <objectPermissions><object>Lead</object></objectPermissions>",
    );
    let set = PermissionSet::from_metadata_xml(&xml).expect("a valid document");
    let fields: Vec<&str> = set
        .field_permissions
        .iter()
        .map(|permission| permission.field.as_str())
        .collect();
    let objects: Vec<&str> = set
        .object_permissions
        .iter()
        .map(|permission| permission.object.as_str())
        .collect();
    assert_eq!(fields, ["Account.A", "Account.B", "Account.C"]);
    assert_eq!(objects, ["Account", "Contact", "Lead"]);
}

const FIELD_ITEM: &str = "<fieldPermissions><field>Account.A</field></fieldPermissions>";

/// A `PermissionSet` whose two `fieldPermissions` items have `padding` between them, each
/// `<pad/>` being two events.
fn set_with_padding(padding: usize) -> String {
    let between = "<pad/>".repeat(padding);
    document(
        "PermissionSet",
        &format!("{FIELD_ITEM}{between}{FIELD_ITEM}"),
    )
}

#[test]
fn more_events_between_two_items_than_the_limit_is_an_error() {
    let xml = set_with_padding(SEPARATED_LIST_MAX_EVENTS / 2 + 1);
    let error = PermissionSet::from_metadata_xml(&xml).expect_err("over the limit");
    let cause = std::error::Error::source(&error).expect("the parser's error is the source");
    assert!(cause.to_string().contains("limit exceeded"), "{cause}");
}

#[test]
fn fewer_events_between_two_items_than_the_limit_parses() {
    let set = PermissionSet::from_metadata_xml(&set_with_padding(3_000)).expect("under the limit");
    assert_eq!(set.field_permissions.len(), 2);
}

#[test]
fn adjacent_items_are_not_limited_by_the_limit() {
    // Five events per item, so the document has more than twice the limit.
    let items = FIELD_ITEM.repeat(SEPARATED_LIST_MAX_EVENTS * 2 / 5 + 1);
    let set = PermissionSet::from_metadata_xml(&document("PermissionSet", &items))
        .expect("adjacent items hold no events");
    assert_eq!(
        set.field_permissions.len(),
        SEPARATED_LIST_MAX_EVENTS * 2 / 5 + 1
    );
}
