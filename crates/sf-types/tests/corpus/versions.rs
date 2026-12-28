//! Parses every document of each retrieve as the API version it was retrieved at. A document
//! an org returned at a version must not be refused as that version.
use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::dyn_component::{parse_component_at, ParseComponentError};

use crate::corpus_files::{corpus_documents, CORPORA};

/// `(corpus, API version, documents)` of the retrieves.
const RETRIEVES: &[(&str, u16, usize)] =
    &[("66.0", 66, 6020), ("67.0", 67, 6034), ("68.0", 68, 6068)];

#[test]
fn no_retrieved_document_is_refused_at_its_own_api_version() {
    for &(name, version, expected) in RETRIEVES {
        let &(_, directory) = CORPORA
            .iter()
            .find(|(corpus, _)| *corpus == name)
            .expect("the corpus exists");
        let documents = corpus_documents(directory);
        assert_eq!(documents.len(), expected, "documents of corpus {name}");

        let version = ApiVersion::new(version);
        let refused: Vec<(&str, String)> = documents
            .iter()
            .filter_map(|document| {
                parse_component_at(&document.root, version, &document.xml)
                    .err()
                    .map(|error| (document.path.as_str(), describe(&error)))
            })
            .collect();
        assert!(
            refused.is_empty(),
            "documents of the {name} retrieve refused as {name}: {refused:#?}"
        );
    }
}

/// The paths of an undeclared refusal, or the whole error of any other.
fn describe(error: &ParseComponentError) -> String {
    match error {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            format!("undeclared: {}", paths.join(", "))
        }
        other => format!("{other:?}"),
    }
}
