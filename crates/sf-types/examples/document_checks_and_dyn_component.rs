//! Offline validation of a folder of metadata documents: each file is checked as the type its
//! root element names, and every finding is reported by path. No org is used.
//!
//! ```text
//! cargo run -p busbar-sf-types --example document_checks_and_dyn_component \
//!     --features dyn-component,apex,integration,permissions
//! ```
//!
//! The input is the folders `classes`, `triggers`, `permissionsets` and `remoteSiteSettings` of
//! the fixtures submodule, `tests/fixtures/retrieved/68.0`, which is not part of the published
//! package: run this from a checkout of the repository with `git submodule update --init`.
//!
//! Limits that matter here:
//!
//! - A type is found only when the feature of its category is enabled. A type whose feature is
//!   off is reported like a misspelled name.
//! - The type is taken from the root element, so a file with the wrong root element is checked
//!   as that type, not as the type its folder holds.
//! - Each of the three checks returns at most `descriptor::UNDECLARED_MAX_REPORTED` findings
//!   for a document.
//! - The checks are of names, enum values and `xsi:nil`. They do not check references between
//!   files or the rules an org applies on deploy.

use std::error::Error;
use std::path::Path;

// region: check-document
/// Returns every finding of one metadata document, checked as the type its root element names.
/// An empty result means the document reads as that type.
fn check_document(xml: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    use busbar_sf_types::descriptor::{
        catalog, nil_required_elements, undeclared_elements, undeclared_values,
    };
    use busbar_sf_types::document::Document;
    use busbar_sf_types::dyn_component::{parse_component, ParseComponentError};

    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return Ok(vec![error.to_string()]),
    };
    let type_name = document.root_local_name();

    match parse_component(type_name, xml) {
        Ok(_) => Ok(Vec::new()),
        // `parse_component` stops at the first kind of finding. Ask for all three.
        Err(
            ParseComponentError::Undeclared(_)
            | ParseComponentError::UndeclaredValues(_)
            | ParseComponentError::NilRequired(_),
        ) => {
            let descriptor = catalog()
                .types_named(type_name)
                .next()
                .ok_or("a type that was checked has a descriptor")?;
            let mut findings = Vec::new();
            for found in undeclared_elements(descriptor, xml)? {
                findings.push(format!("{}: not declared", found.path()));
            }
            for found in undeclared_values(descriptor, xml)? {
                let name = found.enum_type().rust_name();
                findings.push(format!("{}: not a value of {name}", found.path()));
            }
            for found in nil_required_elements(descriptor, xml)? {
                findings.push(format!("{}: nil, but a value is required", found.path()));
            }
            Ok(findings)
        }
        // No enabled type has the name, or the content does not read as the type.
        Err(error) => Ok(vec![error.to_string()]),
    }
}
// endregion

// region: check-folder
/// The findings of each file that has any.
type Failed = std::collections::BTreeMap<std::path::PathBuf, Vec<String>>;
/// A check of one document, such as `check_document`.
type Check = fn(&str) -> Result<Vec<String>, Box<dyn std::error::Error>>;

/// Checks every file under `folder` that starts as XML does. Returns the number of files
/// checked and the findings `check` returns for each file that has any.
fn check_folder(
    folder: &std::path::Path,
    check: Check,
) -> Result<(usize, Failed), Box<dyn std::error::Error>> {
    let mut checked = 0;
    let mut failed = Failed::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let bytes = std::fs::read(&path)?;
            let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
            if !text.trim_ascii_start().starts_with(b"<") {
                continue; // source code and other files that are not documents
            }
            checked += 1;
            let findings = match std::str::from_utf8(&bytes) {
                Ok(xml) => check(xml)?,
                Err(_) => vec!["not UTF-8".to_owned()],
            };
            if !findings.is_empty() {
                failed.insert(path, findings);
            }
        }
    }
    Ok((checked, failed))
}
// endregion

fn main() -> Result<(), Box<dyn Error>> {
    let retrieved = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/retrieved/68.0");

    for name in [
        "classes",
        "triggers",
        "permissionsets",
        "remoteSiteSettings",
    ] {
        let (checked, failed) = check_folder(&retrieved.join(name), check_document)
            .map_err(|error| format!("{name}: {error} (git submodule update --init)"))?;
        assert!(checked > 0, "{name} holds documents");
        assert!(failed.is_empty(), "{failed:#?}");
        println!("{name}: {checked} documents, no findings");
    }

    // A retrieved class with three mistakes of different kinds, edited in memory.
    let class =
        std::fs::read_to_string(retrieved.join("classes/ACCT_AccountMerge_TDTM.cls-meta.xml"))?;
    let broken = class
        .replace(
            "<ApexClass ",
            "<ApexClass xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" ",
        )
        .replace(
            "<apiVersion>53.0</apiVersion>",
            "<apiVersion xsi:nil=\"true\"/>",
        )
        .replace(
            "<status>Active</status>",
            "<status>Retired</status>\n    <packageName>x</packageName>",
        );
    let findings = check_document(&broken)?;
    assert_eq!(
        findings,
        [
            "ApexClass/packageName: not declared",
            "ApexClass/status: not a value of ApexCodeUnitStatus",
            "ApexClass/apiVersion: nil, but a value is required",
        ]
    );
    println!("an edited class:");
    for finding in &findings {
        println!("  {finding}");
    }

    // `objects` is not enabled by the command above, so the name is not found.
    let object = r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata"/>"#;
    if !cfg!(feature = "objects") {
        let findings = check_document(object)?;
        assert_eq!(
            findings,
            ["no metadata component type is named CustomObject"]
        );
        println!("a type whose feature is off: {}", findings[0]);
    }
    Ok(())
}
