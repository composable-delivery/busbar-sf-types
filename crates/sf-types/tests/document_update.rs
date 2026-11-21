//! `Document::update` on small inline documents: one test for each rule of the merge, and the
//! errors of an update.
//!
//! Every document is written with an explicit layout, so each assertion states the exact text
//! that must result.

use busbar_sf_types::document::{Document, UpdateError};
use busbar_sf_types::dyn_component::{parse_component, update_component};
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::packaging::packages::PackageVersion;
use busbar_sf_types::xsi_value::XsiValue;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// Parses `xml`, reads it as `T`, lets `change` change the value, updates the document with
/// it and returns the text of the document.
macro_rules! updated {
    ($type:ty, $xml:expr, $change:expr) => {{
        let xml: &str = $xml;
        let mut document = Document::parse(xml).expect("the document parses");
        let mut value: $type = document.read().expect("the document reads");
        let change: fn(&mut $type) = $change;
        change(&mut value);
        document.update(&value).expect("the update is accepted");
        assert_eq!(
            document,
            Document::parse(&document.to_xml()).expect("the result parses"),
            "an updated document equals the document parsed from its text"
        );
        document.to_xml()
    }};
}

fn class(body: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ApexClass xmlns=\"{NAMESPACE}\">\n{body}</ApexClass>\n")
}

fn version(major: i32, minor: i32) -> PackageVersion {
    PackageVersion {
        major_number: major,
        minor_number: minor,
        ..PackageVersion::default()
    }
}

fn decimal(text: &str) -> busbar_sf_types::Decimal {
    text.parse().expect("a decimal")
}

#[test]
fn a_changed_scalar_changes_only_the_text_of_its_element() {
    let xml = class("    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n");
    let written = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
    assert_eq!(
        written,
        class("    <apiVersion>67.0</apiVersion>\n    <status>Active</status>\n")
    );
}

#[test]
fn an_unchanged_part_keeps_its_order_comments_attributes_and_empty_elements() {
    let xml = format!(
        "<?xml version='1.0'?>\n<!-- before -->\n<ApexClass fqn=\"MyClass\" xmlns='{NAMESPACE}'>\n\
         \t<status>Active</status>\n\t<!-- between -->\n\t<apiVersion>66.0</apiVersion>\n\
         \t<fullName/>\n\t<unknown a=\"1\"><b/></unknown>\n\t<content></content>\n</ApexClass>\n<!-- after -->\n"
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.status = ApexCodeUnitStatus::Deleted;
    });
    assert_eq!(written, xml.replace("<status>Active", "<status>Deleted"));
}

