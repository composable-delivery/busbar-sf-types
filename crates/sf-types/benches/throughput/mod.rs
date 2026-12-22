//! The four throughput measurements of a set of metadata documents, shared by the `corpus` and
//! `by_feature` benchmarks.
use std::hint::black_box;

use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use criterion::{Criterion, Throughput};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::parsing_documents::CorpusDocument;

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

/// Measures `documents` as the Criterion group `group_name`, whose throughput is the total
/// bytes of the documents; every iteration covers the whole set. Prints the number of
/// documents and bytes.
///
/// | Function | Measures |
/// |---|---|
/// | `read_events` | the XML reader alone, with no typed parse |
/// | `scan_and_parse_lenient` | [`parse_component`]: the scan for undeclared elements, then the typed parse |
/// | `scan_and_parse_strict` | [`parse_component_strict`]: the same scan and parse, refusing a document with an undeclared element |
/// | `write` | [`DynComponent::erased_to_metadata_xml`] |
///
/// # Panics
///
/// Panics when a document does not parse.
pub fn measure(criterion: &mut Criterion, group_name: &str, documents: &[&CorpusDocument]) {
    let bytes: usize = documents.iter().map(|document| document.xml.len()).sum();
    println!("{group_name}: {} documents, {bytes} bytes", documents.len());
    let components: Vec<Box<dyn DynComponent>> = documents
        .iter()
        .map(|document| {
            parse_component(&document.root, &document.xml)
                .expect("a strictly parsed document parses")
        })
        .collect();

    let mut group = criterion.benchmark_group(group_name);
    group.sample_size(10);
    group.throughput(Throughput::Bytes(bytes as u64));
    group.bench_function("read_events", |bencher| {
        bencher.iter(|| {
            for document in documents {
                read_to_end(black_box(&document.xml));
            }
        });
    });
    group.bench_function("scan_and_parse_lenient", |bencher| {
        bencher.iter(|| {
            for document in documents {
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
            for document in documents {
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
