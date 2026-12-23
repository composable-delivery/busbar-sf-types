//! `Document::update` on documents: one test for each rule of the merge, and the errors of an
//! update.
//!
//! A document is either written inline with an explicit layout, or is one that an org returned,
//! read from the fixtures. Each assertion states the exact text that must result, or derives it
//! from the text of the document read.

use std::fs;

use busbar_sf_types::component::MetadataType;
use busbar_sf_types::descriptor::{
    Described, FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
    TypeKind,
};
use busbar_sf_types::document::{Document, Limits, UpdateError};
use busbar_sf_types::dyn_component::{parse_component, update_component};
use busbar_sf_types::metadata::ai::{MLDataDefinition, MLField};
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus, ApexTestSuite};
use busbar_sf_types::metadata::custommetadata::{CustomMetadata, CustomMetadataValue};
use busbar_sf_types::packaging::packages::PackageVersion;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use busbar_sf_types::xsi_value::XsiValue;
use serde::{Deserialize, Serialize};

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// Updates `document` with `value` and checks what every update must satisfy: it is accepted,
/// the document reads back as a value that serializes to the text `value` serializes to, and
/// the document equals the document parsed from its own text.
fn apply<T: MetadataType>(document: &mut Document, value: &T) {
    document.update(value).expect("the update is accepted");
    let read: T = document.read().expect("the updated document reads");
    assert_eq!(
        read.to_metadata_xml().expect("the read value serializes"),
        value.to_metadata_xml().expect("the value serializes"),
        "an updated document reads back as the value written"
    );
    assert_eq!(
        *document,
        Document::parse(&document.to_xml()).expect("the result parses"),
        "an updated document equals the document parsed from its text"
    );
}

/// Parses `xml`, reads it as `T`, lets `change` change the value, updates the document with
/// it and returns the text of the document.
macro_rules! updated {
    ($type:ty, $xml:expr, $change:expr) => {{
        let xml: &str = $xml;
        let mut document = Document::parse(xml).expect("the document parses");
        let mut value: $type = document.read().expect("the document reads");
        let change: fn(&mut $type) = $change;
        change(&mut value);
        apply(&mut document, &value);
        document.to_xml()
    }};
}

/// A `packageVersions` item as the serializer writes it, in one line.
fn item(major: i32) -> String {
    format!("<packageVersions><majorNumber>{major}</majorNumber><minorNumber>0</minorNumber></packageVersions>")
}

/// A `packageVersions` item with content that `PackageVersion` does not declare and a typed
/// read accepts: an attribute, a comment and a processing instruction that hold `undeclared`.
fn item_with(major: i32, undeclared: &str) -> String {
    format!("<packageVersions u=\"{undeclared}\"><majorNumber>{major}</majorNumber><minorNumber>0</minorNumber><!--{undeclared}--><?u {undeclared}?></packageVersions>")
}

/// A `packageVersions` item as an update inserts it into a document indented by four spaces.
fn inserted_item(major: i32) -> String {
    format!(
        "<packageVersions>\n        <majorNumber>{major}</majorNumber>\n        <minorNumber>0</minorNumber>\n    </packageVersions>"
    )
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

/// The retrieved class with one `packageVersions` item and no other element but `apiVersion`
/// (53.0) and `status` (Active).
const ACCOUNT_MERGE_CLASS: &str = "retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml";

/// The retrieved class with five `packageVersions` items, of the namespaces `npe01`, `npe03`,
/// `npe4`, `npe5` and `npo02`.
const CUSTOM_SETTINGS_CLASS: &str = "retrieved/68.0/classes/UTIL_CustomSettings_API.cls-meta.xml";

/// The retrieved class with no `packageVersions` item.
const ACCOUNTS_CLASS: &str = "retrieved/68.0/classes/ACCT_Accounts_TDTM.cls-meta.xml";

#[test]
fn a_changed_scalar_changes_only_the_text_of_its_element() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let written = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
    assert_eq!(
        written,
        xml.replace(
            "<apiVersion>53.0</apiVersion>",
            "<apiVersion>67.0</apiVersion>"
        )
    );
}

