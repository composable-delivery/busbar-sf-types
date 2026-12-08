//! Throughput of reading, parsing and writing the metadata documents, retrieved from one org at
//! three API versions, that parse strictly.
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
use std::hint::black_box;

use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use quick_xml::events::Event;
use quick_xml::Reader;

mod parsing_documents;

use parsing_documents::{load, CORPORA};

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
                parse_component(&document.root, &document.xml)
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
                        black_box(&document.root),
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
                        black_box(&document.root),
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
