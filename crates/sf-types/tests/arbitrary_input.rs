//! Property tests over arbitrary text and over XML that is nearly well formed: no reader
//! panics, and a text that [`Document::parse`] accepts is written back byte for byte.

#![cfg(all(
    feature = "apex",
    feature = "permissions",
    feature = "dyn-component",
    feature = "canonical",
    feature = "registry"
))]

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::descriptor::{undeclared_elements, Described};
use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::parse_component;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::permissions::PermissionSet;
use busbar_sf_types::registry::{self, child_components};
use busbar_sf_types::traits::XmlSerializable;
use proptest::prelude::*;

/// Offers `text` to every reader. A panic fails the property; an error is a fine answer.
fn read_with_every_reader(text: &str) -> Result<(), TestCaseError> {
    let parsed = Document::parse(text);
    let class = ApexClass::from_metadata_xml(text);
    let set = PermissionSet::from_metadata_xml(text);
    let checked = undeclared_elements(ApexClass::DESCRIPTOR, text);
    let dynamic = parse_component("PermissionSet", text);
    let object = registry::type_named("CustomObject").expect("registered");
    let _ = child_components(object, text);

    match parsed {
        Ok(document) => {
            prop_assert_eq!(document.to_xml(), text);
            prop_assert_eq!(Document::parse(&document.to_xml()), Ok(document.clone()));
            let options = Options::default();
            let _ = canonical::digest(&document, ApexClass::DESCRIPTOR, &options);
            let _ = canonical::digest(&document, PermissionSet::DESCRIPTOR, &options);
        }
        // The typed readers scan under the same limits, so what the tree refuses they refuse.
        Err(_) => {
            prop_assert!(class.is_err());
            prop_assert!(set.is_err());
            prop_assert!(checked.is_err());
            prop_assert!(dynamic.is_err());
        }
    }
    Ok(())
}

/// A name: of a field of the types read here, or one they do not declare.
fn name() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("ApexClass".to_owned()),
        Just("PermissionSet".to_owned()),
        Just("apiVersion".to_owned()),
        Just("status".to_owned()),
        Just("label".to_owned()),
        Just("fieldPermissions".to_owned()),
        Just("field".to_owned()),
        Just("editable".to_owned()),
        Just("fields".to_owned()),
        Just("fullName".to_owned()),
        "[a-z]{1,6}(:[a-z]{1,6})?",
    ]
}

/// Content that stands between tags, well formed or not.
fn leaf() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("66.0".to_owned()),
        Just("true".to_owned()),
        Just("Active".to_owned()),
        Just("&amp;&#65;".to_owned()),
        Just("<!-- c -->".to_owned()),
        Just("<![CDATA[<x>]]>".to_owned()),
        Just("<?pi data?>".to_owned()),
        Just("\r\n\t ".to_owned()),
        "[^<&]{0,12}",
    ]
}

fn attributes() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("xmlns=\"http://soap.sforce.com/2006/04/metadata\"".to_owned()),
            Just("xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"".to_owned()),
            Just("xsi:nil=\"true\"".to_owned()),
            Just("xsi:type='xsd:string'".to_owned()),
            "[a-z]{1,4}=\"[^<&\"]{0,8}\"",
        ],
        0..3,
    )
    .prop_map(|list| list.iter().map(|a| format!(" {a}")).collect())
}

fn element() -> impl Strategy<Value = String> {
    leaf().prop_recursive(5, 48, 6, |inner| {
        (
            name(),
            attributes(),
            prop::collection::vec(inner, 0..6),
            any::<bool>(),
        )
            .prop_map(|(name, attributes, children, collapse)| {
                if children.is_empty() && collapse {
                    format!("<{name}{attributes}/>")
                } else {
                    format!("<{name}{attributes}>{}</{name}>", children.concat())
                }
            })
    })
}

/// A document with a root element, and the things that may stand around one.
fn document() -> impl Strategy<Value = String> {
    (
        prop_oneof![Just(""), Just("\u{feff}"), Just("\u{feff}\u{feff}")],
        any::<bool>(),
        prop_oneof![Just("ApexClass"), Just("PermissionSet")],
        attributes(),
        prop::collection::vec(element(), 0..6),
        "[ \n]{0,3}",
    )
        .prop_map(|(bom, declaration, root, attributes, children, tail)| {
            let declaration = if declaration {
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
            } else {
                ""
            };
            format!(
                "{bom}{declaration}<{root}{attributes}>{}</{root}>{tail}",
                children.concat()
            )
        })
}

/// A document with a piece of it removed and something put in its place.
fn broken_document() -> impl Strategy<Value = String> {
    (
        document(),
        any::<prop::sample::Index>(),
        0_usize..12,
        prop_oneof![
            Just(String::new()),
            Just("<".to_owned()),
            Just(">".to_owned()),
            Just("&".to_owned()),
            Just("\0".to_owned()),
            Just("\"".to_owned()),
            Just("<!DOCTYPE a>".to_owned()),
            Just("<!--".to_owned()),
            Just("]]>".to_owned()),
            "\\PC{0,4}",
        ],
    )
        .prop_map(|(xml, at, removed, inserted)| {
            let characters: Vec<char> = xml.chars().collect();
            let at = at.index(characters.len() + 1);
            let after = (at + removed).min(characters.len());
            let mut out: String = characters[..at].iter().collect();
            out.push_str(&inserted);
            out.extend(&characters[after..]);
            out
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn arbitrary_text_is_read_or_refused(text in any::<String>()) {
        read_with_every_reader(&text)?;
    }

    #[test]
    fn markup_characters_in_any_order_are_read_or_refused(
        text in "[<>/?!\\[\\]=&;#'\" \ta-zA-Z0-9:\\-]{0,64}"
    ) {
        read_with_every_reader(&text)?;
    }

    #[test]
    fn a_well_formed_document_is_written_back_byte_for_byte(xml in document()) {
        read_with_every_reader(&xml)?;
    }

    #[test]
    fn a_nearly_well_formed_document_is_read_or_refused(xml in broken_document()) {
        read_with_every_reader(&xml)?;
    }
}

/// The share of generated documents that parse is what makes the round-trip property mean
/// something.
#[test]
fn most_generated_documents_parse() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    let mut runner = TestRunner::deterministic();
    let strategy = document();
    let parsed = (0..256)
        .filter(|_| {
            let xml = strategy.new_tree(&mut runner).expect("generates").current();
            Document::parse(&xml).is_ok()
        })
        .count();
    assert!(parsed > 128, "only {parsed} of 256 parsed");
}