#[test]
fn a_document_updated_with_its_own_value_is_unchanged() {
    let xml = format!(
        "\u{feff}<ApexClass fqn=\"x\" xmlns=\"{NAMESPACE}\">\r\n  <!-- c -->\r\n  <status>Active</status>\r\n  \
         <apiVersion>66.00</apiVersion>\r\n  <fullName/>\r\n</ApexClass>"
    );
    let mut document = Document::parse(&xml).expect("parses");
    let value: ApexClass = document.read().expect("reads");
    document.update(&value).expect("updates");
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn a_list_item_is_appended_after_the_last_item_with_the_indentation_of_its_neighbours() {
    let xml = class(
        "    <apiVersion>66.0</apiVersion>\n    <packageVersions>\n        <majorNumber>1</majorNumber>\n        \
         <minorNumber>0</minorNumber>\n    </packageVersions>\n    <status>Active</status>\n",
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions.push(version(2, 5));
    });
    assert_eq!(
        written,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <packageVersions>\n        <majorNumber>1</majorNumber>\n        \
             <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <packageVersions><majorNumber>2</majorNumber><minorNumber>5</minorNumber></packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

const THREE_VERSIONS: &str = "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    <packageVersions>\n        \
     <majorNumber>1</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
     <packageVersions>\n        <majorNumber>2</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
     <packageVersions>\n        <majorNumber>3</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
     <status>Active</status>\n";

#[test]
fn a_list_item_is_removed_from_the_middle_with_the_whitespace_before_it() {
    let written = updated!(ApexClass, &class(THREE_VERSIONS), |class| {
        class.package_versions.remove(1);
    });
    assert_eq!(
        written,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    <packageVersions>\n        \
             <majorNumber>1</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <packageVersions>\n        <majorNumber>3</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

#[test]
fn the_first_and_the_last_list_item_are_removed_with_their_whitespace() {
    let without_last = updated!(ApexClass, &class(THREE_VERSIONS), |class| {
        class.package_versions.remove(2);
    });
    assert_eq!(
        without_last,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    <packageVersions>\n        \
             <majorNumber>1</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <packageVersions>\n        <majorNumber>2</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
    let without_first = updated!(ApexClass, &without_last, |class| {
        class.package_versions.remove(0);
    });
    assert_eq!(
        without_first,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    \
             <packageVersions>\n        <majorNumber>2</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

#[test]
fn items_that_moved_are_rewritten_as_serialized() {
    // Removing the first and the last item leaves no common prefix or suffix of equal items,
    // so the item that stays is replaced by its serialization.
    let written = updated!(ApexClass, &class(THREE_VERSIONS), |class| {
        class.package_versions.remove(2);
        class.package_versions.remove(0);
    });
    assert_eq!(
        written,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    \
             <packageVersions><majorNumber>2</majorNumber><minorNumber>0</minorNumber></packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

#[test]
fn a_list_item_is_changed_in_place() {
    let written = updated!(ApexClass, &class(THREE_VERSIONS), |class| {
        class.package_versions[1].minor_number = 9;
    });
    assert_eq!(
        written,
        class(
            "    <apiVersion>66.0</apiVersion>\n    <!-- one -->\n    <packageVersions>\n        \
             <majorNumber>1</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <packageVersions>\n        <majorNumber>2</majorNumber>\n        <minorNumber>9</minorNumber>\n    </packageVersions>\n    \
             <packageVersions>\n        <majorNumber>3</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

#[test]
fn an_optional_element_is_set_and_cleared() {
    let xml = class(
        "    <!-- first -->\n    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n",
    );
    let set = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("Name".to_owned());
    });
    // With no element of a preceding name, the new element goes before the first element.
    assert_eq!(
        set,
        class("    <!-- first -->\n    <fullName>Name</fullName>\n    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n")
    );
    let cleared = updated!(ApexClass, &set, |class| class.full_name = None);
    assert_eq!(cleared, xml);
}

#[test]
fn an_element_the_struct_does_not_declare_survives() {
    let xml = class(
        "    <unknown>\n        <deep a=\"1\">text</deep>\n    </unknown>\n    <apiVersion>66.0</apiVersion>\n    \
         <status>Active</status>\n    <other/>\n",
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.api_version = decimal("70.0");
        class.package_versions.push(version(1, 1));
    });
    assert_eq!(
        written,
        class(
            "    <unknown>\n        <deep a=\"1\">text</deep>\n    </unknown>\n    <apiVersion>70.0</apiVersion>\n    \
             <packageVersions><majorNumber>1</majorNumber><minorNumber>1</minorNumber></packageVersions>\n    \
             <status>Active</status>\n    <other/>\n"
        )
    );
}

/// The document `body` with the layout of `indent` and `newline`.
fn laid_out(newline: &str, indent: &str) -> String {
    format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">{newline}{indent}<apiVersion>66.0</apiVersion>{newline}\
         {indent}<status>Active</status>{newline}</ApexClass>{newline}"
    )
}

#[test]
fn a_new_element_is_inserted_with_the_indentation_and_newlines_of_the_document() {
    for (newline, indent) in [
        ("\n", "    "),
        ("\n", "\t"),
        ("\r\n", "  "),
        ("\r\n", "\t\t"),
    ] {
        let xml = laid_out(newline, indent);
        let before_all = updated!(ApexClass, &xml, |class| {
            class.full_name = Some("N".to_owned());
        });
        assert_eq!(
            before_all,
            format!(
                "<ApexClass xmlns=\"{NAMESPACE}\">{newline}{indent}<fullName>N</fullName>{newline}{indent}\
                 <apiVersion>66.0</apiVersion>{newline}{indent}<status>Active</status>{newline}</ApexClass>{newline}"
            ),
            "{newline:?} {indent:?}"
        );
        let after_one = updated!(ApexClass, &xml, |class| {
            class.package_versions.push(version(1, 2));
        });
        assert_eq!(
            after_one,
            format!(
                "<ApexClass xmlns=\"{NAMESPACE}\">{newline}{indent}<apiVersion>66.0</apiVersion>{newline}{indent}\
                 <packageVersions><majorNumber>1</majorNumber><minorNumber>2</minorNumber></packageVersions>{newline}{indent}\
                 <status>Active</status>{newline}</ApexClass>{newline}"
            ),
            "{newline:?} {indent:?}"
        );
    }
}

#[test]
fn a_new_element_is_inserted_into_a_document_with_no_whitespace() {
    let xml = format!("<ApexClass xmlns=\"{NAMESPACE}\"><apiVersion>66.0</apiVersion><status>Active</status></ApexClass>");
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions.push(version(1, 2));
    });
    assert_eq!(
        written,
        format!(
            "<ApexClass xmlns=\"{NAMESPACE}\"><apiVersion>66.0</apiVersion>\
             <packageVersions><majorNumber>1</majorNumber><minorNumber>2</minorNumber></packageVersions>\
             <status>Active</status></ApexClass>"
        )
    );
}

#[test]
fn an_element_the_typed_read_does_not_see_is_replaced_in_place() {
    // `<protected/>` reads as no value, so the document has one item of the name and its typed
    // view has none.
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\">\n  <label>L</label>\n  <protected/>\n  <!-- last -->\n</CustomMetadata>\n"
    );
    let set = updated!(CustomMetadata, &xml, |record| record.protected = Some(true));
    assert_eq!(
        set,
        xml.replace("<protected/>", "<protected>true</protected>")
    );
    let unchanged = updated!(CustomMetadata, &xml, |record| record.label =
        Some("L".to_owned()));
    assert_eq!(unchanged, xml);
}

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const XSD: &str = "http://www.w3.org/2001/XMLSchema";

fn value(xsi_type: Option<&str>, xsi_nil: Option<&str>, text: Option<&str>) -> XsiValue {
    let mut value = XsiValue::new();
    value.xsi_type = xsi_type.map(str::to_owned);
    value.xsi_nil = xsi_nil.map(str::to_owned);
    value.text = text.map(str::to_owned);
    value
}

fn record_value(value: XsiValue) -> CustomMetadataValue {
    CustomMetadataValue {
        field: "F__c".to_owned(),
        value: Some(value),
    }
}

#[test]
fn a_namespace_declaration_the_root_lacks_is_added_when_a_new_attribute_needs_it() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\">\n    <label>L</label>\n</CustomMetadata>\n"
    );
    let written = updated!(CustomMetadata, &xml, |record| {
        record
            .values
            .push(record_value(value(Some("xsd:string"), None, Some("x"))));
    });
    assert_eq!(
        written,
        format!(
            "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <label>L</label>\n    \
             <values><field>F__c</field><value xsi:type=\"xsd:string\">x</value></values>\n</CustomMetadata>\n"
        )
    );
}

#[test]
fn the_prefix_in_the_value_of_an_inserted_xsi_type_is_declared_on_the_root() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\">\n    <label>L</label>\n</CustomMetadata>\n"
    );
    let written = updated!(CustomMetadata, &xml, |record| {
        record
            .values
            .push(record_value(value(Some("xsd:int"), None, Some("1"))));
    });
    assert_eq!(
        written,
        format!(
            "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <label>L</label>\n    \
             <values><field>F__c</field><value xsi:type=\"xsd:int\">1</value></values>\n</CustomMetadata>\n"
        )
    );
}

#[test]
fn a_namespace_declaration_the_root_has_is_not_added_again() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsd=\"{XSD}\" xmlns:xsi=\"{XSI}\">\n    <label>L</label>\n</CustomMetadata>\n"
    );
    let written = updated!(CustomMetadata, &xml, |record| {
        record
            .values
            .push(record_value(value(Some("xsd:string"), None, Some("x"))));
    });
    assert_eq!(
        written,
        xml.replace(
            "    <label>L</label>\n",
            "    <label>L</label>\n    <values><field>F__c</field><value xsi:type=\"xsd:string\">x</value></values>\n"
        )
    );
}

