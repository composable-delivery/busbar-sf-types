//! Hostile documents, offered to every entry point that reads a document's text: each is
//! refused with the error that names what is wrong, or read, and no reader panics or runs away.
//!
//! `hostile_document.rs` and `hostile_readers.rs` cover attributes and namespace declarations.
//! This file covers depth, input size, names, node counts, document type declarations, broken
//! and oddly encoded text, and long lists.

#![cfg(all(
    feature = "apex",
    feature = "permissions",
    feature = "dyn-component",
    feature = "canonical",
    feature = "registry"
))]

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::component::MetadataType;
use busbar_sf_types::descriptor::{
    nil_required_elements, undeclared_elements, undeclared_values, Described,
};
use busbar_sf_types::document::{Document, DocumentError, Limits};
use busbar_sf_types::dyn_component::{parse_component, ParseComponentError};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::permissions::PermissionSet;
use busbar_sf_types::registry::{self, child_components};
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use std::time::{Duration, Instant};

/// Generous for the dev profile on a loaded machine: each document here is at most 32 MiB.
const TIME_BOUND: Duration = Duration::from_secs(60);

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// The [`DocumentError`] an [`XmlError`] carries.
fn document_error(error: &XmlError) -> Option<DocumentError> {
    match error {
        XmlError::Deserialize(source) => source.downcast_ref::<DocumentError>().cloned(),
        _ => None,
    }
}

/// Asserts that every reader that applies [`Limits::DEFAULT`] refuses `xml` with `expected`.
fn assert_refused_everywhere(xml: &str, expected: &DocumentError, what: &str) {
    let start = Instant::now();

    assert_eq!(
        Document::parse(xml).err().as_ref(),
        Some(expected),
        "Document::parse, {what}"
    );

    let errors = [
        ("from_metadata_xml", ApexClass::from_metadata_xml(xml).err()),
        (
            "undeclared_elements",
            undeclared_elements(ApexClass::DESCRIPTOR, xml).err(),
        ),
        (
            "undeclared_values",
            undeclared_values(ApexClass::DESCRIPTOR, xml).err(),
        ),
        (
            "nil_required_elements",
            nil_required_elements(ApexClass::DESCRIPTOR, xml).err(),
        ),
    ];
    for (reader, error) in errors {
        assert_eq!(
            error.as_ref().and_then(document_error).as_ref(),
            Some(expected),
            "{reader}, {what}: {error:?}"
        );
    }

    match parse_component(ApexClass::XML_ROOT_ELEMENT, xml) {
        Err(ParseComponentError::Xml(error)) => assert_eq!(
            document_error(&error).as_ref(),
            Some(expected),
            "parse_component, {what}"
        ),
        other => panic!("parse_component, {what}: {other:?}"),
    }

    // `canonical::digest` takes a `Document`, so `Document::parse` above is its refusal.
    assert!(
        start.elapsed() < TIME_BOUND,
        "{what}: {:?}",
        start.elapsed()
    );
}

/// An `ApexClass` whose elements are nested `depth` deep, the root included.
fn nested(depth: usize) -> String {
    format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">{}{}</ApexClass>",
        "<a>".repeat(depth - 1),
        "</a>".repeat(depth - 1)
    )
}

/// A well-formed `ApexClass` of exactly `bytes` bytes.
fn padded(bytes: usize) -> String {
    let head = format!("<ApexClass xmlns=\"{NAMESPACE}\"><apiVersion>66.0</apiVersion>");
    let tail = "</ApexClass>";
    let mut xml = String::with_capacity(bytes);
    xml.push_str(&head);
    xml.extend(std::iter::repeat_n(' ', bytes - head.len() - tail.len()));
    xml.push_str(tail);
    xml
}

#[test]
fn nesting_past_the_depth_limit_is_refused_by_every_reader() {
    let limit = Limits::DEFAULT.max_depth();
    assert_eq!(limit, 128);
    assert!(Document::parse(&nested(limit)).is_ok());
    assert_refused_everywhere(
        &nested(limit + 1),
        &DocumentError::TooDeep { limit },
        "129 levels",
    );
    assert_refused_everywhere(
        &nested(100_000),
        &DocumentError::TooDeep { limit },
        "100,000 levels",
    );
}

