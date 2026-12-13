//! Throughput of the canonical digest of the metadata documents, retrieved from one org at
//! three API versions, beside the strict typed parse of the same documents.
//!
//! Each corpus is one Criterion group whose throughput is the total bytes of the documents
//! that have a canonical form; every iteration covers the whole set. The documents are those
//! of the `corpus` benchmark that also have a canonical form as the one component type their
//! root element names; the benchmark prints how many that is.
//!
//! | Function | Measures |
//! |---|---|
//! | `scan_and_parse_strict` | `parse_component_strict`, as the `corpus` benchmark measures it |
//! | `document_parse` | [`Document::parse`] alone |
//! | `document_parse_and_digest` | [`Document::parse`], then [`canonical::digest`] |
use std::hint::black_box;

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::descriptor::{catalog, TypeDescriptor};
use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::parse_component_strict;
use criterion::{criterion_group, criterion_main, Criterion, Throughput};

mod parsing_documents;

use parsing_documents::{load, CORPORA};

fn component(root: &str) -> Option<&'static TypeDescriptor> {
    let mut named = catalog()
        .types_named(root)
        .filter(|descriptor| descriptor.kind().is_metadata_component());
    match (named.next(), named.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

fn canonical_digest(criterion: &mut Criterion) {
    let options = Options::new();
    for (name, directory) in CORPORA {
        let loaded = load(name, directory);
        let loaded_count = loaded.len();
        let documents: Vec<(String, String, &'static TypeDescriptor)> = loaded
            .into_iter()
            .filter_map(|document| {
                let descriptor = component(&document.root)?;
                let parsed = Document::parse(&document.xml).ok()?;
                canonical::digest(&parsed, descriptor, &options).ok()?;
                Some((document.root, document.xml, descriptor))
            })
            .collect();
        let bytes: usize = documents.iter().map(|(_, xml, _)| xml.len()).sum();
        println!(
            "{name}: {} of {loaded_count} documents have a canonical form, {bytes} bytes",
            documents.len()
        );

        let mut group = criterion.benchmark_group(format!("canonical {name}"));
        group.sample_size(10);
        group.throughput(Throughput::Bytes(bytes as u64));
        group.bench_function("scan_and_parse_strict", |bencher| {
            bencher.iter(|| {
                for (root, xml, _) in &documents {
                    black_box(parse_component_strict(black_box(root), black_box(xml))).ok();
                }
            });
        });
        group.bench_function("document_parse", |bencher| {
            bencher.iter(|| {
                for (_, xml, _) in &documents {
                    black_box(Document::parse(black_box(xml))).ok();
                }
            });
        });
        group.bench_function("document_parse_and_digest", |bencher| {
            bencher.iter(|| {
                for (_, xml, descriptor) in &documents {
                    let document = Document::parse(black_box(xml)).expect("a document parses");
                    black_box(canonical::digest(&document, descriptor, &options)).ok();
                }
            });
        });
        group.finish();
    }
}

criterion_group!(benches, canonical_digest);
criterion_main!(benches);
