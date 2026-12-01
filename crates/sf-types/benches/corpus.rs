//! Throughput of reading, parsing and writing the metadata documents of three public
//! repositories that parse strictly.
//!
//! Each corpus is one Criterion group whose throughput is the total bytes of its documents;
//! every iteration covers the whole set. The documents are the ones the `corpus` test pins as
//! parsing strictly: the benchmark panics when the number that parse differs from the pinned
//! number, so what it measures cannot change without notice, and it prints the number of
//! documents and bytes of each group.
//!
//! | Function | Measures |
//! |---|---|
//! | `read_events` | the XML reader alone, with no typed parse |
//! | `scan_and_parse_lenient` | [`parse_component`]: the scan for undeclared elements, then the typed parse |
//! | `scan_and_parse_strict` | [`parse_component_strict`]: the same scan and parse, refusing a document with an undeclared element |
//! | `write` | [`DynComponent::erased_to_metadata_xml`] |
//!
//! Neither parse function can be called without the scan, so no function measures the typed
//! parse alone.
use std::fs;
use std::hint::black_box;
use std::path::Path;

use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use busbar_sf_types::SUPPORTED_API_VERSIONS;
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use quick_xml::events::Event;
use quick_xml::Reader;

/// The API version every document here is checked as: the latest.
const LATEST: ApiVersion = SUPPORTED_API_VERSIONS.until();

#[path = "../tests/corpus_files/mod.rs"]
mod corpus_files;

use corpus_files::{corpus_files, root_name, CORPORA, FIXTURES};

/// The number of documents of each corpus that parse strictly, as pinned by the `corpus` test.
const PARSING_DOCUMENTS: [(&str, usize); 3] =
    [("npsp-source", 9648), ("npsp-mdapi", 791), ("sdr", 599)];

/// A document that parses strictly: its root element name and text.
struct Document {
    type_name: String,
    xml: String,
}

/// Loads the documents of the corpus `name` in `directory` that parse strictly, in path order.
///
/// # Panics
///
/// Panics when a file is not readable text, when a file has no root element, or when the number
/// of documents that parse strictly is not the pinned number.
fn load(name: &str, directory: &str) -> Vec<Document> {
    let mut documents = Vec::new();
    for file in corpus_files(&Path::new(FIXTURES).join(directory)) {
        let xml = fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("{} is not readable text: {error}", file.display()));
        let type_name =
            root_name(&xml).unwrap_or_else(|| panic!("{} has no root element", file.display()));
        if parse_component_strict(&type_name, LATEST, &xml).is_ok() {
            documents.push(Document { type_name, xml });
        }
    }
    let pinned = PARSING_DOCUMENTS
        .iter()
        .find(|(corpus, _)| *corpus == name)
        .map(|&(_, count)| count)
        .unwrap_or_else(|| panic!("no pinned document count for the corpus {name}"));
    assert_eq!(
        documents.len(),
        pinned,
        "the documents of {name} that parse strictly are not the pinned number"
    );
    documents
}

fn read_to_end(xml: &str) {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader
            .read_event()
            .expect("a parsed document is well formed")
        {
            Event::Eof => break,
            event => {
                black_box(event);
            }
        }
    }
}

fn corpus(criterion: &mut Criterion) {
    for (name, directory) in CORPORA {
        let documents = load(name, directory);
        let bytes: usize = documents.iter().map(|document| document.xml.len()).sum();
        println!("{name}: {} documents, {bytes} bytes", documents.len());
        let components: Vec<Box<dyn DynComponent>> = documents
            .iter()
            .map(|document| {
                parse_component(&document.type_name, &document.xml)
                    .expect("a strictly parsed document parses")
            })
            .collect();

        let mut group = criterion.benchmark_group(name);
        group.sample_size(10);
        group.throughput(Throughput::Bytes(bytes as u64));
        group.bench_function("read_events", |bencher| {
            bencher.iter(|| {
                for document in &documents {
                    read_to_end(black_box(&document.xml));
                }
            });
        });
        group.bench_function("scan_and_parse_lenient", |bencher| {
            bencher.iter(|| {
                for document in &documents {
                    black_box(parse_component(
                        black_box(&document.type_name),
                        black_box(&document.xml),
                    ))
                    .ok();
                }
            });
        });
        group.bench_function("scan_and_parse_strict", |bencher| {
            bencher.iter(|| {
                for document in &documents {
                    black_box(parse_component_strict(
                        black_box(&document.type_name),
                        LATEST,
                        black_box(&document.xml),
                    ))
                    .ok();
                }
            });
        });
        group.bench_function("write", |bencher| {
            bencher.iter(|| {
                for component in &components {
                    black_box(black_box(component).erased_to_metadata_xml()).ok();
                }
            });
        });
        group.finish();
    }
}

criterion_group!(benches, corpus);
criterion_main!(benches);