#[test]
fn an_xsi_nil_attribute_is_set_and_cleared() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <label>L</label>\n    <values>\n        \
         <field>F__c</field>\n        <value xsi:type=\"xsd:string\">x</value>\n    </values>\n</CustomMetadata>\n"
    );
    let nil = updated!(CustomMetadata, &xml, |record| {
        record.values[0].value = Some(value(None, Some("true"), None));
    });
    assert_eq!(
        nil,
        xml.replace(
            "<value xsi:type=\"xsd:string\">x</value>",
            "<value xsi:nil=\"true\"></value>"
        )
    );
    let cleared = updated!(CustomMetadata, &nil, |record| {
        record.values[0].value = Some(value(Some("xsd:string"), None, Some("x")));
    });
    assert_eq!(cleared, xml);
}

#[test]
fn an_attribute_that_changes_keeps_its_quotes_and_the_attributes_around_it() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <values>\n        \
         <field>F__c</field>\n        <value  xsi:type = 'xsd:string' >x</value>\n    </values>\n</CustomMetadata>\n"
    );
    let written = updated!(CustomMetadata, &xml, |record| {
        record.values[0].value = Some(value(Some("xsd:double"), None, Some("x")));
    });
    assert_eq!(written, xml.replace("xsd:string", "xsd:double"));
}

