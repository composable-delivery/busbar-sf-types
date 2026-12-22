//! The documents of the latest API version's corpus that parse strictly, shared by the
//! benchmarks.
use std::collections::BTreeMap;

use busbar_sf_types::dyn_component::parse_component_strict;
use busbar_sf_types::API_VERSION;

#[path = "../../tests/corpus_files/mod.rs"]
mod corpus_files;

/// The number of documents of each corpus that parse strictly, as pinned by the `corpus` test.
const PARSING_DOCUMENTS: [(&str, usize); 3] = [("66.0", 6020), ("67.0", 6034), ("68.0", 6068)];

/// A strictly-parsing metadata document of a corpus, tagged with the Cargo feature that
/// compiles its type in.
pub struct LoadedDocument {
    // Shared across bench targets; `corpus` and `canonical` do not read `path` or `feature`.
    #[allow(dead_code)]
    pub path: String,
    pub root: String,
    pub xml: String,
    #[allow(dead_code)]
    pub feature: &'static str,
}

/// Loads the documents of the latest API version's corpus ([`API_VERSION`]) that parse
/// strictly, in path order.
///
/// When the `full` feature is enabled, the count is asserted against the pinned value in
/// [`PARSING_DOCUMENTS`] so what a benchmark measures cannot change without notice. When
/// benchmarking a subset of features (e.g. `--no-default-features --features
/// permissions,dyn-component`), the function instead asserts that at least one document parsed.
///
/// # Panics
///
/// Panics when [`API_VERSION`] is missing from `CORPORA`, when `full` is enabled and the
/// document count differs from the pinned count, or when no documents parse under the enabled
/// features.
pub fn load_latest() -> (&'static str, Vec<LoadedDocument>) {
    let (name, directory) = corpus_files::CORPORA
        .iter()
        .copied()
        .find(|(corpus, _)| *corpus == API_VERSION)
        .unwrap_or_else(|| panic!("no corpus directory for API_VERSION {API_VERSION}"));
    let documents: Vec<LoadedDocument> = corpus_files::corpus_documents(directory)
        .into_iter()
        .filter_map(|file| {
            let component = parse_component_strict(&file.root, &file.xml).ok()?;
            Some(LoadedDocument {
                path: file.path,
                root: file.root,
                xml: file.xml,
                feature: component.descriptor().feature(),
            })
        })
        .collect();
    if cfg!(feature = "full") {
        let pinned = PARSING_DOCUMENTS
            .iter()
            .find(|(corpus, _)| *corpus == name)
            .map(|&(_, count)| count)
            .unwrap_or_else(|| panic!("no pinned document count for the corpus {name}"));
        assert_eq!(
            documents.len(),
            pinned,
            "the documents of {name} that parse strictly are not the pinned number"
        );
    } else {
        assert!(
            !documents.is_empty(),
            "no documents of {name} parsed strictly under the enabled Cargo features; enable at least one metadata category feature alongside `dyn-component`"
        );
    }
    (name, documents)
}

/// Groups `documents` by their Cargo feature, sorted descending by total XML bytes (and
/// ascending by feature name on ties).
// Shared across bench targets; used by `by_feature`.
#[allow(dead_code)]
pub fn group_by_feature(documents: &[LoadedDocument]) -> Vec<(&'static str, Vec<&LoadedDocument>)> {
    let mut by_feature: BTreeMap<&'static str, Vec<&LoadedDocument>> = BTreeMap::new();
    for document in documents {
        by_feature
            .entry(document.feature)
            .or_default()
            .push(document);
    }
    let mut groups: Vec<(&'static str, Vec<&LoadedDocument>)> = by_feature.into_iter().collect();
    groups.sort_by(|(feat_a, docs_a), (feat_b, docs_b)| {
        let bytes_a: usize = docs_a.iter().map(|d| d.xml.len()).sum();
        let bytes_b: usize = docs_b.iter().map(|d| d.xml.len()).sum();
        bytes_b.cmp(&bytes_a).then_with(|| feat_a.cmp(feat_b))
    });
    groups
}
