//! Throughput of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]) that parse strictly.
//!
//! The corpus is one Criterion group whose throughput is the total bytes of its documents;
//! every iteration covers the whole set. The documents are the ones the `corpus` test pins as
//! parsing strictly: the benchmark panics when the number that parse differs from the pinned
//! number, so what it measures cannot change without notice, and it prints the number of
//! documents and bytes of the group.
//!
//! | Function | Measures |
//! |---|---|
//! | `read_events` | the XML reader alone, with no typed parse |
//! | `scan_and_parse_lenient` | `parse_component`: the scan for undeclared elements, then the typed parse |
//! | `scan_and_parse_strict` | `parse_component_strict`: the same scan and parse, refusing a document with an undeclared element |
//! | `write` | `DynComponent::erased_to_metadata_xml` |
//!
//! Neither parse function can be called without the scan, so no function measures the typed
//! parse alone.
use criterion::{criterion_group, criterion_main, Criterion};

mod parsing_documents;
mod throughput;

use parsing_documents::{load_latest, CorpusDocument};

fn corpus(criterion: &mut Criterion) {
    let (name, documents) = load_latest();
    let documents: Vec<&CorpusDocument> = documents.iter().collect();
    throughput::measure(criterion, name, &documents);
}

criterion_group!(benches, corpus);
criterion_main!(benches);
