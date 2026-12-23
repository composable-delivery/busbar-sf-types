//! `undeclared_values` against inline metadata documents, with every feature enabled.
//!
//! Where a test states what a typed read does with the same text, it reads the document too,
//! so the function and the reader cannot drift apart unnoticed.

use busbar_sf_types::common::ActionOverrideType;
use busbar_sf_types::declared_enum::DeclaredEnum;
use busbar_sf_types::descriptor::{
    catalog, undeclared_elements, undeclared_values, Described, FieldDescriptor, FieldTarget,
    Multiplicity, Presence, TypeDescriptor, TypeKind, TypeRef, UndeclaredValue,
    UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN, UNDECLARED_MAX_REPORTED,
};
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::metadata::objects::{CustomObject, CustomObjectTranslation, Gender};
use busbar_sf_types::metadata::reports::Report;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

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

/// `(path, Rust name of the enum)` of each undeclared value, in the order returned.
fn found(descriptor: &'static TypeDescriptor, xml: &str) -> Vec<(String, &'static str)> {
    undeclared_values(descriptor, xml)
        .expect("the document is well-formed")
        .iter()
        .map(|value| (value.path().to_owned(), value.enum_type().rust_name()))
        .collect()
}

fn paths(descriptor: &'static TypeDescriptor, xml: &str) -> Vec<String> {
    found(descriptor, xml)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

/// An `ApexClass` whose `status` element holds `status`, written as given.
fn apex_class(status: &str) -> String {
    document(
        "ApexClass",
        &format!("<apiVersion>66.0</apiVersion><status>{status}</status>"),
    )
}

/// A `CustomObjectTranslation` whose body is `gender`, an optional enum element.
fn translation(gender: &str) -> String {
    document("CustomObjectTranslation", gender)
}

fn read_gender(xml: &str) -> Option<Gender> {
    CustomObjectTranslation::from_metadata_xml(xml)
        .unwrap_or_else(|error| panic!("{xml}: {error}"))
        .gender
}

/// The undeclared values a typed read that must fail was refused for.
fn refusal<T: std::fmt::Debug>(result: Result<T, XmlError>, what: &str) -> Vec<UndeclaredValue> {
    match result {
        Err(XmlError::UndeclaredValues(values)) => values,
        other => panic!("{what:?}: not refused for undeclared values: {other:?}"),
    }
}

/// Asserts that `refused`, what a typed read was refused for, is the one refusal of `text` as
/// a value of the enum `T`: it holds the text and the enum, whose declared values are every
/// value `T` declares.
fn assert_names_undeclared<T: DeclaredEnum>(refused: &[UndeclaredValue], text: &str) {
    let [value] = refused else {
        panic!("{text:?}: {refused:?}");
    };
    assert_eq!(value.text(), text);
    assert_eq!(value.enum_type().declared_values(), T::DECLARED, "{text:?}");
}

#[test]
fn a_declared_value_is_not_reported() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml",
    ))
    .expect("the fixture is readable");
    assert_eq!(found(ApexClass::DESCRIPTOR, &xml), Vec::new());
}

#[test]
fn an_undeclared_value_is_reported_with_its_path_and_its_enum() {
    assert_eq!(
        found(ApexClass::DESCRIPTOR, &apex_class("Retired")),
        [("ApexClass/status".to_owned(), "ApexCodeUnitStatus")]
    );
}

#[test]
fn the_reported_value_names_the_enum_descriptor_and_not_the_text() {
    let values = undeclared_values(ApexClass::DESCRIPTOR, &apex_class("s3cret-text"))
        .expect("the document is well-formed");
    let [value] = values.as_slice() else {
        panic!("{values:?}");
    };
    assert_eq!(value.enum_type(), ApexCodeUnitStatus::DESCRIPTOR);
    assert_eq!(
        value.enum_type().salesforce_name(),
        Some("ApexCodeUnitStatus")
    );
    let debug = format!("{value:?}");
    assert!(debug.contains("ApexClass/status"), "{debug}");
    assert!(debug.contains("ApexCodeUnitStatus"), "{debug}");
    assert!(!debug.contains("s3cret"), "{debug}");
}