#[test]
fn updating_twice_with_one_value_is_updating_once() {
    let xml = class(THREE_VERSIONS);
    let mut document = Document::parse(&xml).expect("parses");
    let mut value: ApexClass = document.read().expect("reads");
    value.package_versions.remove(1);
    value.package_versions.push(version(7, 7));
    value.full_name = Some("N".to_owned());
    document.update(&value).expect("updates");
    let once = document.to_xml();
    document.update(&value).expect("updates");
    assert_eq!(document.to_xml(), once);
    assert_eq!(document.read::<ApexClass>().expect("reads"), value);
}

#[test]
fn a_document_of_another_type_is_refused_and_left_unchanged() {
    let xml = format!("<ApexTrigger xmlns=\"{NAMESPACE}\"><status>Active</status></ApexTrigger>");
    let mut document = Document::parse(&xml).expect("parses");
    let error = document
        .update(&ApexClass::default())
        .expect_err("another type");
    assert!(
        matches!(&error, UpdateError::RootMismatch { expected } if expected == "ApexClass"),
        "{error:?}"
    );
    assert!(!error.to_string().contains("Trigger"), "{error}");
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn a_document_that_does_not_read_as_the_type_is_refused_and_left_unchanged() {
    let xml = format!("<ApexClass xmlns=\"{NAMESPACE}\"><status>Secret-state</status></ApexClass>");
    let mut document = Document::parse(&xml).expect("parses");
    let error = document
        .update(&ApexClass::default())
        .expect_err("does not read");
    assert!(matches!(error, UpdateError::Read(_)), "{error:?}");
    assert!(std::error::Error::source(&error).is_some());
    assert!(!error.to_string().contains("Secret-state"), "{error}");
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn a_prefixed_root_is_updated_as_it_is_written() {
    let xml = format!(
        "<md:ApexClass xmlns:md=\"{NAMESPACE}\">\n  <md:apiVersion>66.0</md:apiVersion>\n  <md:status>Active</md:status>\n</md:ApexClass>\n"
    );
    let written = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
    assert_eq!(written, xml.replace("66.0", "67.0"));
}

#[test]
fn an_empty_root_receives_its_first_children() {
    let xml = format!("<ApexClass xmlns=\"{NAMESPACE}\"/>");
    let mut document = Document::parse(&xml).expect("parses");
    let mut value: ApexClass = document.read().expect("reads");
    value.status = ApexCodeUnitStatus::Active;
    document.update(&value).expect("updates");
    assert_eq!(
        document.to_xml(),
        format!("<ApexClass xmlns=\"{NAMESPACE}\"><status>Active</status></ApexClass>")
    );
}

#[test]
fn new_elements_keep_the_order_of_the_serialized_value() {
    let xml = class("    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n");
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("N".to_owned());
        class.content = Some("C".to_owned());
        class.package_versions.push(version(1, 2));
    });
    assert_eq!(
        written,
        class(
            "    <fullName>N</fullName>\n    <content>C</content>\n    <apiVersion>66.0</apiVersion>\n    \
             <packageVersions><majorNumber>1</majorNumber><minorNumber>2</minorNumber></packageVersions>\n    \
             <status>Active</status>\n"
        )
    );
}