#[test]
fn a_tree_parsed_under_a_raised_depth_limit_uses_no_call_stack_and_is_not_read_typed() {
    let depth = 200_000;
    let xml = nested(depth);
    let limits = Limits::DEFAULT.with_max_depth(depth);
    let document = Document::parse_within(&xml, &limits).expect("parses");
    assert_eq!(document.clone().to_xml(), xml);
    match document.read::<ApexClass>() {
        // The check of the document finds `a` undeclared before anything recurses.
        Err(XmlError::Undeclared(elements)) => assert_eq!(elements[0].path(), "ApexClass/a"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn input_at_the_size_limit_is_read_and_one_byte_more_is_refused() {
    let limit = Limits::DEFAULT.max_input_bytes();
    assert_eq!(limit, 32 * 1024 * 1024);
    let at = padded(limit);
    assert_eq!(at.len(), limit);
    let start = Instant::now();
    assert!(Document::parse(&at).is_ok());
    assert!(ApexClass::from_metadata_xml(&at).is_ok());
    assert!(start.elapsed() < TIME_BOUND, "{:?}", start.elapsed());

    assert_refused_everywhere(
        &padded(limit + 1),
        &DocumentError::InputTooLarge { limit },
        "32 MiB and one byte",
    );
}

#[test]
fn more_nodes_than_the_limit_are_refused_by_every_reader() {
    let limit = Limits::DEFAULT.max_nodes();
    // The root is one node, and each comment one more.
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">{}</ApexClass>",
        "<!---->".repeat(limit)
    );
    assert!(xml.len() < Limits::DEFAULT.max_input_bytes());
    assert_refused_everywhere(&xml, &DocumentError::TooManyNodes { limit }, "node count");
}

#[test]
fn a_name_longer_than_the_limit_is_refused_by_every_reader() {
    let limit = Limits::DEFAULT.max_name_len();
    let name = "n".repeat(limit + 1);
    let expected = DocumentError::NameTooLong { limit };
    for xml in [
        format!("<ApexClass><{name}/></ApexClass>"),
        format!("<ApexClass {name}=\"v\"/>"),
        format!("<{}/>", "n".repeat(1_000_000)),
    ] {
        assert_refused_everywhere(&xml, &expected, "a long name");
    }
}

#[test]
fn a_tag_with_too_many_attributes_is_refused_by_every_reader() {
    let limit = Limits::DEFAULT.max_attributes();
    let attributes: String = (0..=limit).map(|i| format!(" a{i}=\"v\"")).collect();
    assert_refused_everywhere(
        &format!("<ApexClass{attributes}/>"),
        &DocumentError::TooManyAttributes { limit },
        "65 attributes",
    );
}

#[test]
fn an_attribute_value_of_many_megabytes_is_read_and_kept() {
    let value = "v".repeat(16 * 1024 * 1024);
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\" big=\"{value}\"><apiVersion>66.0</apiVersion></ApexClass>"
    );
    let start = Instant::now();
    assert_eq!(Document::parse(&xml).expect("parses").to_xml(), xml);
    match ApexClass::from_metadata_xml(&xml) {
        Err(error @ XmlError::Undeclared(_)) => {
            // The message names the attribute and does not quote its value.
            assert!(error.to_string().len() < 1024);
        }
        other => panic!("{:?}", other.map(|_| ())),
    }
    assert!(start.elapsed() < TIME_BOUND, "{:?}", start.elapsed());
}

#[test]
fn document_type_declarations_and_entity_expansion_are_refused_by_every_reader() {
    let billion_laughs = concat!(
        "<?xml version=\"1.0\"?>\n",
        "<!DOCTYPE ApexClass [\n",
        "  <!ENTITY a \"aaaaaaaaaa\">\n",
        "  <!ENTITY b \"&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;\">\n",
        "  <!ENTITY c \"&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;\">\n",
        "  <!ENTITY d \"&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;\">\n",
        "  <!ENTITY e \"&d;&d;&d;&d;&d;&d;&d;&d;&d;&d;\">\n",
        "  <!ENTITY f \"&e;&e;&e;&e;&e;&e;&e;&e;&e;&e;\">\n",
        "  <!ENTITY g \"&f;&f;&f;&f;&f;&f;&f;&f;&f;&f;\">\n",
        "  <!ENTITY h \"&g;&g;&g;&g;&g;&g;&g;&g;&g;&g;\">\n",
        "  <!ENTITY i \"&h;&h;&h;&h;&h;&h;&h;&h;&h;&h;\">\n",
        "]>\n",
        "<ApexClass><status>&i;</status></ApexClass>",
    );
    for xml in [
        billion_laughs,
        "<!DOCTYPE ApexClass><ApexClass/>",
        "<!DOCTYPE ApexClass SYSTEM \"file:///etc/passwd\"><ApexClass/>",
        "<!DOCTYPE ApexClass [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><ApexClass>&x;</ApexClass>",
        "<ApexClass><!DOCTYPE ApexClass></ApexClass>",
        "<ApexClass/><!DOCTYPE ApexClass>",
    ] {
        assert_refused_everywhere(xml, &DocumentError::DocumentTypeDeclaration, xml);
    }
}

#[test]
fn an_entity_that_nothing_declares_is_refused_by_every_reader() {
    for (xml, offset) in [
        ("<ApexClass><status>&lol;</status></ApexClass>", 19),
        ("<ApexClass><status>&#0;</status></ApexClass>", 19),
        ("<ApexClass><status>&#xD800;</status></ApexClass>", 19),
        ("<ApexClass><status>&#x110000;</status></ApexClass>", 19),
        ("<ApexClass a=\"&lol;\"/>", 0),
    ] {
        assert_refused_everywhere(xml, &DocumentError::NotWellFormed { offset }, xml);
    }
}

#[test]
fn text_that_ends_early_is_refused_by_every_reader() {
    for xml in [
        "<",
        "<ApexClass",
        "<ApexClass>",
        "<ApexClass><status>",
        "<ApexClass><status></ApexClass>",
        "<ApexClass></ApexClass",
        "<ApexClass a=\"",
        "<ApexClass a=\"v",
        "<ApexClass><!-- ",
        "<ApexClass><![CDATA[",
        "<ApexClass><?pi",
        "<ApexClass>&amp",
        "<ApexClass></Other>",
        "</ApexClass>",
    ] {
        let error = Document::parse(xml).expect_err(xml);
        assert!(
            matches!(
                error,
                DocumentError::NotWellFormed { .. } | DocumentError::NoRoot
            ),
            "{xml:?}: {error:?}"
        );
        assert_refused_everywhere(xml, &error, xml);
    }
}

#[test]
fn text_that_is_not_one_element_is_refused_by_every_reader() {
    for xml in ["", " \n\t", "\u{feff}", "<!-- only a comment -->"] {
        assert_refused_everywhere(xml, &DocumentError::NoRoot, xml);
    }
    for xml in [
        "<ApexClass/><ApexClass/>",
        "<ApexClass/>text",
        "<ApexClass/>\0",
    ] {
        assert_refused_everywhere(xml, &DocumentError::TrailingContent, xml);
    }
}

/// A regression, found by the `document_parse` fuzz target: a tag with no name was accepted,
/// and the document's root had the empty name.
#[test]
fn a_tag_without_a_name_is_refused_by_every_reader() {
    for (xml, offset) in [
        ("< />", 0),
        ("< a/>", 0),
        ("<\t></>", 0),
        ("\n< />", 1),
        ("<ApexClass>< /></ApexClass>", 11),
    ] {
        assert_refused_everywhere(xml, &DocumentError::NotWellFormed { offset }, xml);
    }
}

/// A `&str` cannot hold invalid UTF-8, so bytes that are not UTF-8 are stopped by the caller's
/// conversion. What remains is what a lossy conversion, or a text in another encoding read as
/// UTF-8, hands to the readers.
#[test]
fn text_read_in_the_wrong_encoding_is_refused_and_does_not_panic() {
    // UTF-16, little and big endian, with their byte-order marks, converted lossily.
    let utf16le: Vec<u8> = "\u{feff}<ApexClass/>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let utf16be: Vec<u8> = "\u{feff}<ApexClass/>"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect();
    for bytes in [utf16le, utf16be] {
        assert!(std::str::from_utf8(&bytes).is_err());
        let text = String::from_utf8_lossy(&bytes);
        let error = Document::parse(&text).expect_err("not a document");
        assert!(
            matches!(
                error,
                DocumentError::NotWellFormed { .. }
                    | DocumentError::NoRoot
                    | DocumentError::TrailingContent
            ),
            "{error:?}"
        );
        assert_refused_everywhere(&text, &error, "UTF-16 read as UTF-8");
    }
}

/// A regression: a second byte-order mark once shifted every position by its length, so the
/// document was accepted, named its root wrongly and was written back with bytes missing.
#[test]
fn a_second_byte_order_mark_is_refused_by_every_reader() {
    for xml in [
        "\u{feff}\u{feff}<ApexClass/>",
        "\u{feff}\u{feff}<ApexClass><status>Active</status></ApexClass>",
        "\u{feff}\u{feff}<?xml version=\"1.0\"?><ApexClass/>",
        "\u{feff}\u{feff}\u{feff}<ApexClass/>",
    ] {
        assert_refused_everywhere(xml, &DocumentError::NotWellFormed { offset: 3 }, xml);
    }
}

/// XML 1.0 allows no NUL character. The scan refuses one written as a reference and outside the
/// root, and keeps one written literally inside an element: it does not check the characters
/// of the text. A document that reads holds it, byte for byte.
#[test]
fn a_literal_nul_inside_an_element_is_kept_and_not_refused() {
    let xml = format!(
        "<ApexClass xmlns=\"{NAMESPACE}\"><apiVersion>66.0</apiVersion><!-- \0 --></ApexClass>"
    );
    assert_eq!(Document::parse(&xml).expect("parses").to_xml(), xml);
    assert!(ApexClass::from_metadata_xml(&xml).is_ok());
}

#[test]
fn a_very_long_list_is_read_by_every_reader_in_bounded_time() {
    let count = 100_000;
    // The canonical form reads the list as a set keyed by `field`, so each item has its own.
    let items: String = (0..count)
        .map(|i| {
            format!(
                "<fieldPermissions><editable>true</editable><field>Account.F{i}__c</field>\
                 <readable>true</readable></fieldPermissions>"
            )
        })
        .collect();
    let xml =
        format!("<PermissionSet xmlns=\"{NAMESPACE}\">{items}<label>L</label></PermissionSet>");
    assert!(xml.len() < Limits::DEFAULT.max_input_bytes());
    let start = Instant::now();

    let document = Document::parse(&xml).expect("parses");
    assert_eq!(document.to_xml(), xml);
    let read: PermissionSet = document.read().expect("reads");
    assert_eq!(read.field_permissions.len(), count);
    let read = PermissionSet::from_metadata_xml(&xml).expect("reads");
    assert_eq!(read.field_permissions.len(), count);
    assert_eq!(
        undeclared_elements(PermissionSet::DESCRIPTOR, &xml).expect("checks"),
        []
    );
    assert!(parse_component("PermissionSet", &xml).is_ok());
    let options = Options::default();
    canonical::digest(&document, PermissionSet::DESCRIPTOR, &options).expect("digests");
    canonical::write(&document, PermissionSet::DESCRIPTOR, &options).expect("canonical");

    assert!(start.elapsed() < TIME_BOUND, "{:?}", start.elapsed());
}

/// The registry's reader of a parent's children has its own bounds, and takes no [`Limits`].
#[test]
fn child_components_refuses_deep_broken_and_entity_laden_documents() {
    let object = registry::type_named("CustomObject").expect("registered");
    for xml in [
        nested(registry::CHILDREN_MAX_DEPTH + 1),
        "<CustomObject><fields>".to_owned(),
        "<CustomObject/><CustomObject/>".to_owned(),
        String::new(),
        "<CustomObject><fields><fullName>&lol;</fullName></fields></CustomObject>".to_owned(),
    ] {
        let start = Instant::now();
        let error = child_components(object, &xml).expect_err("refused");
        assert!(matches!(error, XmlError::Deserialize(_)), "{error:?}");
        assert!(start.elapsed() < TIME_BOUND);
    }
}

#[test]
#[ignore = "open defect: child_components does not refuse a document type declaration"]
fn child_components_refuses_a_document_type_declaration() {
    let object = registry::type_named("CustomObject").expect("registered");
    let xml = "<!DOCTYPE CustomObject><CustomObject/>";
    assert!(child_components(object, xml).is_err());
}

#[test]
#[ignore = "open defect: child_components has no input size limit"]
fn child_components_refuses_input_over_the_size_limit() {
    let object = registry::type_named("CustomObject").expect("registered");
    let limit = Limits::DEFAULT.max_input_bytes();
    let xml = format!("<CustomObject>{}</CustomObject>", " ".repeat(limit));
    assert!(child_components(object, &xml).is_err());
}
