//! The committed `sf-typegen/schema/api-version-evidence.toml`: it applies to the committed
//! history, and each entry of a type is backed by a document of the retrieve at its version.

use sf_typegen::api_versions::{ApiVersionEvidence, ApiVersionHistory};
use std::fs;
use std::path::{Path, PathBuf};

fn text(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file} is readable: {e}"))
}

fn committed() -> ApiVersionEvidence {
    ApiVersionEvidence::from_toml(&text("sf-typegen/schema/api-version-evidence.toml"))
        .expect("the committed evidence")
}

#[test]
fn the_committed_evidence_applies_to_the_committed_history() {
    let history = ApiVersionHistory::from_json(&text("sf-typegen/schema/api-versions.json"))
        .expect("the committed history");
    let widened = history
        .with_evidence(&committed())
        .expect("every entry is needed and covered");
    assert_eq!(widened.type_versions("PrivacySettings"), None);
}

/// Whether a file below `directory` holds the element `root`, and in the same file the element
/// `child` when one is named.
fn holds(directory: &Path, root: &str, child: Option<&str>) -> bool {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|e| panic!("{}: {e}; fetch the submodule", directory.display()));
    entries
        .map(|entry| entry.expect("an entry").path())
        .any(|path| {
            if path.is_dir() {
                return holds(&path, root, child);
            }
            let Ok(xml) = fs::read_to_string(&path) else {
                return false;
            };
            let opens = |name: &str| {
                xml.contains(&format!("<{name}>")) || xml.contains(&format!("<{name} "))
            };
            opens(root) && child.is_none_or(opens)
        })
}

/// An entry of a field is checked only by the element's name, not by its place in the type.
#[test]
fn every_entry_is_held_by_the_retrieve_at_its_version() {
    let retrieved = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/tests/fixtures/retrieved");
    for entry in committed().declared {
        assert!(
            holds(
                &retrieved.join(entry.version.to_string()),
                &entry.type_name,
                entry.field.as_deref()
            ),
            "no document of the {} retrieve holds {} {:?}",
            entry.version,
            entry.type_name,
            entry.field
        );
    }
}