/// What the function reports is what a typed read refuses: the same text is given to both, in
/// every spelling a document can write it. A text the function does not report is read, so the
/// reader of the enum accepts everything the check lets through, and the read's error holds
/// the value the function returns.
#[test]
fn a_value_is_reported_exactly_when_a_typed_read_refuses_it_and_both_hold_the_same_text() {
    let spellings = [
        "Active",
        "Inactive",
        "Deleted",
        "Retired",
        "active",
        "ACTIVE",
        " Active",
        "Active ",
        "Active\n",
        "\n    Active\n    ",
        "<![CDATA[Active]]>",
        "<![CDATA[ Active]]>",
        "<![CDATA[Retired]]>",
        "Act<![CDATA[iv]]>e",
        "Act&#105;ve",
        "&#x41;ctive",
        "Act&#105;ve&#32;",
        "Retired &amp; gone",
        "Act<!-- a comment -->ive",
        "Re<!-- a comment -->tired",
        "<?pi?>Active",
        "",
        " ",
        "\n\t ",
    ];
    for spelling in spellings {
        let xml = apex_class(spelling);
        let values =
            undeclared_values(ApexClass::DESCRIPTOR, &xml).expect("the document is well-formed");
        match ApexClass::from_metadata_xml(&xml) {
            Ok(class) => assert!(
                values.is_empty(),
                "{spelling:?} was read as {:?} and reported: {values:?}",
                class.status
            ),
            Err(error) => {
                let [value] = values.as_slice() else {
                    panic!("{spelling:?} was refused ({error:?}) and reported: {values:?}");
                };
                let refused = refusal::<ApexClass>(Err(error), spelling);
                assert_eq!(refused, values, "{spelling:?}");
                assert_names_undeclared::<ApexCodeUnitStatus>(&refused, value.text());
            }
        }
    }
}

#[test]
fn a_declared_value_with_whitespace_around_it_is_reported_as_a_read_refuses_it() {
    let xml = translation("<gender> Feminine </gender>");
    let refused = refusal(CustomObjectTranslation::from_metadata_xml(&xml), &xml);
    assert_names_undeclared::<Gender>(&refused, " Feminine ");
    assert_eq!(
        found(CustomObjectTranslation::DESCRIPTOR, &xml),
        [("CustomObjectTranslation/gender".to_owned(), "Gender")]
    );
}

#[test]
fn empty_and_whitespace_only_text_is_not_a_value() {
    for gender in [
        "<gender></gender>",
        "<gender/>",
        "<gender>  \n </gender>",
        "<gender><![CDATA[]]></gender>",
        "<gender><!-- nothing --></gender>",
    ] {
        let xml = translation(gender);
        assert_eq!(read_gender(&xml), None, "{gender}");
        assert_eq!(
            found(CustomObjectTranslation::DESCRIPTOR, &xml),
            Vec::new(),
            "{gender}"
        );
    }
}

/// The empty element of a required enum is refused by the read; the function leaves the
/// refusal to the read and reports no value.
#[test]
fn the_empty_element_of_a_required_enum_is_left_to_the_read() {
    let xml = document("Report", "<format></format>");
    assert!(Report::from_metadata_xml(&xml).is_err());
    assert_eq!(found(Report::DESCRIPTOR, &xml), Vec::new());
}

#[test]
fn a_nil_element_holds_no_value() {
    for gender in [
        r#"<gender xsi:nil="true"/>"#,
        r#"<gender xsi:nil="true"></gender>"#,
    ] {
        let xml = translation(gender);
        assert_eq!(read_gender(&xml), None, "{gender}");
        assert_eq!(
            found(CustomObjectTranslation::DESCRIPTOR, &xml),
            Vec::new(),
            "{gender}"
        );
    }
}