#[test]
fn removing_every_element_of_a_name_leaves_no_blank_line() {
    let xml = class(
        "    <fullName>N</fullName>\n    <apiVersion>66.0</apiVersion>\n    <content>C</content>\n    <status>Active</status>\n",
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = None;
        class.content = None;
    });
    assert_eq!(
        written,
        class("    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n")
    );
}

#[test]
fn an_empty_element_that_gets_text_is_written_with_a_start_tag_and_an_end_tag() {
    let xml = class("    <fullName/>\n    <apiVersion>66.0</apiVersion>\n");
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("N".to_owned());
    });
    assert_eq!(
        written,
        class("    <fullName>N</fullName>\n    <apiVersion>66.0</apiVersion>\n")
    );
}

#[test]
fn a_comment_inside_an_item_that_is_changed_in_place_is_kept() {
    let xml = class(
        "    <packageVersions>\n        <!-- kept -->\n        <majorNumber>1</majorNumber>\n        \
         <minorNumber>0</minorNumber>\n    </packageVersions>\n",
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions[0].minor_number = 4;
    });
    assert_eq!(written, xml.replace("<minorNumber>0<", "<minorNumber>4<"));
}

#[test]
fn a_comment_inside_a_leaf_whose_text_changes_goes_with_the_text() {
    let xml = class("    <apiVersion>66.0<!-- gone --></apiVersion>\n    <!-- kept -->\n");
    let written = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
    assert_eq!(
        written,
        class("    <apiVersion>67.0</apiVersion>\n    <!-- kept -->\n")
    );
}

#[test]
fn a_component_known_only_at_run_time_is_written_into_a_document() {
    let xml = class("    <apiVersion>66.0</apiVersion>\n    <status>Active</status>\n");
    let other = class("    <apiVersion>70.0</apiVersion>\n    <status>Deleted</status>\n");
    let component = parse_component("ApexClass", &other).expect("parses");
    let mut document = Document::parse(&xml).expect("parses");
    update_component(&mut document, &*component).expect("updates");
    assert_eq!(
        document.to_xml(),
        class("    <apiVersion>70.0</apiVersion>\n    <status>Deleted</status>\n")
    );
    let typed: ApexClass = document.read().expect("reads");
    let mut typed_update = Document::parse(&xml).expect("parses");
    typed_update.update(&typed).expect("updates");
    assert_eq!(typed_update.to_xml(), document.to_xml());
}

#[test]
fn a_component_is_refused_by_a_document_of_another_type() {
    let component = parse_component("ApexClass", &class("")).expect("parses");
    let xml = format!("<CustomMetadata xmlns=\"{NAMESPACE}\"/>");
    let mut document = Document::parse(&xml).expect("parses");
    let error = update_component(&mut document, &*component).expect_err("another type");
    assert!(
        matches!(&error, UpdateError::RootMismatch { expected } if expected == "ApexClass"),
        "{error:?}"
    );
    assert_eq!(document.to_xml(), xml);
    let broken =
        format!("<ApexClass xmlns=\"{NAMESPACE}\"><status>Secret-state</status></ApexClass>");
    let mut document = Document::parse(&broken).expect("parses");
    let error = update_component(&mut document, &*component).expect_err("does not read");
    assert!(matches!(error, UpdateError::Read(_)), "{error:?}");
    assert_eq!(document.to_xml(), broken);
}

#[test]
fn a_text_with_references_is_compared_as_it_decodes() {
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">\n  <fullName>A&amp;B &#67;</fullName>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
    );
    let unchanged = updated!(ApexClass, &xml, |class| class.api_version = decimal("66.0"));
    assert_eq!(unchanged, xml);
    let changed = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("A<B".to_owned());
    });
    assert_eq!(changed, xml.replace("A&amp;B &#67;", "A&lt;B"));
}
