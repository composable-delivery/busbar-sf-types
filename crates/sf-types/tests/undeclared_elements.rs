//! `undeclared_elements` against inline metadata documents, with every feature enabled.

use busbar_sf_types::descriptor::{undeclared_elements, Described, TypeDescriptor};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::traits::XmlError;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

fn paths(descriptor: &'static TypeDescriptor, xml: &str) -> Vec<String> {
    undeclared_elements(descriptor, xml)
        .expect("the document is well-formed")
        .iter()
        .map(|element| element.path().to_owned())
        .collect()
}

#[test]
fn a_valid_apex_class_has_no_undeclared_element() {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="{NAMESPACE}">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), Vec::<String>::new());
}

#[test]
fn an_unknown_element_at_the_root_level_is_reported() {
    let xml = format!(
        r#"<ApexClass xmlns="{NAMESPACE}">
    <apiVersion>66.0</apiVersion>
    <notAField>x</notAField>
    <status>Active</status>
</ApexClass>"#
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexClass/notAField"]);
}

#[test]
fn every_occurrence_is_reported_in_document_order() {
    let xml = r#"<ApexClass><a/><apiVersion>1</apiVersion><b/><a/></ApexClass>"#;
    assert_eq!(
        paths(ApexClass::DESCRIPTOR, xml),
        ["ApexClass/a", "ApexClass/b", "ApexClass/a"]
    );
}

#[test]
fn an_unknown_element_inside_a_nested_entry_is_reported_with_its_path() {
    let xml = format!(
        r#"<CustomObject xmlns="{NAMESPACE}">
    <label>Widget</label>
    <fields>
        <fullName>One__c</fullName>
        <label>One</label>
    </fields>
    <fields>
        <fullName>Two__c</fullName>
        <notAField>x</notAField>
        <label>Two</label>
    </fields>
    <pluralLabel>Widgets</pluralLabel>
</CustomObject>"#
    );
    assert_eq!(
        paths(CustomObject::DESCRIPTOR, &xml),
        ["CustomObject/fields/notAField"]
    );
}

#[test]
fn an_unknown_element_with_children_is_reported_once() {
    let xml = r#"<ApexClass>
    <apiVersion>66.0</apiVersion>
    <notAField><inner>1</inner><inner>2</inner></notAField>
</ApexClass>"#;
    assert_eq!(paths(ApexClass::DESCRIPTOR, xml), ["ApexClass/notAField"]);
}

#[test]
fn a_child_of_a_scalar_field_is_reported() {
    let xml = r#"<ApexClass><apiVersion><major>66</major></apiVersion></ApexClass>"#;
    assert_eq!(
        paths(ApexClass::DESCRIPTOR, xml),
        ["ApexClass/apiVersion/major"]
    );
}

#[test]
fn a_child_of_an_enum_field_is_reported() {
    let xml = r#"<ApexClass><status><x/></status></ApexClass>"#;
    assert_eq!(paths(ApexClass::DESCRIPTOR, xml), ["ApexClass/status/x"]);
}

#[test]
fn a_root_named_for_another_type_is_the_one_undeclared_element() {
    let xml = format!(
        r#"<ApexTrigger xmlns="{NAMESPACE}"><apiVersion>66.0</apiVersion><nope/></ApexTrigger>"#
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, &xml), ["ApexTrigger"]);
}

#[test]
fn a_namespace_prefix_changes_nothing() {
    let plain = r#"<ApexClass><apiVersion>66.0</apiVersion><notAField>x</notAField></ApexClass>"#;
    let prefixed = format!(
        r#"<md:ApexClass xmlns:md="{NAMESPACE}"><md:apiVersion>66.0</md:apiVersion><md:notAField>x</md:notAField></md:ApexClass>"#
    );
    assert_eq!(
        paths(ApexClass::DESCRIPTOR, &prefixed),
        paths(ApexClass::DESCRIPTOR, plain)
    );
    assert_eq!(paths(ApexClass::DESCRIPTOR, plain), ["ApexClass/notAField"]);
}

#[test]
fn a_field_inherited_from_a_base_is_declared() {
    let descriptor = ApexClass::DESCRIPTOR;
    assert!(
        !descriptor.bases().is_empty(),
        "ApexClass has a base to inherit from"
    );
    // `fullName` and `content` are declared by the bases, not by ApexClass itself.
    let xml = r#"<ApexClass><fullName>Foo</fullName><content>Zm9v</content></ApexClass>"#;
    assert_eq!(paths(descriptor, xml), Vec::<String>::new());
}

#[test]
fn malformed_xml_is_an_error() {
    for xml in [
        "<ApexClass><apiVersion>66.0</ApexClass>",
        "<ApexClass>",
        "<ApexClass></Other>",
        "not xml at all <<",
    ] {
        assert!(
            matches!(
                undeclared_elements(ApexClass::DESCRIPTOR, xml),
                Err(XmlError::Deserialize(_))
            ),
            "{xml:?} is not well-formed"
        );
    }
}

#[test]
fn a_document_with_no_root_is_an_error() {
    for xml in [
        "",
        "   ",
        r#"<?xml version="1.0"?>"#,
        "<!-- only a comment -->",
    ] {
        assert!(
            matches!(
                undeclared_elements(ApexClass::DESCRIPTOR, xml),
                Err(XmlError::Deserialize(_))
            ),
            "{xml:?} has no root"
        );
    }
}

#[test]
fn an_element_after_the_root_is_an_error() {
    let xml = "<ApexClass/><ApexClass/>";
    assert!(matches!(
        undeclared_elements(ApexClass::DESCRIPTOR, xml),
        Err(XmlError::Deserialize(_))
    ));
}

/// `AppActionOverride` extends `ActionOverride` and adds `pageOrSobjectType`.
#[test]
fn an_xsi_type_naming_a_subtype_checks_against_the_subtype() {
    let declared = |attributes: &str| {
        format!(
            r#"<CustomObject xmlns="{NAMESPACE}" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <actionOverrides{attributes}>
        <actionName>View</actionName>
        <pageOrSobjectType>Account</pageOrSobjectType>
    </actionOverrides>
</CustomObject>"#
        )
    };

    assert_eq!(
        paths(CustomObject::DESCRIPTOR, &declared("")),
        ["CustomObject/actionOverrides/pageOrSobjectType"]
    );
    assert_eq!(
        paths(
            CustomObject::DESCRIPTOR,
            &declared(r#" xsi:type="AppActionOverride""#)
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        paths(
            CustomObject::DESCRIPTOR,
            &declared(r#" xsi:type="md:AppActionOverride""#)
        ),
        Vec::<String>::new()
    );
}

#[test]
fn an_xsi_type_that_is_not_a_subtype_is_ignored() {
    let xml = r#"<CustomObject xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <actionOverrides xsi:type="ApexClass"><pageOrSobjectType>x</pageOrSobjectType></actionOverrides>
    <actionOverrides xsi:type="NoSuchType"><pageOrSobjectType>x</pageOrSobjectType></actionOverrides>
</CustomObject>"#;
    assert_eq!(
        paths(CustomObject::DESCRIPTOR, xml),
        [
            "CustomObject/actionOverrides/pageOrSobjectType",
            "CustomObject/actionOverrides/pageOrSobjectType"
        ]
    );
}
