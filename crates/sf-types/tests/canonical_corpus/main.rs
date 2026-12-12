//! Reads every metadata document of the retrieves of one org at three API versions in its
//! canonical form, and prints what it finds: how many documents have a form, the problems of
//! those that have none, and the unclassified lists of more than one item, which a
//! comparison cannot say are the same when only their order differs.
//!
//! The test pins the counts of each corpus, and checks that each digest is the digest of the
//! same document read again and of the document as [`Document::to_xml`] writes it.
//! `cargo test --test canonical_corpus -- --nocapture` prints the report.

#[path = "../corpus_files/mod.rs"]
mod corpus_files;

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::descriptor::{catalog, TypeDescriptor};
use busbar_sf_types::document::Document;
use corpus_files::{corpus_documents, CORPORA};
use std::collections::BTreeMap;

/// `(corpus, documents, digested, refused, with an unclassified list of more than one item)`.
const EXPECTED: &[(&str, usize, usize, usize, usize)] = &[
    ("66.0", 6020, 6020, 0, 3251),
    ("67.0", 6034, 6034, 0, 3251),
    ("68.0", 6068, 6068, 0, 3253),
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

#[test]
fn every_document_of_the_corpora_is_read_in_its_canonical_form() {
    let options = Options::new();
    let mut found = Vec::new();
    let mut lists: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (name, directory) in CORPORA {
        let documents = corpus_documents(directory);
        let mut digested = 0;
        let mut with_lists = 0;
        let mut refused: BTreeMap<String, usize> = BTreeMap::new();
        for file in &documents {
            let Some(descriptor) = component(&file.root) else {
                *refused
                    .entry(format!("no one type named {}", file.root))
                    .or_default() += 1;
                continue;
            };
            let document = Document::parse(&file.xml).expect("a corpus document parses");
            match canonical::digest(&document, descriptor, &options) {
                Ok(digests) => {
                    digested += 1;
                    let again = canonical::digest(&document, descriptor, &options)
                        .expect("a document read again has a form");
                    assert_eq!(again, digests, "{}", file.path);
                    let written = Document::parse(&document.to_xml()).expect("written text parses");
                    let written = canonical::digest(&written, descriptor, &options)
                        .expect("written text has a form");
                    assert_eq!(written, digests, "{}", file.path);
                    if !digests.unclassified().is_empty() {
                        with_lists += 1;
                    }
                    for list in digests.unclassified() {
                        let entry = lists.entry(list.path().to_owned()).or_default();
                        entry.0 += 1;
                        entry.1 += list.lists();
                    }
                }
                Err(error) => {
                    for problem in error.problems() {
                        let schema: String = problem
                            .path()
                            .split('/')
                            .map(|part| part.split('[').next().unwrap_or(part))
                            .collect::<Vec<_>>()
                            .join("/");
                        *refused
                            .entry(format!("{schema}: {}", problem.kind()))
                            .or_default() += 1;
                    }
                }
            }
        }
        let refused_documents = documents.len() - digested;
        println!(
            "{name}: {} documents, {digested} digested, {refused_documents} refused, {with_lists} with an unclassified list of more than one item",
            documents.len()
        );
        for (problem, count) in &refused {
            println!("  refused {count:>5}  {problem}");
        }
        found.push((
            name,
            documents.len(),
            digested,
            refused_documents,
            with_lists,
        ));
    }
    let mut ranked: Vec<(&String, &(usize, usize))> = lists.iter().collect();
    ranked.sort_by(|a, b| {
        b.1 .0
            .cmp(&a.1 .0)
            .then(b.1 .1.cmp(&a.1 .1))
            .then(a.0.cmp(b.0))
    });
    println!(
        "{} schema paths hold an unclassified list of more than one item; the top 40 by documents (documents, lists):",
        ranked.len()
    );
    for (path, (documents, occurrences)) in ranked.iter().take(40) {
        println!("  {documents:>5} {occurrences:>6}  {path}");
    }
    let expected: Vec<(&str, usize, usize, usize, usize)> = EXPECTED.to_vec();
    assert_eq!(found, expected);
}
