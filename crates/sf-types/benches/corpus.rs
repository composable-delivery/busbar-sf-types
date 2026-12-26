//! Throughput of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]) that parse.
//!
//! The corpus is one Criterion group whose throughput is the total bytes of its documents;
//! every iteration covers the whole set. The documents are the ones the `corpus` test pins as
//! parsing: the benchmark panics when the number that parse differs from the pinned
//! number, so what it measures cannot change without notice, and it prints the number of
//! documents and bytes of the group.
//!
//! | Function | Measures |
//! |---|---|
//! | `read_events` | the XML reader alone, with no typed parse |
//! | `parse` | `parse_component`: the scan that checks the document against its type, then the typed parse |
//! | `write` | `DynComponent::erased_to_metadata_xml` |
//!
//! No typed read can be called without the scan, so no function measures the typed parse
//! alone.
use criterion::{criterion_group, criterion_main, Criterion};

mod parsing_documents;
mod sampling;
mod throughput;

use parsing_documents::{load_latest, CorpusDocument};

fn corpus(criterion: &mut Criterion) {
    let (name, documents) = load_latest();
    let documents: Vec<&CorpusDocument> = documents.iter().collect();
    throughput::measure(criterion, name, &documents);
}

criterion_group!(benches, corpus);
criterion_main!(benches);
