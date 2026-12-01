//! `Document` over every fixture file: the text comes back byte for byte, and the typed read
//! agrees with the parse functions of `dyn_component`.
//!
//! A failure prints paths and byte offsets, never text of a document.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::document::{Document, DocumentError};
use busbar_sf_types::dyn_component::{
    parse_component, parse_component_strict, read_component, DynComponent, ParseComponentError,
};
use busbar_sf_types::SUPPORTED_API_VERSIONS;

use crate::corpus_files::{corpus_files, root_name, CORPORA, FIXTURES};

/// The API version every document here is checked as: the latest.
const LATEST: ApiVersion = SUPPORTED_API_VERSIONS.until();

/// `(corpus, reason, count)` of the files `Document::parse` refuses.
const EXPECTED_REFUSED: &[(&str, &str, usize)] = &[];

/// `(corpus, files, accepted)`: the files that were read as text, and the files of them that
/// `Document::parse` accepted.
const EXPECTED_ACCEPTED: &[(&str, usize, usize)] = &[
    ("npsp-source", 9651, 9651),
    ("npsp-mdapi", 791, 791),
    ("sdr", 686, 686),
];

/// `(corpus, accepted, refused, unknown type)` of the typed read of every file whose text has
/// a root element, through [`read_component`].
const EXPECTED_TYPED: &[(&str, usize, usize, usize)] = &[
    ("npsp-source", 9648, 3, 0),
    ("npsp-mdapi", 791, 0, 0),
    ("sdr", 599, 0, 87),
];

/// The reason `Document::parse` refused a file, without the offset.
fn reason(error: &DocumentError) -> &'static str {
    match error {
        DocumentError::InputTooLarge { .. } => "input too large",
        DocumentError::TooDeep { .. } => "too deep",
        DocumentError::NameTooLong { .. } => "name too long",
        DocumentError::TooManyAttributes { .. } => "too many attributes",
        DocumentError::TooManyNodes { .. } => "too many nodes",
        DocumentError::NotWellFormed { .. } => "not well formed",
        DocumentError::DocumentTypeDeclaration => "document type declaration",
        DocumentError::NoRoot => "no root element",
        DocumentError::TrailingContent => "content after the root",
        _ => "other refusal",
    }
}

/// The byte offset of the first difference between two texts.
fn first_difference(a: &str, b: &str) -> usize {
    a.bytes()
        .zip(b.bytes())
        .position(|(x, y)| x != y)
        .unwrap_or_else(|| a.len().min(b.len()))
}