#[test]
fn an_unchanged_part_keeps_its_order_comments_attributes_and_empty_elements() {
    let xml = format!(
        "<?xml version='1.0'?>\n<!-- before -->\n<ApexClass fqn=\"MyClass\" xmlns='{NAMESPACE}'>\n\
         \t<status>Active</status>\n\t<!-- between -->\n\t<apiVersion>66.0</apiVersion>\n\
         \t<fullName/>\n\t<packageVersions a=\"1\"><minorNumber>0</minorNumber><?b?><majorNumber>1</majorNumber></packageVersions>\n\
         \t<content></content>\n</ApexClass>\n<!-- after -->\n"
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.status = Some(ApexCodeUnitStatus::Deleted);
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
    apply(&mut document, &value);
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn a_list_item_is_appended_after_the_last_item_with_the_indentation_of_its_neighbours() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions.push(version(2, 5));
    });
    let appended = "    <packageVersions>\n        <majorNumber>2</majorNumber>\n        <minorNumber>5</minorNumber>\n    </packageVersions>\n";
    assert_eq!(
        written,
        xml.replace("    <status>", &format!("{appended}    <status>"))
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

/// The body of a class with the three items 1, 2 and 3, of which the first two hold an element
/// that `PackageVersion` does not declare.
fn three_items_with_undeclared_content() -> String {
    format!(
        "    {}\n    {}\n    {}\n",
        item_with(1, "x"),
        item_with(2, "y"),
        item(3)
    )
}

#[test]
fn an_item_that_only_shifts_position_keeps_its_nodes() {
    // Items 1, 2, 3 become 2, 3, 4: item 1 is removed, item 4 is inserted, and items 2 and 3
    // keep what `PackageVersion` does not declare.
    let xml = class(&three_items_with_undeclared_content());
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions.remove(0);
        class.package_versions.push(version(4, 0));
    });
    assert_eq!(
        written,
        class(&format!(
            "    {}\n    {}\n    {}\n",
            item_with(2, "y"),
            item(3),
            inserted_item(4)
        ))
    );
}

#[test]
fn removing_the_first_and_the_last_item_keeps_the_nodes_of_the_item_between() {
    let xml = class(&three_items_with_undeclared_content());
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions.remove(2);
        class.package_versions.remove(0);
    });
    assert_eq!(written, class(&format!("    {}\n", item_with(2, "y"))));
}

#[test]
fn an_item_that_moved_backward_is_removed_and_inserted() {
    // The new order is 3, 1, 2. Item 3 is matched; items 1 and 2 stand before it in `base`, so
    // they are removed and their serializations are inserted after item 3.
    let xml = class(&format!(
        "    {}\n    {}\n    {}\n",
        item_with(1, "x"),
        item_with(2, "y"),
        item_with(3, "z")
    ));
    let written = updated!(ApexClass, &xml, |class| {
        let first = class.package_versions.remove(0);
        let second = class.package_versions.remove(0);
        class.package_versions.push(first);
        class.package_versions.push(second);
    });
    assert_eq!(
        written,
        class(&format!(
            "    {}\n    {}\n    {}\n",
            item_with(3, "z"),
            inserted_item(1),
            inserted_item(2)
        ))
    );
}

#[test]
fn items_between_two_matches_are_paired_in_order_and_merged() {
    // Items 2 and 3 change and items 1 and 4 do not: the two changed items face the two items
    // they replace, so each keeps its undeclared content.
    let xml = class(&format!(
        "    {}\n    {}\n    {}\n    {}\n",
        item_with(1, "a"),
        item_with(2, "b"),
        item_with(3, "c"),
        item_with(4, "d")
    ));
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions[1].minor_number = 7;
        class.package_versions[2].minor_number = 8;
    });
    assert_eq!(
        written,
        xml.replacen(
            "<majorNumber>2</majorNumber><minorNumber>0<",
            "<majorNumber>2</majorNumber><minorNumber>7<",
            1
        )
        .replacen(
            "<majorNumber>3</majorNumber><minorNumber>0<",
            "<majorNumber>3</majorNumber><minorNumber>8<",
            1
        )
    );
}