/// `xsi:nil` is not consulted, so the text of an element that is marked nil and is not empty
/// is checked like any other, and the read refuses the document for it.
#[test]
fn a_nil_element_that_holds_text_is_checked_by_its_text() {
    let declared = translation(r#"<gender xsi:nil="true">Feminine</gender>"#);
    assert_eq!(
        found(CustomObjectTranslation::DESCRIPTOR, &declared),
        Vec::new()
    );
    let undeclared = translation(r#"<gender xsi:nil="true">Plural</gender>"#);
    let refused = refusal(
        CustomObjectTranslation::from_metadata_xml(&undeclared),
        &undeclared,
    );
    assert_names_undeclared::<Gender>(&refused, "Plural");
    assert_eq!(
        found(CustomObjectTranslation::DESCRIPTOR, &undeclared),
        [("CustomObjectTranslation/gender".to_owned(), "Gender")]
    );
}

#[test]
fn a_value_of_an_enum_field_of_a_child_struct_is_reported_with_its_path() {
    let xml = document(
        "CustomObject",
        "<fields><fullName>One__c</fullName><type>Text</type></fields>\
         <fields><fullName>Two__c</fullName><type>Hologram</type></fields>\
         <label>Widget</label>",
    );
    assert_eq!(
        found(CustomObject::DESCRIPTOR, &xml),
        [("CustomObject/fields/type".to_owned(), "FieldType")]
    );
}

#[test]
fn each_item_of_a_list_of_enums_is_checked_in_document_order() {
    let xml = document(
        "Report",
        "<columns>\
            <aggregateTypes>Sum</aggregateTypes>\
            <aggregateTypes>Typical</aggregateTypes>\
            <aggregateTypes>Average</aggregateTypes>\
            <aggregateTypes></aggregateTypes>\
            <aggregateTypes>Mode</aggregateTypes>\
            <field>X</field>\
         </columns>\
         <format>Spiral</format>",
    );
    assert_eq!(
        found(Report::DESCRIPTOR, &xml),
        [
            (
                "Report/columns/aggregateTypes".to_owned(),
                "ReportSummaryType"
            ),
            (
                "Report/columns/aggregateTypes".to_owned(),
                "ReportSummaryType"
            ),
            ("Report/format".to_owned(), "ReportFormat"),
        ]
    );
}

/// `ActionOverrideType` declares `lightningcomponent` beside `LightningComponent`, because
/// documents write it in lower case. Both are declared values to the read and to the function;
/// another case of the same word is neither.
#[test]
fn a_value_declared_in_the_case_documents_write_is_declared_and_other_cases_are_not() {
    let object = |kind: &str| {
        document(
            "CustomObject",
            &format!(
                "<actionOverrides><actionName>View</actionName><type>{kind}</type>\
                 </actionOverrides>"
            ),
        )
    };
    let read = |kind: &str| {
        CustomObject::from_metadata_xml(&object(kind)).map(|mut object| {
            object
                .action_overrides
                .remove(0)
                .r#type
                .map(|kind| kind.as_str())
        })
    };
    for declared in ["LightningComponent", "lightningcomponent"] {
        assert!(ActionOverrideType::DECLARED.contains(&declared));
        assert_eq!(
            read(declared).unwrap_or_else(|error| panic!("{declared}: {error}")),
            Some(declared)
        );
        assert_eq!(
            found(CustomObject::DESCRIPTOR, &object(declared)),
            Vec::new(),
            "{declared}"
        );
    }
    let refused = refusal(read("LIGHTNINGCOMPONENT"), "LIGHTNINGCOMPONENT");
    assert_names_undeclared::<ActionOverrideType>(&refused, "LIGHTNINGCOMPONENT");
    assert_eq!(
        found(CustomObject::DESCRIPTOR, &object("LIGHTNINGCOMPONENT")),
        [(
            "CustomObject/actionOverrides/type".to_owned(),
            "ActionOverrideType"
        )]
    );
}

#[test]
fn nothing_is_checked_inside_an_undeclared_element() {
    let xml = document(
        "ApexClass",
        "<notAField><status>Retired</status></notAField><status>Active</status>",
    );
    assert_eq!(found(ApexClass::DESCRIPTOR, &xml), Vec::new());
}

/// A child of an enum element is an undeclared element, and its text is not the enum's.
#[test]
fn the_text_of_a_child_of_an_enum_element_is_not_part_of_the_value() {
    let xml = document("ApexClass", "<status>Active<extra>Retired</extra></status>");
    assert_eq!(found(ApexClass::DESCRIPTOR, &xml), Vec::new());
    let elements = undeclared_elements(ApexClass::DESCRIPTOR, &xml).expect("well-formed");
    assert_eq!(elements.len(), 1);
    assert_eq!(elements[0].path(), "ApexClass/status/extra");
}

#[test]
fn a_document_of_another_root_has_no_checked_value() {
    let xml = "<ApexTrigger><status>Retired</status></ApexTrigger>";
    assert_eq!(found(ApexClass::DESCRIPTOR, xml), Vec::new());
}

#[test]
fn a_namespace_prefix_is_not_part_of_the_path() {
    let xml =
        format!(r#"<m:ApexClass xmlns:m="{NAMESPACE}"><m:status>Retired</m:status></m:ApexClass>"#);
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexClass/status"]);
}

#[test]
fn the_report_stops_at_the_cap_and_the_rest_of_the_document_is_still_read() {
    let items = "<aggregateTypes>Typical</aggregateTypes>".repeat(UNDECLARED_MAX_REPORTED + 5);
    let report = |after: &str| document("Report", &format!("<columns>{items}</columns>{after}"));
    let values = undeclared_values(Report::DESCRIPTOR, &report("")).expect("well-formed");
    assert_eq!(values.len(), UNDECLARED_MAX_REPORTED);

    let too_long = format!("<{}/>", "n".repeat(UNDECLARED_MAX_NAME_LEN + 1));
    assert!(matches!(
        undeclared_values(Report::DESCRIPTOR, &report(&too_long)),
        Err(XmlError::Deserialize(_))
    ));
}

#[test]
fn a_document_the_element_check_refuses_is_refused() {
    let too_deep = format!(
        "<ApexClass>{}{}</ApexClass>",
        "<y>".repeat(UNDECLARED_MAX_DEPTH),
        "</y>".repeat(UNDECLARED_MAX_DEPTH)
    );
    for xml in [too_deep.as_str(), "this is not xml", "<ApexClass>"] {
        assert!(undeclared_elements(ApexClass::DESCRIPTOR, xml).is_err());
        assert!(matches!(
            undeclared_values(ApexClass::DESCRIPTOR, xml),
            Err(XmlError::Deserialize(_))
        ));
    }
}

/// The descriptor of every generated enum holds the values its reader matches, and no other
/// descriptor holds any.
#[test]
fn only_an_enum_descriptor_has_declared_values_and_every_one_has_some() {
    let mut enums = 0;
    for descriptor in catalog().types() {
        let values = descriptor.declared_values();
        if descriptor.kind() == TypeKind::Enum {
            enums += 1;
            assert!(!values.is_empty(), "{}", descriptor.rust_name());
        } else {
            assert!(values.is_empty(), "{}", descriptor.rust_name());
        }
    }
    assert!(enums > 1000, "{enums} enums in the catalog");
    assert_eq!(
        ApexCodeUnitStatus::DESCRIPTOR.declared_values(),
        ApexCodeUnitStatus::DECLARED
    );
    assert_eq!(
        ActionOverrideType::DESCRIPTOR.declared_values(),
        ActionOverrideType::DECLARED
    );
}

static MODE: TypeDescriptor = TypeDescriptor::new(
    "Mode",
    Some("Mode"),
    TypeKind::Enum,
    "tests::widget",
    "widget",
)
.with_declared_values(&["fast", "slow"]);

static UNLISTED: TypeDescriptor = TypeDescriptor::new(
    "Unlisted",
    Some("Unlisted"),
    TypeKind::Enum,
    "tests::widget",
    "widget",
);

static WIDGET_FIELDS: [FieldDescriptor; 3] = [
    FieldDescriptor::new(
        "modes",
        "modes",
        Presence::Optional,
        Multiplicity::List,
        FieldTarget::Type(TypeRef::new(&MODE)),
    ),
    FieldDescriptor::new(
        "by_name",
        "byName",
        Presence::Optional,
        Multiplicity::Map,
        FieldTarget::Type(TypeRef::new(&MODE)),
    ),
    FieldDescriptor::new(
        "unlisted",
        "unlisted",
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Type(TypeRef::new(&UNLISTED)),
    ),
];

static WIDGET: TypeDescriptor = TypeDescriptor::new(
    "Widget",
    Some("Widget"),
    TypeKind::MetadataComponent,
    "tests::widget",
    "widget",
)
.with_fields(&WIDGET_FIELDS);

#[test]
fn a_descriptor_built_by_hand_is_checked_against_the_values_it_was_given() {
    assert_eq!(MODE.declared_values(), ["fast", "slow"]);
    let xml = "<Widget><modes>fast</modes><modes>warp</modes><modes>slow</modes></Widget>";
    assert_eq!(found(&WIDGET, xml), [("Widget/modes".to_owned(), "Mode")]);
}

#[test]
fn the_content_of_a_map_field_is_not_checked() {
    let xml = "<Widget><byName>warp</byName><byName><key>warp</key></byName></Widget>";
    assert_eq!(found(&WIDGET, xml), Vec::new());
}

#[test]
fn an_enum_given_no_declared_values_declares_none() {
    assert!(UNLISTED.declared_values().is_empty());
    let xml = "<Widget><unlisted>anything</unlisted></Widget>";
    assert_eq!(
        found(&WIDGET, xml),
        [("Widget/unlisted".to_owned(), "Unlisted")]
    );
    assert_eq!(found(&WIDGET, "<Widget><unlisted/></Widget>"), Vec::new());
}
