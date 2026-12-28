//! A one-value edit of a metadata file kept in git: raise `apiVersion` with `document::Document`,
//! so that the diff is one line and comments, order and layout stay as written.
//!
//! ```text
//! cargo run -p busbar-sf-types --example document_model --features apex
//! ```
//!
//! The input is a file of the fixtures submodule, `tests/fixtures/retrieved/68.0`, which is not
//! part of the published package: run this from a checkout of the repository with
//! `git submodule update --init`. The example writes no file.
//!
//! Limits that matter here:
//!
//! - `Document` needs no feature; the type that is read needs the feature of its category.
//! - `update` reads the document first, so it refuses one that holds what the type does not
//!   declare. Such a document can be parsed and written back, but not edited through a type.
//! - `Document::parse` reads under `document::Limits::DEFAULT` (32 MiB, 128 open elements).

use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::traits::XmlSerializable;
use std::error::Error;

// region: minimal-edit
/// Returns the text of an `ApexClass` document with its `apiVersion` set to 66.0, and
/// everything else as it was written.
fn set_api_version(xml: &str) -> Result<String, Box<dyn std::error::Error>> {
    use busbar_sf_types::document::Document;
    use busbar_sf_types::metadata::apex::ApexClass;

    let mut document = Document::parse(xml)?;
    assert_eq!(document.to_xml(), xml, "a parse keeps the text");

    let mut class: ApexClass = document.read()?;
    class.api_version = "66.0".parse().expect("a decimal");
    document.update(&class)?;
    Ok(document.to_xml())
}
// endregion

// region: refused-update
/// Whether `update` refuses `class` because the text of `document` does not read as an
/// `ApexClass`. A refused update leaves the document as it was.
fn refuses_to_edit(
    document: &mut busbar_sf_types::document::Document,
    class: &busbar_sf_types::metadata::apex::ApexClass,
) -> bool {
    use busbar_sf_types::document::UpdateError;

    let before = document.to_xml();
    let refused = matches!(document.update(class), Err(UpdateError::Read(_)));
    assert_eq!(document.to_xml(), before);
    refused
}
// endregion

fn main() -> Result<(), Box<dyn Error>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml"
    );
    let retrieved =
        std::fs::read_to_string(path).expect("the fixtures submodule: git submodule update --init");

    // A comment someone added by hand to the retrieved file.
    let comment = "<!-- pinned until the npe01 upgrade -->";
    let file = retrieved.replace("<apiVersion>", &format!("{comment}\n    <apiVersion>"));
    assert_ne!(file, retrieved);

    let edited = set_api_version(&file)?;
    let changed: Vec<(&str, &str)> = file
        .lines()
        .zip(edited.lines())
        .filter(|(before, after)| before != after)
        .collect();
    assert_eq!(file.lines().count(), edited.lines().count());
    assert_eq!(changed.len(), 1, "one line differs");
    assert!(changed[0].1.contains("<apiVersion>66.0</apiVersion>"));
    assert!(edited.contains(comment));
    println!("one line changed:");
    println!("  -{}", changed[0].0);
    println!("  +{}", changed[0].1);

    // A typed write of the same value is a new document, without the comment.
    let class: ApexClass = Document::parse(&edited)?.read()?;
    assert!(!class.to_metadata_xml()?.contains(comment));
    println!("the comment is kept by Document and dropped by to_metadata_xml");

    let undeclared = file.replace("<status>", "<packageName>x</packageName>\n    <status>");
    let mut document = Document::parse(&undeclared)?;
    assert!(refuses_to_edit(&mut document, &class));
    println!("update refused a file with an undeclared element and left it unchanged");
    Ok(())
}
