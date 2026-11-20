//! Throughput of reading, parsing and writing the metadata documents of three public
//! repositories that parse strictly.
//!
//! Each corpus is one Criterion group whose throughput is the total bytes of its documents;
//! every iteration covers the whole set.
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};

use busbar_sf_types::dyn_component::{parse_component, parse_component_strict, DynComponent};
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use quick_xml::events::Event;
use quick_xml::Reader;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// Each corpus name with its directory below [`FIXTURES`].
const CORPORA: [(&str, &str); 3] = [
    ("npsp-source", "npsp/force-app"),
    ("npsp-mdapi", "npsp/unpackaged"),
    ("sdr", "source-deploy-retrieve/sampleProjects"),
];

/// A document that parses strictly: its root element name and text.
struct Document {
    type_name: String,
    xml: String,
}

fn collect_files(directory: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory).expect("a corpus directory is readable");
    for entry in entries {
        let path = entry.expect("a directory entry is readable").path();
        if path.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn root_name(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) | Event::Empty(start) => {
                return String::from_utf8(start.local_name().into_inner().to_vec()).ok();
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

/// Loads the documents of `directory` that parse strictly, in path order.
fn load(directory: &str) -> Vec<Document> {
    let mut files = Vec::new();
    collect_files(&Path::new(FIXTURES).join(directory), &mut files);
    files.sort();
    files
        .iter()
        .filter_map(|file| {
            let xml = fs::read_to_string(file).ok()?;
            let type_name = root_name(&xml)?;
            parse_component_strict(&type_name, &xml).ok()?;
            Some(Document { type_name, xml })
        })
        .collect()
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
        let documents = load(directory);
        let bytes: usize = documents.iter().map(|document| document.xml.len()).sum();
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
        group.bench_function("parse", |bencher| {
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
        group.bench_function("parse_strict", |bencher| {
            bencher.iter(|| {
                for document in &documents {
                    black_box(parse_component_strict(
                        black_box(&document.type_name),
                        black_box(&document.xml),
                    ))
                    .ok();
                }
            });
        });
        group.bench_function("write", |bencher| {
            bencher.iter(|| {
                for component in &components {
                    black_box(black_box(component).to_metadata_xml()).ok();
                }
            });
        });
        group.finish();
        println!("{name}: {} documents, {bytes} bytes", documents.len());
    }
}

criterion_group!(benches, corpus);
criterion_main!(benches);
