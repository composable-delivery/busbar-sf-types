//! Throughput of reading, parsing and writing the metadata documents of the latest default API
//! version ([`busbar_sf_types::API_VERSION`]), grouped by Cargo feature.
//!
//! It runs with one category feature, for a fast build:
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --no-default-features --features permissions,dyn-component
//! ```
//! and with all of them:
//! ```bash
//! cargo bench -p busbar-sf-types --bench by_feature --features all-types,dyn-component
//! ```
//!
//! Each feature is one Criterion group, `{API_VERSION}/{feature}`, and the groups come in
//! descending order of the total bytes of their documents. A group has the three functions of
//! the `corpus` benchmark: `read_events`, `parse` and `write`.
//!
//! Only the ten features with the most bytes are timed: most of the others hold a few small
//! documents, whose times on a shared runner are noise. `BENCH_TOP_FEATURES` sets another
//! number, and `0` times every feature. The heap of every feature is in `corpus_memory`.
use std::collections::BTreeMap;

use busbar_sf_types::dyn_component::parse_component;
use criterion::{criterion_group, criterion_main, Criterion};

mod parsing_documents;
mod sampling;
mod throughput;

use parsing_documents::{load_latest, CorpusDocument};

/// The Cargo feature that compiles in the type of `document`.
fn feature_of(document: &CorpusDocument) -> &'static str {
    parse_component(&document.root, &document.xml)
        .expect("a loaded document parses")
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

/// The number of features to time, from `BENCH_TOP_FEATURES`; `0` is all of them.
fn top_features() -> usize {
    match std::env::var("BENCH_TOP_FEATURES") {
        Ok(value) => match value.parse() {
            Ok(0) => usize::MAX,
            Ok(number) => number,
            Err(error) => panic!("BENCH_TOP_FEATURES is not a number: {value}: {error}"),
        },
        Err(_) => 10,
    }
}

fn by_feature(criterion: &mut Criterion) {
    let (name, documents) = load_latest();
    for (feature, documents) in group_by_feature(&documents)
        .into_iter()
        .take(top_features())
    {
        throughput::measure(criterion, &format!("{name}/{feature}"), &documents);
    }
}

criterion_group!(benches, by_feature);
criterion_main!(benches);