#[test]
fn runs_of_different_length_between_two_matches_are_removed_and_inserted() {
    // Item 2 is replaced by two items: the runs differ in length, so item 2 is removed with its
    // undeclared content and the two new items are inserted where it stood.
    let xml = class(&format!(
        "    {}\n    {}\n    {}\n",
        item_with(1, "a"),
        item_with(2, "b"),
        item_with(3, "c")
    ));
    let written = updated!(ApexClass, &xml, |class| {
        class.package_versions[1] = version(8, 0);
        class.package_versions.insert(2, version(9, 0));
    });
    assert_eq!(
        written,
        class(&format!(
            "    {}\n    {}\n    {}\n    {}\n",
            item_with(1, "a"),
            inserted_item(8),
            inserted_item(9),
            item_with(3, "c")
        ))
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

/// A document with an element the struct does not declare does not read as the type, so the
/// update is refused for the elements, each listed by its path, and the document is unchanged.
#[test]
fn a_document_with_an_element_the_struct_does_not_declare_is_refused_and_left_unchanged() {
    let xml = class(
        "    <unknown>\n        <deep a=\"1\">text</deep>\n    </unknown>\n    <apiVersion>66.0</apiVersion>\n    \
         <status>Active</status>\n    <other/>\n",
    );
    let mut document = Document::parse(&xml).expect("the document parses");
    let mut value = ApexClass::new(decimal("70.0"));
    value.package_versions.push(version(1, 1));
    let error = document.update(&value).expect_err("an undeclared element");
    let UpdateError::Read(XmlError::Undeclared(elements)) = &error else {
        panic!("{error:?}");
    };
    let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
    assert_eq!(paths, ["ApexClass/unknown", "ApexClass/other"]);
    assert!(!format!("{error} {error:?}").contains("text"), "{error:?}");
    assert_eq!(document.to_xml(), xml);
}

/// What the struct does not declare and a typed read accepts stays where it is: comments,
/// processing instructions and attributes.
#[test]
fn content_the_struct_does_not_declare_and_a_read_accepts_survives() {
    let xml = class(
        "    <!-- unknown\n        deep -->\n    <apiVersion a=\"1\">66.0</apiVersion>\n    \
         <status>Active</status>\n    <?other text?>\n",
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.api_version = decimal("70.0");
        class.package_versions.push(version(1, 1));
    });
    assert_eq!(
        written,
        class(
            "    <!-- unknown\n        deep -->\n    <apiVersion a=\"1\">70.0</apiVersion>\n    \
             <packageVersions>\n        <majorNumber>1</majorNumber>\n        <minorNumber>1</minorNumber>\n    </packageVersions>\n    \
             <status>Active</status>\n    <?other text?>\n"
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
                 <packageVersions>{newline}{indent}{indent}<majorNumber>1</majorNumber>{newline}{indent}{indent}\
                 <minorNumber>2</minorNumber>{newline}{indent}</packageVersions>{newline}{indent}\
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
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/customMetadata/Data_Import_Object_Mapping_Set.Default_Object_Mapping_Set.md",
    ))
    .expect("the fixture is readable");
    let written = updated!(CustomMetadata, &xml, |record| {
        record
            .values
            .push(record_value(value(Some("xsd:string"), None, Some("x"))));
    });
    assert_eq!(
        written,
        xml.replace(
            &format!("<CustomMetadata xmlns=\"{NAMESPACE}\">"),
            &format!("<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">")
        )
        .replace(
            "    <protected>true</protected>\n",
            "    <protected>true</protected>\n    \
             <values>\n        <field>F__c</field>\n        <value xsi:type=\"xsd:string\">x</value>\n    </values>\n"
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
             <values>\n        <field>F__c</field>\n        <value xsi:type=\"xsd:int\">1</value>\n    </values>\n</CustomMetadata>\n"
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
            "    <label>L</label>\n    <values>\n        <field>F__c</field>\n        <value xsi:type=\"xsd:string\">x</value>\n    </values>\n"
        )
    );
}

#[test]
fn an_xsi_nil_attribute_is_set_and_cleared() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/customMetadata/Custom_Notification.Elevate_Advert.md",
    ))
    .expect("the fixture is readable");
    let nil = updated!(CustomMetadata, &xml, |record| {
        record.values[0].value = Some(value(None, Some("true"), None));
    });
    assert_eq!(
        nil,
        xml.replace(
            "<value xsi:type=\"xsd:string\">USNonElevateCustomers</value>",
            "<value xsi:nil=\"true\"></value>"
        )
    );
    let cleared = updated!(CustomMetadata, &nil, |record| {
        record.values[0].value = Some(value(
            Some("xsd:string"),
            None,
            Some("USNonElevateCustomers"),
        ));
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
    let xml =
        fs::read_to_string(fixture_path(CUSTOM_SETTINGS_CLASS)).expect("the fixture is readable");
    let mut document = Document::parse(&xml).expect("parses");
    let mut value: ApexClass = document.read().expect("reads");
    value.package_versions.remove(1);
    value.package_versions.push(version(7, 7));
    value.full_name = Some("N".to_owned());
    apply(&mut document, &value);
    let once = document.to_xml();
    apply(&mut document, &value);
    assert_eq!(document.to_xml(), once);
    assert_eq!(document.read::<ApexClass>().expect("reads"), value);
}

#[test]
fn a_document_of_another_type_is_refused_and_left_unchanged() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/triggers/TDTM_Account.trigger-meta.xml",
    ))
    .expect("the fixture is readable");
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
    // Text that is not a number, and text that is not a value the enum declares.
    for element in [
        "<apiVersion>Secret-state</apiVersion>",
        "<status>Secret-state</status>",
    ] {
        let xml = format!("<ApexClass xmlns=\"{NAMESPACE}\">{element}</ApexClass>");
        let mut document = Document::parse(&xml).expect("parses");
        let error = document
            .update(&ApexClass::default())
            .expect_err("does not read");
        assert!(matches!(error, UpdateError::Read(_)), "{error:?}");
        assert!(std::error::Error::source(&error).is_some());
        assert!(!error.to_string().contains("Secret-state"), "{error}");
        assert_eq!(document.to_xml(), xml);
    }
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
    value.status = Some(ApexCodeUnitStatus::Active);
    apply(&mut document, &value);
    assert_eq!(
        document.to_xml(),
        format!("<ApexClass xmlns=\"{NAMESPACE}\"><status>Active</status></ApexClass>")
    );
}

