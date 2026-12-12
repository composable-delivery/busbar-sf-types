//! Reads every value of each field that has a
//! [`TextKind`](busbar_sf_types::descriptor::TextKind) in the retrieves of one org at three API
//! versions, and parses each as the type of its kind.
//!
//! - An [`ObjectName`] is an API name. It need not name an object the corpus holds: a
//!   permission set of the retrieves names a custom object that they do not hold.
//! - A [`FieldPath`] is two API names joined by one `.`.
//! - A [`Formula`](busbar_sf_types::text::Formula) is any text: the corpus says only that the
//!   field is read.
//!
//! An empty element of an optional field is no value: the crate reads it as absent, so the test
//! counts it under its kind and does not parse it. An empty element of a required field is
//! parsed, and refused.
//!
//! The test pins, for each corpus, how many values of each kind it read and how many of them
//! were empty elements of optional fields.
//! `cargo test --test text_kinds -- --nocapture` prints the count of each field.

#[path = "../corpus_files/mod.rs"]
mod corpus_files;

use busbar_sf_types::descriptor::{catalog, FieldTarget, Presence, TextKind, TypeDescriptor};
use busbar_sf_types::text::{FieldPath, ObjectName};
use corpus_files::{corpus_documents, CorpusDocument, CORPORA};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::BTreeMap;

/// `(corpus, object names, field paths, formulas, empty elements of optional fields)`. The last
/// count is of values the three before it also count.
const EXPECTED: &[(&str, usize, usize, usize, usize)] = &[
    ("66.0", 8766, 352_466, 60, 3),
    ("67.0", 8766, 352_466, 60, 3),
    ("68.0", 8766, 352_466, 60, 3),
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
        /// Whether the field may be absent.
        optional: bool,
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
    /// Whether the field may be absent.
    optional: bool,
    /// The field, as `Type.field`.
    field: String,
    text: String,
}

/// What the element `name` is, inside the innermost open element `holder` of a document whose
/// root is read as `descriptor`.
fn element(holder: Option<&Open>, descriptor: &'static TypeDescriptor, name: &str) -> Open {
    let holder = match holder {
        None => return Open::Struct(descriptor),
        Some(Open::Struct(holder)) => holder,
        Some(Open::Text { .. } | Open::Other) => return Open::Other,
    };
    let Some(field) = holder.field(name) else {
        return Open::Other;
    };
    match (field.text_kind(), field.target()) {
        (Some(kind), _) => Open::Text {
            kind,
            optional: field.presence() == Presence::Optional,
            field: format!("{}.{name}", holder.rust_name()),
            text: String::new(),
        },
        (None, FieldTarget::Type(_)) => field.target_type().map_or(Open::Other, Open::Struct),
        (None, _) => Open::Other,
    }
}

impl Open {
    /// The value of the element once it is complete, when it is a string field with a kind.
    fn into_value(self) -> Option<Value> {
        match self {
            Open::Text {
                kind,
                optional,
                field,
                text,
            } => Some(Value {
                kind,
                optional,
                field,
                text,
            }),
            Open::Struct(_) | Open::Other => None,
        }
    }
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
                let next = element(open.last(), descriptor, name);
                open.push(next);
            }
            // `<name/>` is the element opened and closed with no text.
            Event::Empty(start) => {
                let name: &str = start.local_name().into_inner();
                found.extend(element(open.last(), descriptor, name).into_value());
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
            Event::End(_) => found.extend(open.pop().and_then(Open::into_value)),
            Event::Eof => return found,
            _ => {}
        }
    }
}

#[test]
fn every_value_of_a_field_with_a_kind_parses_as_the_type_of_the_kind() {
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    let mut by_field: BTreeMap<(String, TextKind), usize> = BTreeMap::new();
    for (name, directory) in CORPORA {
        let documents = corpus_documents(directory);
        let (mut object_names, mut field_paths, mut formulas, mut absent) = (0, 0, 0, 0);
        for document in &documents {
            let Some(descriptor) = component(&document.root) else {
                continue;
            };
            for value in values(document, descriptor) {
                *by_field
                    .entry((value.field.clone(), value.kind))
                    .or_default() += 1;
                let is_absent = value.optional && value.text.is_empty();
                absent += usize::from(is_absent);
                let present = (!is_absent).then_some(value.text.as_str());
                let refusal = match value.kind {
                    TextKind::ObjectName => {
                        object_names += 1;
                        present
                            .and_then(|text| text.parse::<ObjectName>().err())
                            .map(|error| error.to_string())
                    }
                    TextKind::FieldPath => {
                        field_paths += 1;
                        present
                            .and_then(|text| text.parse::<FieldPath>().err())
                            .map(|error| error.to_string())
                    }
                    TextKind::Formula => {
                        formulas += 1;
                        None
                    }
                    other => panic!("the test does not know the kind {other:?}"),
                };
                if let Some(refusal) = refusal {
                    wrong.push(format!("{}: {}: {refusal}", document.path, value.field));
                }
            }
        }
        found.push((name, object_names, field_paths, formulas, absent));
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
    let expected: Vec<(&str, usize, usize, usize, usize)> = EXPECTED.to_vec();
    assert_eq!(found, expected);
}