/// `(corpus, path relative to the fixtures, text)` of a file that is UTF-8 text.
type Text = (&'static str, String, String);

/// `(corpus, path relative to the fixtures)` of a file that is not UTF-8.
type NotUtf8 = (&'static str, String);

/// Every file of every corpus, split into the files that are UTF-8 text and the files that
/// are not.
pub(super) fn texts() -> (Vec<Text>, Vec<NotUtf8>) {
    let root = Path::new(FIXTURES);
    let mut texts = Vec::new();
    let mut not_utf8 = Vec::new();
    for (corpus, directory) in CORPORA {
        for file in corpus_files(&root.join(directory)) {
            let relative = file
                .strip_prefix(root)
                .expect("a corpus file lies below the fixtures directory")
                .display()
                .to_string();
            let bytes = fs::read(&file).expect("a fixture file is readable");
            match String::from_utf8(bytes) {
                Ok(text) => texts.push((corpus, relative, text)),
                Err(_) => not_utf8.push((corpus, relative)),
            }
        }
    }
    (texts, not_utf8)
}

#[test]
fn every_accepted_file_comes_back_byte_for_byte() {
    let (texts, not_utf8) = texts();
    assert!(
        not_utf8.is_empty(),
        "files that are not UTF-8: {}",
        not_utf8
            .iter()
            .map(|(_, path)| path.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut files: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut refused: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
    let mut changed = Vec::new();
    for (corpus, path, text) in &texts {
        let counts = files.entry(corpus).or_default();
        counts.0 += 1;
        match Document::parse(text) {
            Ok(document) => {
                counts.1 += 1;
                let written = document.to_xml();
                if written != *text {
                    changed.push(format!(
                        "    {path}: differs at byte {}",
                        first_difference(text, &written)
                    ));
                }
            }
            Err(error) => {
                let detail = match error {
                    DocumentError::NotWellFormed { offset } => format!("{path} at byte {offset}"),
                    _ => path.clone(),
                };
                refused
                    .entry((corpus, reason(&error)))
                    .or_default()
                    .push(detail);
            }
        }
    }

    let mut findings = Vec::new();
    if !changed.is_empty() {
        findings.push(format!(
            "files whose written text differs from the text parsed:\n{}",
            changed.join("\n")
        ));
    }
    let computed: Vec<(String, String, usize)> = refused
        .iter()
        .map(|((corpus, reason), paths)| ((*corpus).to_owned(), (*reason).to_owned(), paths.len()))
        .collect();
    let expected: Vec<(String, String, usize)> = EXPECTED_REFUSED
        .iter()
        .map(|&(corpus, reason, count)| (corpus.to_owned(), reason.to_owned(), count))
        .collect();
    if computed != expected {
        findings.push(format!(
            "refused files, expected {expected:?}, found {computed:?}"
        ));
        for ((corpus, reason), paths) in &refused {
            findings.push(format!("  {corpus}, {reason}:"));
            findings.extend(paths.iter().map(|path| format!("    {path}")));
        }
    }
    let accepted: Vec<(String, usize, usize)> = files
        .iter()
        .map(|(corpus, &(read, parsed))| ((*corpus).to_owned(), read, parsed))
        .collect();
    let expected: Vec<(String, usize, usize)> = EXPECTED_ACCEPTED
        .iter()
        .map(|&(corpus, read, parsed)| (corpus.to_owned(), read, parsed))
        .collect();
    let mut sorted = expected.clone();
    sorted.sort();
    if accepted != sorted {
        findings.push(format!(
            "files read and accepted, expected {sorted:?}, found {accepted:?}"
        ));
    }
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

/// What a read of a document produced, with the component's `Debug` text when it was accepted.
#[derive(PartialEq, Eq)]
enum Outcome {
    Accepted(String),
    Refused,
    UnknownType,
}

impl Outcome {
    fn of(result: Result<Box<dyn DynComponent>, ParseComponentError>) -> Self {
        match result {
            Ok(component) => Self::Accepted(format!("{component:?}")),
            Err(ParseComponentError::UnknownType { .. }) => Self::UnknownType,
            Err(_) => Self::Refused,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Accepted(_) => "accepted",
            Self::Refused => "refused",
            Self::UnknownType => "unknown type",
        }
    }
}

#[test]
fn the_typed_read_accepts_and_refuses_what_the_parse_functions_do() {
    let (texts, _) = texts();
    let mut typed_counts: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    let mut disagreements = Vec::new();
    for (corpus, path, text) in &texts {
        let Some(root) = root_name(text) else {
            continue;
        };
        let lenient = Outcome::of(parse_component(&root, text));
        let strict = parse_component_strict(&root, LATEST, text);
        let strict_undeclared = matches!(
            strict,
            Err(ParseComponentError::Undeclared(_) | ParseComponentError::UndeclaredValues(_))
        );
        let strict = Outcome::of(strict);
        let typed = match Document::parse(text) {
            Ok(document) => Outcome::of(read_component(&root, &document)),
            Err(_) => Outcome::Refused,
        };
        let counts = typed_counts.entry(corpus).or_default();
        match typed {
            Outcome::Accepted(_) => counts.0 += 1,
            Outcome::Refused => counts.1 += 1,
            Outcome::UnknownType => counts.2 += 1,
        }
        // The typed read ignores an undeclared element and keeps an undeclared enum value as
        // `parse_component` does, so it is compared with the strict parse only where the
        // strict parse found neither.
        if typed != lenient {
            disagreements.push(format!(
                "    {path}: typed read {}, parse_component {}",
                typed.name(),
                lenient.name()
            ));
        } else if !strict_undeclared && typed != strict {
            disagreements.push(format!(
                "    {path}: typed read {}, parse_component_strict {}",
                typed.name(),
                strict.name()
            ));
        }
    }
    let computed: Vec<(String, usize, usize, usize)> = typed_counts
        .iter()
        .map(|(corpus, &(accepted, refused, unknown))| {
            ((*corpus).to_owned(), accepted, refused, unknown)
        })
        .collect();
    let mut expected: Vec<(String, usize, usize, usize)> = EXPECTED_TYPED
        .iter()
        .map(|&(corpus, a, r, u)| (corpus.to_owned(), a, r, u))
        .collect();
    expected.sort();
    assert!(
        disagreements.is_empty() && computed == expected,
        "typed read, expected {expected:?}, found {computed:?}; disagreements:\n{}",
        disagreements.join("\n")
    );
}