#[test]
fn new_elements_keep_the_order_of_the_serialized_value() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("N".to_owned());
        class.content = Some("C".to_owned());
        class.package_versions.push(version(1, 2));
    });
    let appended = "    <packageVersions>\n        <majorNumber>1</majorNumber>\n        <minorNumber>2</minorNumber>\n    </packageVersions>\n";
    assert_eq!(
        written,
        xml.replace(
            "    <apiVersion>",
            "    <fullName>N</fullName>\n    <content>C</content>\n    <apiVersion>"
        )
        .replace("    <status>", &format!("{appended}    <status>"))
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
    apply(&mut typed_update, &typed);
    assert_eq!(typed_update.to_xml(), document.to_xml());
}

#[test]
fn a_component_is_refused_by_a_document_of_another_type() {
    let component = parse_component("ApexClass", &class("")).expect("parses");
    let xml = format!("<CustomMetadata xmlns=\"{NAMESPACE}\"/>");
    let mut document = Document::parse(&xml).expect("parses");
    let error = update_component(&mut document, &*component).expect_err("another type");
    assert!(
        matches!(
            &error,
            UpdateError::RootMismatch { expected } if expected == "ApexClass"
        ),
        "{error:?}"
    );
    assert_eq!(document.to_xml(), xml);
    let broken = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\"><apiVersion>Secret-state</apiVersion></ApexClass>"
    );
    let mut document = Document::parse(&broken).expect("parses");
    let error = update_component(&mut document, &*component).expect_err("does not read");
    assert!(matches!(error, UpdateError::Read(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "the document does not read as the type of the value"
    );
    assert_eq!(document.to_xml(), broken);
}

#[test]
fn a_text_with_references_is_compared_as_it_decodes() {
    for reference in ["A&amp;B &#67;", "A&#38;B C", "&#x41;&amp;B C"] {
        let xml = format!(
            "<ApexClass xmlns=\"{NAMESPACE}\">\n  <fullName>{reference}</fullName>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
        );
        // The value the text decodes to is set again: the text stays as written.
        let unchanged = updated!(ApexClass, &xml, |class| {
            class.full_name = class.full_name.take();
        });
        assert_eq!(unchanged, xml, "{reference}");
        // Another element changes: the text with references stays as written.
        let other = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
        assert_eq!(other, xml.replace("66.0", "67.0"), "{reference}");
        // The value with the references changes: the text is the serializer's.
        let changed = updated!(ApexClass, &xml, |class| {
            class.full_name = Some("A<B".to_owned());
        });
        assert_eq!(changed, xml.replace(reference, "A&lt;B"), "{reference}");
    }
}

#[test]
fn a_text_equal_after_decoding_is_not_rewritten() {
    // `&#38;` and `&amp;` decode to the same text, so setting the value that the text decodes
    // to leaves the character reference as written.
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">\n  <fullName>A&#38;B</fullName>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("A&B".to_owned());
    });
    assert_eq!(written, xml);
}

#[test]
fn removal_is_done_with_crlf_line_endings_and_with_tab_indentation() {
    for (newline, indent) in [("\r\n", "  "), ("\n", "\t"), ("\r\n", "\t")] {
        let xml = format!(
            "<ApexClass xmlns=\"{NAMESPACE}\">{newline}{indent}<fullName>N</fullName>{newline}{indent}\
             <apiVersion>66.0</apiVersion>{newline}{indent}<content>C</content>{newline}{indent}\
             <status>Active</status>{newline}</ApexClass>{newline}"
        );
        let written = updated!(ApexClass, &xml, |class| {
            class.full_name = None;
            class.content = None;
        });
        assert_eq!(
            written,
            format!(
                "<ApexClass xmlns=\"{NAMESPACE}\">{newline}{indent}<apiVersion>66.0</apiVersion>{newline}{indent}\
                 <status>Active</status>{newline}</ApexClass>{newline}"
            ),
            "{newline:?} {indent:?}"
        );
    }
}

