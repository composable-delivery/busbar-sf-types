//! A list whose items have other elements of the same parent between them is read in full: the
//! items of one list are in the order they have in the document. The Metadata API does not
//! promise the order of a parent's elements. A field that is not a list and comes up twice is
//! refused. No bound limits what lies between two items, because the elements between them are
//! read in the same pass and not held.

use busbar_sf_types::common::ReportSummaryType;
use busbar_sf_types::metadata::permissions::{PermissionSet, PermissionSetGroup};
use busbar_sf_types::metadata::reports::Report;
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

/// The number of elements between two items in the tests below. No number of them is refused,
/// so the size is chosen for the time the tests take: this many parse in milliseconds, and are
/// far more than any real document puts between two items of one list.
const ELEMENTS_BETWEEN: usize = 50_000;

/// An item of another list of a `PermissionSet`, which stands between two `fieldPermissions`
/// items in the tests below.
const OTHER_ITEM: &str = "<objectPermissions><object>Account</object></objectPermissions>";

/// A `PermissionSet` whose two `fieldPermissions` items have `padding` elements between them.
fn set_with_padding(padding: usize) -> String {
    let between = OTHER_ITEM.repeat(padding);
    document(
        "PermissionSet",
        &format!("{FIELD_ITEM}{between}{FIELD_ITEM}"),
    )
}

#[test]
fn many_elements_between_two_items_are_read() {
    let set = PermissionSet::from_metadata_xml(&set_with_padding(ELEMENTS_BETWEEN))
        .expect("no bound limits the elements between two items");
    assert_eq!(set.field_permissions.len(), 2);
    assert_eq!(set.object_permissions.len(), ELEMENTS_BETWEEN);
}

#[test]
fn many_items_that_are_adjacent_are_read_in_order() {
    let count = 100_000;
    let items: String = (0..count)
        .map(|n| format!("<fieldPermissions><field>Account.F{n}</field></fieldPermissions>"))
        .collect();
    let set = PermissionSet::from_metadata_xml(&document("PermissionSet", &items))
        .expect("adjacent items");
    let fields: Vec<&str> = set
        .field_permissions
        .iter()
        .map(|permission| permission.field.as_str())
        .collect();
    let expected: Vec<String> = (0..count).map(|n| format!("Account.F{n}")).collect();
    assert_eq!(fields, expected);
}

#[test]
fn runs_of_items_between_many_elements_keep_the_document_order() {
    let run = |object: &str| {
        format!(
            "<fieldPermissions><field>{object}.F1</field></fieldPermissions>\
             <fieldPermissions><field>{object}.F2</field></fieldPermissions>"
        )
    };
    let between = OTHER_ITEM.repeat(ELEMENTS_BETWEEN);
    let xml = document(
        "PermissionSet",
        &format!("{}{between}{}{between}{}", run("A"), run("B"), run("C")),
    );
    let set = PermissionSet::from_metadata_xml(&xml).expect("three runs");
    assert_eq!(set.object_permissions.len(), 2 * ELEMENTS_BETWEEN);
    let fields: Vec<&str> = set
        .field_permissions
        .iter()
        .map(|permission| permission.field.as_str())
        .collect();
    assert_eq!(fields, ["A.F1", "A.F2", "B.F1", "B.F2", "C.F1", "C.F2"]);
}

#[test]
fn a_field_that_is_not_a_list_and_comes_up_twice_is_an_error() {
    for xml in [
        document("PermissionSet", "<label>One</label><label>Two</label>"),
        document(
            "PermissionSet",
            "<label>One</label><description>D</description><label>Two</label>",
        ),
    ] {
        let error = PermissionSet::from_metadata_xml(&xml).expect_err("a repeated label");
        let cause = std::error::Error::source(&error).expect("the parser's error is the source");
        assert!(
            cause.to_string().contains("duplicate field `label`"),
            "{cause}"
        );
    }
}
