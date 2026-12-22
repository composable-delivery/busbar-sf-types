//! Throughput of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]), grouped by Cargo feature.
//!
//! Works both for a single feature (for fast local iteration):
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
//! ```
//! and for all features:
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --features full,dyn-component
//! ```
//!
//! Each feature is one Criterion group (`"{API_VERSION}/{feature}"`), ordered descending by
//! total XML bytes, benchmarking the same four operations as the `corpus` benchmark:
//!
//! | Function | Measures |
//! |---|---|
//! | `read_events` | the XML reader alone, with no typed parse |
//! | `scan_and_parse_lenient` | [`parse_component`]: the scan for undeclared elements, then the typed parse |
//! | `scan_and_parse_strict` | [`parse_component_strict`]: the same scan and parse, refusing a document with an undeclared element |
//! | `write` | [`DynComponent::erased_to_metadata_xml`] |
use std::hint::black_box;

use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use quick_xml::events::Event;
use quick_xml::Reader;

mod parsing_documents;

use parsing_documents::{group_by_feature, load_latest};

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

fn by_feature(criterion: &mut Criterion) {
    let (name, documents) = load_latest();
    let groups = group_by_feature(&documents);
    for (feature, docs) in groups {
        let bytes: usize = docs.iter().map(|document| document.xml.len()).sum();
        println!("{name}/{feature}: {} documents, {bytes} bytes", docs.len());
        let components: Vec<Box<dyn DynComponent>> = docs
            .iter()
            .map(|document| {
                parse_component(&document.root, &document.xml)
                    .expect("a strictly parsed document parses")
            })
            .collect();

        let mut group = criterion.benchmark_group(format!("{name}/{feature}"));
        group.sample_size(10);
        group.throughput(Throughput::Bytes(bytes as u64));
        group.bench_function("read_events", |bencher| {
            bencher.iter(|| {
                for document in &docs {
                    read_to_end(black_box(&document.xml));
                }
            });
        });
        group.bench_function("scan_and_parse_lenient", |bencher| {
            bencher.iter(|| {
                for document in &docs {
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
                for document in &docs {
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

criterion_group!(benches, by_feature);
criterion_main!(benches);