#[test]
fn an_unchanged_text_in_a_cdata_section_stays_as_written() {
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">\n  <content><![CDATA[a < b ]]]]><![CDATA[> c]]></content>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
    );
    let written = updated!(ApexClass, &xml, |class| class.api_version = decimal("67.0"));
    assert_eq!(written, xml.replace("66.0", "67.0"));
    let same = updated!(ApexClass, &xml, |class| {
        class.content = Some("a < b ]]> c".to_owned());
    });
    assert_eq!(same, xml);
}

#[test]
fn a_text_that_changes_replaces_a_cdata_section_and_the_sequence_that_ends_one() {
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">\n  <content><![CDATA[a < b]]></content>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.content = Some("x ]]> y & z".to_owned());
    });
    assert_eq!(
        written,
        format!(
            "<ApexClass xmlns=\"{NAMESPACE}\">\n  <content>x ]]&gt; y &amp; z</content>\n  <apiVersion>66.0</apiVersion>\n</ApexClass>\n"
        )
    );
}

#[test]
fn an_attribute_value_with_a_double_quote_is_written_into_a_tag_that_quotes_with_single_quotes() {
    let xml = format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <values>\n        \
         <field>F__c</field>\n        <value xsi:type='xsd:string'>x</value>\n    </values>\n</CustomMetadata>\n"
    );
    let written = updated!(CustomMetadata, &xml, |record| {
        record.values[0].value = Some(value(Some("a\"b'c"), None, Some("x")));
    });
    let tag = written
        .split("<value ")
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .expect("the value tag is there");
    assert!(tag.starts_with("xsi:type='"), "{tag}");
    let document = Document::parse(&written).expect("the result is well formed");
    let record: CustomMetadata = document.read().expect("the result reads");
    assert_eq!(
        record.values[0]
            .value
            .as_ref()
            .and_then(|v| v.xsi_type.as_deref()),
        Some("a\"b'c")
    );
}

#[test]
fn a_value_nested_deeper_than_the_limit_is_refused_and_leaves_the_document_unchanged() {
    let mut definition = MLDataDefinition::default();
    let mut field = MLField::default();
    for _ in 0..Limits::DEFAULT.max_depth() {
        field = MLField {
            related_field: Some(Box::new(field)),
            ..MLField::default()
        };
    }
    definition.join_fields.push(field);
    let xml = MLDataDefinition::default()
        .to_metadata_xml()
        .expect("serializes");
    let mut document = Document::parse(&xml).expect("parses");
    let error = document.update(&definition).expect_err("too deep");
    assert!(matches!(error, UpdateError::Serialized(_)), "{error:?}");
    assert_eq!(document.to_xml(), xml);
}

/// A suite document that lists `names`, one on each line.
fn suite_of<S: AsRef<str>>(names: &[S]) -> String {
    let mut xml = format!("<ApexTestSuite xmlns=\"{NAMESPACE}\">\n");
    for name in names {
        xml.push_str(&format!(
            "  <testClassName>{}</testClassName>\n",
            name.as_ref()
        ));
    }
    xml.push_str("</ApexTestSuite>\n");
    xml
}

fn suite(count: usize) -> String {
    suite_of(
        &(0..count)
            .map(|index| format!("C{index}"))
            .collect::<Vec<_>>(),
    )
}

/// Updates a suite of `count` items with the value that `change` makes of the names, checks
/// the text, and returns the seconds the update took.
fn timed_suite_update(count: usize, change: fn(Vec<String>) -> Vec<String>) -> f64 {
    let mut document = Document::parse(&suite(count)).expect("parses");
    let mut value: ApexTestSuite = document.read().expect("reads");
    value.test_class_name = change(value.test_class_name);
    let started = std::time::Instant::now();
    document.update(&value).expect("updates");
    let seconds = started.elapsed().as_secs_f64();
    let read: ApexTestSuite = document.read().expect("reads");
    assert_eq!(read, value);
    assert_eq!(document.to_xml(), suite_of(&value.test_class_name));
    seconds
}

/// The number of items of the smaller of the two lists a growth test times.
const SMALL_LIST: usize = 25_000;

/// The factor by which the time of a list four times as long may exceed the time of the
/// shorter one. A linear merge takes four times as long; a quadratic one sixteen times.
const GROWTH_LIMIT: f64 = 12.0;

/// Times the update of `SMALL_LIST` items and of four times as many, each as the best of
/// three runs, and requires the longer list to take less than `GROWTH_LIMIT` times as long.
fn assert_linear_growth(name: &str, change: fn(Vec<String>) -> Vec<String>) {
    let best = |count: usize| {
        (0..3)
            .map(|_| timed_suite_update(count, change))
            .fold(f64::MAX, f64::min)
    };
    let (small, large) = (best(SMALL_LIST), best(4 * SMALL_LIST));
    let ratio = large / small;
    println!(
        "{name}: {SMALL_LIST} items {small:.4} s, {} items {large:.4} s, ratio {ratio:.2}",
        4 * SMALL_LIST
    );
    assert!(ratio < GROWTH_LIMIT, "{name}: ratio {ratio:.2}");
}

