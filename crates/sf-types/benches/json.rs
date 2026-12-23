//! Throughput of reading and writing a component as JSON beside the same component as XML,
//! for the three types that hold most of the bytes of the fixtures of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]): `Profile`, `PermissionSet` and `CustomObject`.
//!
//! Each type is one Criterion group, `{API_VERSION} json/{type}`. Every function reads or
//! writes every document of the type, and the throughput of all four is over the bytes of
//! the XML documents, so the functions of a group compare as documents per second do. The
//! benchmark prints the bytes of the XML and of the JSON of each type.
//!
//! | Function | Measures |
//! |---|---|
//! | `from_xml` | `XmlSerializable::from_metadata_xml`: the scan of the text under the limits, then the typed parse |
//! | `to_xml` | `XmlSerializable::to_metadata_xml` |
//! | `from_json` | `serde_json::from_str` of the text `serde_json::to_string` wrote |
//! | `to_json` | `serde_json::to_string` |
//!
//! The JSON is that of the type's `Serialize`, with the Salesforce names as keys. Before
//! measuring, the benchmark checks that every value read back from its JSON equals the value
//! it was written from.
use std::fmt::Debug;
use std::hint::black_box;

use busbar_sf_types::metadata::objects::CustomObject;
use busbar_sf_types::metadata::permissions::{PermissionSet, Profile};
use busbar_sf_types::traits::XmlSerializable;
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use serde::de::DeserializeOwned;
use serde::Serialize;

mod parsing_documents;

use parsing_documents::{load_latest, CorpusDocument};

fn measure<T>(criterion: &mut Criterion, corpus: &str, documents: &[CorpusDocument])
where
    T: XmlSerializable + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let xml: Vec<&str> = documents
        .iter()
        .filter(|document| document.root == T::XML_ROOT_ELEMENT)
        .map(|document| document.xml.as_str())
        .collect();
    let values: Vec<T> = xml
        .iter()
        .map(|text| T::from_metadata_xml(text).expect("a strictly parsed document parses"))
        .collect();
    let json: Vec<String> = values
        .iter()
        .map(|value| serde_json::to_string(value).expect("a component serializes to JSON"))
        .collect();
    for (value, text) in values.iter().zip(&json) {
        let read: T = serde_json::from_str(text).expect("the JSON of a component reads");
        assert_eq!(
            &read, value,
            "a component read from its JSON is the component"
        );
    }
    let xml_bytes: usize = xml.iter().map(|text| text.len()).sum();
    let json_bytes: usize = json.iter().map(String::len).sum();
    let name = format!("{corpus} json/{}", T::XML_ROOT_ELEMENT);
    println!(
        "{name}: {} documents, {xml_bytes} bytes of XML, {json_bytes} bytes of JSON",
        xml.len()
    );

    let mut group = criterion.benchmark_group(name);
    group.sample_size(10);
    group.throughput(Throughput::Bytes(xml_bytes as u64));
    group.bench_function("from_xml", |bencher| {
        bencher.iter(|| {
            for text in &xml {
                black_box(T::from_metadata_xml(black_box(text))).ok();
            }
        });
    });
    group.bench_function("to_xml", |bencher| {
        bencher.iter(|| {
            for value in &values {
                black_box(black_box(value).to_metadata_xml()).ok();
            }
        });
    });
    group.bench_function("from_json", |bencher| {
        bencher.iter(|| {
            for text in &json {
                black_box(serde_json::from_str::<T>(black_box(text))).ok();
            }
        });
    });
    group.bench_function("to_json", |bencher| {
        bencher.iter(|| {
            for value in &values {
                black_box(serde_json::to_string(black_box(value))).ok();
            }
        });
    });
    group.finish();
}

fn json(criterion: &mut Criterion) {
    let (corpus, documents) = load_latest();
    measure::<Profile>(criterion, corpus, &documents);
    measure::<PermissionSet>(criterion, corpus, &documents);
    measure::<CustomObject>(criterion, corpus, &documents);
}

criterion_group!(benches, json);
criterion_main!(benches);
