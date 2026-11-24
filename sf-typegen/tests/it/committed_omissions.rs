//! The committed `sf-typegen/schema/omissions.toml`: it loads, and each entry's evidence that
//! is a path names a file of the repository.

use sf_typegen::schema_additions::Omissions;
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed() -> Omissions {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/omissions.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    Omissions::from_toml(&text)
        .unwrap_or_else(|error| panic!("{} is an omissions file: {error}", path.display()))
}

/// Every entry's name and evidence.
fn evidence(omissions: &Omissions) -> Vec<(String, &str)> {
    let types = omissions
        .types
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let elements = omissions
        .elements
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let enums = omissions
        .enums
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let values = omissions
        .enum_values
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let corrections = omissions
        .corrections
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let attributes = omissions
        .attributes
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    types
        .chain(elements)
        .chain(enums)
        .chain(values)
        .chain(corrections)
        .chain(attributes)
        .collect()
}

#[test]
fn the_committed_omissions_load_and_hold_entries() {
    let omissions = committed();
    assert!(!evidence(&omissions).is_empty());
}

#[test]
fn every_evidence_that_is_a_path_names_a_file_of_the_repository() {
    let omissions = committed();
    for (entry, evidence) in evidence(&omissions) {
        assert!(!evidence.trim().is_empty(), "{entry} has no evidence");
        if evidence.contains('/') {
            let path = repository().join(evidence);
            assert!(
                path.is_file(),
                "the evidence of {entry} names {evidence}, which is not a file"
            );
        }
    }
}