#[test]
fn a_long_list_is_emptied_in_near_linear_time() {
    assert_linear_growth("emptied", |_| Vec::new());
}

#[test]
fn a_long_list_with_every_second_item_removed_is_updated_in_near_linear_time() {
    assert_linear_growth("every second removed", |names| {
        names.into_iter().step_by(2).collect()
    });
}

#[test]
fn a_long_list_with_as_many_items_inserted_is_updated_in_near_linear_time() {
    assert_linear_growth("inserted", |mut names| {
        let added = names.len();
        names.extend((0..added).map(|index| format!("N{index}")));
        names
    });
}

#[test]
fn a_long_list_with_every_item_replaced_is_updated_in_near_linear_time() {
    assert_linear_growth("replaced", |names| {
        (0..=names.len()).map(|index| format!("R{index}")).collect()
    });
}

#[test]
fn an_element_inserted_under_a_prefixed_root_is_in_the_metadata_namespace() {
    let xml = format!(
        "<md:ApexClass xmlns:md=\"{NAMESPACE}\">\n  <md:apiVersion>66.0</md:apiVersion>\n</md:ApexClass>\n"
    );
    let written = updated!(ApexClass, &xml, |class| {
        class.full_name = Some("N".to_owned());
        class.package_versions.push(version(1, 2));
    });
    assert_eq!(
        written,
        format!(
            "<md:ApexClass xmlns:md=\"{NAMESPACE}\">\n  <md:fullName>N</md:fullName>\n  <md:apiVersion>66.0</md:apiVersion>\n  \
             <md:packageVersions>\n    <md:majorNumber>1</md:majorNumber>\n    <md:minorNumber>2</md:minorNumber>\n  </md:packageVersions>\n</md:ApexClass>\n"
        )
    );
}

#[test]
fn an_insertion_into_a_parent_with_only_a_comment_goes_after_the_comment() {
    let xml = format!("<ApexClass xmlns=\"{NAMESPACE}\">\n  <!-- c -->\n</ApexClass>\n");
    let mut document = Document::parse(&xml).expect("parses");
    let mut value: ApexClass = document.read().expect("reads");
    value.full_name = Some("N".to_owned());
    apply(&mut document, &value);
    assert_eq!(
        document.to_xml(),
        format!(
            "<ApexClass xmlns=\"{NAMESPACE}\">\n  <!-- c -->\n  <fullName>N</fullName>\n</ApexClass>\n"
        )
    );
}

#[test]
fn a_comment_above_a_removed_element_is_kept() {
    let xml = class("    <!-- about the name -->\n    <fullName>N</fullName>\n    <apiVersion>66.0</apiVersion>\n");
    let written = updated!(ApexClass, &xml, |class| class.full_name = None);
    assert_eq!(
        written,
        class("    <!-- about the name -->\n    <apiVersion>66.0</apiVersion>\n")
    );
}

/// A type whose root element has an attribute.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Gadget {
    #[serde(rename = "@kind")]
    kind: String,
    name: String,
}

static GADGET_FIELDS: [FieldDescriptor; 1] = [FieldDescriptor::new(
    "name",
    "name",
    Presence::Required,
    Multiplicity::One,
    FieldTarget::Scalar(ScalarKind::String),
)];
static GADGET_DESCRIPTOR: TypeDescriptor = TypeDescriptor::new(
    "Gadget",
    Some("Gadget"),
    TypeKind::MetadataComponent,
    "tests::gadget",
    "gadget",
)
.with_fields(&GADGET_FIELDS);

impl Described for Gadget {
    const DESCRIPTOR: &'static TypeDescriptor = &GADGET_DESCRIPTOR;
}

impl MetadataType for Gadget {
    const METADATA_TYPE_NAME: &'static str = "Gadget";

    fn api_name(&self) -> Option<&str> {
        Some(&self.name)
    }
}

#[test]
fn an_attribute_of_the_root_the_type_declares_is_updated() {
    let xml = format!(
        "<Gadget xmlns=\"{NAMESPACE}\" kind=\"a\" extra=\"x\">\n  <!-- c -->\n  <name>n</name>\n</Gadget>\n"
    );
    let written = updated!(Gadget, &xml, |gadget| gadget.kind = "b".to_owned());
    assert_eq!(written, xml.replace("kind=\"a\"", "kind=\"b\""));
}

