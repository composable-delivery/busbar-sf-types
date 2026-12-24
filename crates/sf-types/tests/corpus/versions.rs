//! Parses every document of the 66.0 and 67.0 retrieves as the API version it was retrieved
//! at. A document an org returned at a version must not be refused as that version.
use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::dyn_component::{parse_component_at, ParseComponentError};

use crate::corpus_files::{corpus_documents, CORPORA};

/// `(corpus, API version, documents)` of the retrieves below the version of these types.
const RETRIEVES: &[(&str, u16, usize)] = &[("66.0", 66, 6020), ("67.0", 67, 6034)];

/// `(path, refused type)` of the documents refused at their own version. Each row is a known
/// false refusal: the org returned the document at that version, so the version range of the
/// type is wrong.
///
/// `sf-typegen/schema/api-versions.json` gives `PrivacySettings` as declared from 68.0 only,
/// from the describe replies of the org, but the 66.0 and 67.0 retrieves of the same org hold
/// `Privacy.settings`. Remove its rows when the version data is corrected.
const KNOWN_REFUSED: &[(&str, &str)] = &[
    (
        "retrieved/66.0/settings/Privacy.settings",
        "PrivacySettings",
    ),
    (
        "retrieved/67.0/settings/Privacy.settings",
        "PrivacySettings",
    ),
];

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
        let pinned: Vec<(&str, String)> = KNOWN_REFUSED
            .iter()
            .filter(|(path, _)| path.starts_with(directory))
            .map(|&(path, type_name)| (path, format!("undeclared: {type_name}")))
            .collect();
        assert_eq!(
            refused, pinned,
            "documents of the {name} retrieve refused as {name}, beside those pinned"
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
