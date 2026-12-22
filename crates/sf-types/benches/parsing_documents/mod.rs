//! The documents of the latest API version's corpus that parse strictly, shared by the
//! benchmarks.
use busbar_sf_types::dyn_component::parse_component_strict;
use busbar_sf_types::API_VERSION;

#[path = "../../tests/corpus_files/mod.rs"]
mod corpus_files;

pub use corpus_files::CorpusDocument;

/// The API version of the corpus the benchmarks read, and the number of its documents that
/// parse strictly with every category feature enabled, as pinned by the `corpus` test.
const PARSING_DOCUMENTS: (&str, usize) = ("68.0", 6068);

/// Loads the documents of the corpus of [`API_VERSION`] that parse strictly, in path order,
/// with the name of the corpus.
///
/// With the `full` feature, the number of documents is the pinned number, so what a benchmark
/// measures cannot change without notice. With fewer category features, the documents are
/// those of the enabled categories.
///
/// # Panics
///
/// Panics when [`API_VERSION`] has no corpus or is not the pinned version, when `full` is
/// enabled and the number of documents is not the pinned number, and when no document parses
/// with the enabled features.
pub fn load_latest() -> (&'static str, Vec<CorpusDocument>) {
    let (name, directory) = corpus_files::CORPORA
        .iter()
        .copied()
        .find(|(corpus, _)| *corpus == API_VERSION)
        .unwrap_or_else(|| panic!("no corpus directory for API_VERSION {API_VERSION}"));
    let documents: Vec<CorpusDocument> = corpus_files::corpus_documents(directory)
        .into_iter()
        .filter(|file| parse_component_strict(&file.root, &file.xml).is_ok())
        .collect();
    if cfg!(feature = "full") {
        let (pinned_version, pinned) = PARSING_DOCUMENTS;
        assert_eq!(
            name, pinned_version,
            "the pinned document count is not that of the corpus {name}"
        );
        assert_eq!(
            documents.len(),
            pinned,
            "the documents of {name} that parse strictly are not the pinned number"
        );
    } else {
        assert!(
            !documents.is_empty(),
            "no document of {name} parses strictly with the enabled features: enable a category feature beside `dyn-component`"
        );
    }
    (name, documents)
}