#[test]
fn a_document_parsed_with_larger_limits_is_not_read_or_updated_past_the_typed_read_bound() {
    let depth = Limits::DEFAULT.max_depth() + 2;
    let mut field = MLField::default();
    for _ in 0..depth {
        field = MLField {
            related_field: Some(Box::new(field)),
            ..MLField::default()
        };
    }
    let mut definition = MLDataDefinition::default();
    definition.join_fields.push(field);
    let xml = definition.to_metadata_xml().expect("serializes");
    assert!(Document::parse(&xml).is_err(), "deeper than the default");
    let limits = Limits::DEFAULT.with_max_depth(2 * depth);
    let mut document = Document::parse_within(&xml, &limits).expect("parses under larger limits");
    assert_eq!(document.limits(), &limits);
    let before = document.to_xml();
    assert!(
        document.read::<MLDataDefinition>().is_err(),
        "a typed read stops at the bound whatever the limits allow"
    );
    let error = document
        .update(&MLDataDefinition::default())
        .expect_err("an update reads the document first");
    assert!(matches!(error, UpdateError::Read(_)), "{error:?}");
    assert_eq!(document.to_xml(), before);
    assert_eq!(document.limits(), &limits);
}

#[test]
fn a_document_updated_twice_from_equal_documents_gives_equal_text() {
    let xml =
        fs::read_to_string(fixture_path(CUSTOM_SETTINGS_CLASS)).expect("the fixture is readable");
    let results: Vec<String> = (0..2)
        .map(|_| {
            updated!(ApexClass, &xml, |class| {
                class.package_versions.remove(0);
                class.package_versions.push(version(9, 9));
                class.package_versions[0].minor_number = 4;
            })
        })
        .collect();
    assert_eq!(results[0], results[1]);
}

/// Updates the document of an `ApexClass` that holds `body` with the class `change` makes and
/// returns the error of the update, or the text of the result.
fn try_update(body: &str, change: impl FnOnce(&mut ApexClass)) -> Result<String, UpdateError> {
    let mut document = Document::parse(&class(body)).expect("the document parses");
    let mut value: ApexClass = document.read().expect("the document reads");
    change(&mut value);
    document.update(&value)?;
    Ok(document.to_xml())
}

#[test]
fn a_text_that_does_not_read_back_as_written_is_still_written() {
    let body = "    <apiVersion>66.0</apiVersion>\n";
    let texts = [
        ("an empty string", ""),
        ("padding", "  padded\t"),
        ("a line ending", "a\r\nb"),
        ("a lone carriage return", "a\rb"),
        ("whitespace only", " \n "),
        ("a character reference", "a&#13;b"),
    ];
    let refused: Vec<String> = texts
        .into_iter()
        .filter_map(|(name, text)| {
            let outcome = try_update(body, |class| class.full_name = Some(text.to_owned()));
            outcome.err().map(|error| format!("{name}: {error:?}"))
        })
        .collect();
    assert!(refused.is_empty(), "{refused:#?}");
}

#[test]
fn an_empty_list_is_written() {
    let xml = fs::read_to_string(fixture_path(ACCOUNTS_CLASS)).expect("the fixture is readable");
    let mut document = Document::parse(&xml).expect("the document parses");
    let mut value: ApexClass = document.read().expect("the document reads");
    value.package_versions = Vec::new();
    document.update(&value).expect("the update is accepted");
    assert_eq!(document.to_xml(), xml);
}

#[test]
fn an_insertion_into_a_document_with_no_line_ending_copies_no_whitespace() {
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">{}<apiVersion>66.0</apiVersion></ApexClass>",
        " ".repeat(4096)
    );
    let mut document = Document::parse(&xml).expect("parses");
    let mut value: ApexClass = document.read().expect("reads");
    value.package_versions = (0..5000).map(|major| version(major, 0)).collect();
    apply(&mut document, &value);
    // The items are in the compact form of the serializer, after the element that precedes
    // them, and the run of spaces stays where it was.
    let items: String = (0..5000).map(item).collect();
    assert!(
        document.to_xml()
            == format!(
                "<ApexClass xmlns=\"{NAMESPACE}\">{}<apiVersion>66.0</apiVersion>{items}</ApexClass>",
                " ".repeat(4096)
            ),
        "the text of the result differs from the expected text"
    );
}

/// A `CustomMetadata` document whose one `values` item holds `old_value` as written.
fn record_holding(old_value: &str) -> String {
    format!(
        "<CustomMetadata xmlns=\"{NAMESPACE}\" xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\">\n    <values>\n        \
         <field>F__c</field>\n        {old_value}\n    </values>\n</CustomMetadata>\n"
    )
}

