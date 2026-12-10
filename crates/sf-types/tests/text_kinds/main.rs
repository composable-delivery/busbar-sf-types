//! Reads every value of each field that has a
//! [`TextKind`](busbar_sf_types::descriptor::TextKind) in the retrieves of one org at three API
//! versions, and checks that the value has the form the kind states.
//!
//! - An [`ObjectName`](busbar_sf_types::text::ObjectName) is an API name. It need not name an
//!   object the corpus holds: a permission set of the retrieves names a custom object that
//!   they do not hold.
//! - A [`FieldPath`](busbar_sf_types::text::FieldPath) is two API names joined by one `.`.
//! - A [`Formula`](busbar_sf_types::text::Formula) is any text: the corpus says only that the
//!   field is read.
//!
//! The test pins, for each corpus, how many values of each kind it read.
//! `cargo test --test text_kinds -- --nocapture` prints the count of each field.

#[path = "../corpus_files/mod.rs"]
mod corpus_files;

use busbar_sf_types::descriptor::{catalog, FieldTarget, TextKind, TypeDescriptor};
use corpus_files::{corpus_documents, CorpusDocument, CORPORA};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::BTreeMap;

/// `(corpus, object names, field paths, formulas)`.
const EXPECTED: &[(&str, usize, usize, usize)] = &[
    ("66.0", 8752, 351_442, 60),
    ("67.0", 8752, 351_442, 60),
    ("68.0", 8752, 351_442, 60),
];

/// Returns the one metadata component type whose name is `root`.
fn component(root: &str) -> Option<&'static TypeDescriptor> {
    let mut named = catalog()
        .types_named(root)
        .filter(|descriptor| descriptor.kind().is_metadata_component());
    match (named.next(), named.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

/// What an open element of a document is, by the descriptor of the element that holds it.
enum Open {
    /// An element of a generated struct.
    Struct(&'static TypeDescriptor),
    /// A string field with a kind.
    Text {
        kind: TextKind,
        /// The field, as `Type.field`.
        field: String,
        /// The text read so far.
        text: String,
    },
    /// Any other element.
    Other,
}

/// One value of a field with a kind.
struct Value {
    kind: TextKind,
    /// The field, as `Type.field`.
    field: String,
    text: String,
}

/// Returns every value of a field with a kind in `document`, read as `descriptor`.
fn values(document: &CorpusDocument, descriptor: &'static TypeDescriptor) -> Vec<Value> {
    let mut reader = Reader::from_str(&document.xml);
    let mut open: Vec<Open> = Vec::new();
    let mut found = Vec::new();
    loop {
        match reader.read_event().expect("a corpus document is XML") {
            Event::Start(start) => {
                let name: &str = start.local_name().into_inner();
                let next = match open.last() {
                    None => Open::Struct(descriptor),
                    Some(Open::Struct(holder)) => match holder.field(name) {
                        Some(field) => match (field.text_kind(), field.target()) {
                            (Some(kind), _) => Open::Text {
                                kind,
                                field: format!("{}.{name}", holder.rust_name()),
                                text: String::new(),
                            },
                            (None, FieldTarget::Type(_)) => {
                                field.target_type().map_or(Open::Other, Open::Struct)
                            }
                            (None, _) => Open::Other,
                        },
                        None => Open::Other,
                    },
                    Some(Open::Text { .. } | Open::Other) => Open::Other,
                };
                open.push(next);
            }
            Event::Text(text) => {
                if let Some(Open::Text { text: read, .. }) = open.last_mut() {
                    let raw: &str = &text;
                    read.push_str(raw);
                }
            }
            Event::CData(text) => {
                if let Some(Open::Text { text: read, .. }) = open.last_mut() {
                    let raw: &str = &text;
                    read.push_str(raw);
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(Open::Text { text: read, .. }) = open.last_mut() {
                    let name: &str = &reference;
                    read.push('&');
                    read.push_str(name);
                    read.push(';');
                }
            }
            Event::End(_) => {
                if let Some(Open::Text { kind, field, text }) = open.pop() {
                    found.push(Value { kind, field, text });
                }
            }
            Event::Eof => return found,
            _ => {}
        }
    }
}

/// Returns whether `text` is an API name: an ASCII letter, then ASCII letters, digits and `_`.
fn is_api_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[test]
fn every_value_of_a_field_with_a_kind_has_the_form_of_the_kind() {
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    let mut by_field: BTreeMap<(String, TextKind), usize> = BTreeMap::new();
    for (name, directory) in CORPORA {
        let documents = corpus_documents(directory);
        let (mut object_names, mut field_paths, mut formulas) = (0, 0, 0);
        for document in &documents {
            let Some(descriptor) = component(&document.root) else {
                continue;
            };
            for value in values(document, descriptor) {
                *by_field
                    .entry((value.field.clone(), value.kind))
                    .or_default() += 1;
                let well_formed = match value.kind {
                    TextKind::ObjectName => {
                        object_names += 1;
                        is_api_name(&value.text)
                    }
                    TextKind::FieldPath => {
                        field_paths += 1;
                        value.text.split_once('.').is_some_and(|(object, field)| {
                            is_api_name(object) && is_api_name(field)
                        })
                    }
                    TextKind::Formula => {
                        formulas += 1;
                        true
                    }
                    other => panic!("the test does not know the kind {other:?}"),
                };
                if !well_formed {
                    wrong.push(format!(
                        "{}: {} {:?} is not a {:?}",
                        document.path, value.field, value.text, value.kind
                    ));
                }
            }
        }
        found.push((name, object_names, field_paths, formulas));
    }
    for ((field, kind), count) in &by_field {
        println!("{count:>8}  {field} ({kind:?})");
    }
    assert!(
        wrong.is_empty(),
        "{} values:\n{}",
        wrong.len(),
        wrong
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    let expected: Vec<(&str, usize, usize, usize)> = EXPECTED.to_vec();
    assert_eq!(found, expected);
}
