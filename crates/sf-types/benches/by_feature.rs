//! Throughput of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]), grouped by Cargo feature.
//!
//! It runs with one category feature, for a fast build:
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
//! ```
//! and with all of them:
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --features full,dyn-component
//! ```
//!
//! Each feature is one Criterion group, `{API_VERSION}/{feature}`, and the groups come in
//! descending order of the total bytes of their documents. A group has the four functions of
//! the `corpus` benchmark: `read_events`, `scan_and_parse_lenient`, `scan_and_parse_strict` and
//! `write`.
use std::collections::BTreeMap;

use busbar_sf_types::dyn_component::parse_component_strict;
use criterion::{criterion_group, criterion_main, Criterion};

mod parsing_documents;
mod throughput;

use parsing_documents::{load_latest, CorpusDocument};

/// The Cargo feature that compiles in the type of `document`.
fn feature_of(document: &CorpusDocument) -> &'static str {
    parse_component_strict(&document.root, &document.xml)
        .expect("a strictly parsed document parses")
        .descriptor()
        .feature()
}

/// The documents of each Cargo feature, in descending order of their total bytes and then in
/// ascending order of the feature's name.
fn group_by_feature(documents: &[CorpusDocument]) -> Vec<(&'static str, Vec<&CorpusDocument>)> {
    let mut by_feature: BTreeMap<&'static str, Vec<&CorpusDocument>> = BTreeMap::new();
    for document in documents {
        by_feature
            .entry(feature_of(document))
            .or_default()
            .push(document);
    }
    let bytes = |documents: &[&CorpusDocument]| -> usize {
        documents.iter().map(|document| document.xml.len()).sum()
    };
    let mut groups: Vec<(&'static str, Vec<&CorpusDocument>)> = by_feature.into_iter().collect();
    groups.sort_by(|(feature_a, documents_a), (feature_b, documents_b)| {
        bytes(documents_b)
            .cmp(&bytes(documents_a))
            .then_with(|| feature_a.cmp(feature_b))
    });
    groups
}

fn by_feature(criterion: &mut Criterion) {
    let (name, documents) = load_latest();
    for (feature, documents) in group_by_feature(&documents) {
        throughput::measure(criterion, &format!("{name}/{feature}"), &documents);
    }
}

criterion_group!(benches, by_feature);
criterion_main!(benches);
