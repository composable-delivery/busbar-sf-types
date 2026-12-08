//! The documents of each corpus that parse strictly, shared by the benchmarks.
use busbar_sf_types::dyn_component::parse_component_strict;

#[path = "../../tests/corpus_files/mod.rs"]
mod corpus_files;

pub use corpus_files::{CorpusDocument, CORPORA};

/// The number of documents of each corpus that parse strictly, as pinned by the `corpus` test.
const PARSING_DOCUMENTS: [(&str, usize); 3] = [("66.0", 5987), ("67.0", 5997), ("68.0", 6031)];

/// Loads the documents of the corpus `name` in `directory` that parse strictly, in path order.
///
/// # Panics
///
/// Panics when the number of documents that parse strictly is not the pinned number, so what
/// a benchmark measures cannot change without notice.
pub fn load(name: &str, directory: &str) -> Vec<CorpusDocument> {
    let documents: Vec<CorpusDocument> = corpus_files::corpus_documents(directory)
        .into_iter()
        .filter(|file| parse_component_strict(&file.root, &file.xml).is_ok())
        .collect();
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
    documents
}