/// An element that holds text and an element its type does not declare does not read, so an
/// update of its text is refused for the element and the document is unchanged. What the
/// merge does with the text of such an element is tested on the three texts of a merge, in
/// the unit tests of the document module.
#[test]
fn an_update_of_the_text_of_an_element_with_an_undeclared_child_is_refused() {
    for old_value in [
        "<value xsi:type=\"xsd:string\"><u/>\n</value>",
        "<value xsi:type=\"xsd:string\">\n  <u/>\n</value>",
        "<value xsi:type=\"xsd:string\"><u/>old\n</value>",
        "<value xsi:type=\"xsd:string\">old<u/>\n</value>",
        "<value xsi:type=\"xsd:string\">\n  <u/>old\n</value>",
        "<value xsi:type=\"xsd:string\">\n  <u/>\n  old\n</value>",
    ] {
        let xml = record_holding(old_value);
        let mut document = Document::parse(&xml).expect("the document parses");
        let mut record = CustomMetadata::default();
        let mut item = CustomMetadataValue::new("F__c");
        item.value = Some(value(Some("xsd:string"), None, Some("new")));
        record.values.push(item);
        let error = document.update(&record).expect_err(old_value);
        let UpdateError::Read(XmlError::Undeclared(elements)) = &error else {
            panic!("{old_value}: {error:?}");
        };
        let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
        assert_eq!(paths, ["CustomMetadata/values/value/u"], "{old_value}");
        assert_eq!(document.to_xml(), xml, "{old_value}");
    }
}

/// A comment in an element that holds text goes with the text when the text changes, and an
/// attribute the type does not declare stays.
#[test]
fn a_comment_in_an_element_goes_with_its_text_when_the_text_changes() {
    let xml = record_holding("<value xsi:type=\"xsd:string\" u=\"1\"><!--u-->old\n</value>");
    let mut document = Document::parse(&xml).expect("the document parses");
    let mut record: CustomMetadata = document.read().expect("the document reads");
    record.values[0].value = Some(value(Some("xsd:string"), None, Some("new")));
    apply(&mut document, &record);
    assert_eq!(
        document.to_xml(),
        record_holding("<value xsi:type=\"xsd:string\" u=\"1\">new</value>")
    );
}

/// Updates the document `xml`, whose one `values` item holds a value with a bare `type` or
/// `nil` attribute, so that the value is `changed`, and returns the result of the update with
/// the text of the document afterwards.
fn update_with_bare_attribute(
    xml: &str,
    changed: Option<XsiValue>,
) -> (Result<(), UpdateError>, String) {
    let mut document = Document::parse(xml).expect("the document parses");
    let mut record: CustomMetadata = document.read().expect("the document reads");
    record.values[0].value = changed;
    let result = document.update(&record);
    (result, document.to_xml())
}

#[test]
fn an_update_that_changes_the_type_or_nil_of_a_value_with_a_bare_attribute_is_refused() {
    // `type` and `nil` in no namespace read as `xsi:type` and `xsi:nil`, and are not matched
    // with the attributes of the instance namespace that the update writes.
    let typed = record_holding("<value type=\"xsd:string\">x</value>");
    let nil = record_holding("<value nil=\"true\"/>");
    for (name, xml, changed) in [
        (
            "another type",
            &typed,
            value(Some("xsd:int"), None, Some("x")),
        ),
        ("type removed", &typed, value(None, None, Some("x"))),
        ("nil set", &typed, value(None, Some("true"), None)),
        ("nil removed", &nil, value(None, None, None)),
    ] {
        let (result, text) = update_with_bare_attribute(xml, Some(changed));
        assert!(
            matches!(result, Err(UpdateError::NotApplied { .. })),
            "{name}: {result:?}"
        );
        assert_eq!(&text, xml, "{name}: a refused update leaves the document");
    }
}

#[test]
fn an_update_that_changes_other_parts_of_a_value_with_a_bare_attribute_keeps_the_attribute() {
    let typed = record_holding("<value type=\"xsd:string\">x</value>");
    let (result, text) =
        update_with_bare_attribute(&typed, Some(value(Some("xsd:string"), None, Some("y"))));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(text, typed.replace(">x<", ">y<"));
    // An attribute of the instance namespace is written beside a bare attribute of the other
    // name when the result reads back as the value.
    let nil = record_holding("<value nil=\"true\"/>");
    let (result, text) =
        update_with_bare_attribute(&nil, Some(value(Some("xsd:int"), Some("true"), None)));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        text,
        nil.replace(
            "<value nil=\"true\"/>",
            "<value nil=\"true\" xsi:type=\"xsd:int\"/>"
        )
    );
}
