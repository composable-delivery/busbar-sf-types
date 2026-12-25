//! Typed reads and writes of metadata XML: read a retrieved `ApexClass` into its struct, change
//! a typed value, write a document, and see what a read refuses.
//!
//! ```text
//! cargo run -p busbar-sf-types --example typed_xml_documents --features apex
//! ```
//!
//! The input is a file of the fixtures submodule, `tests/fixtures/retrieved/68.0`, which is not
//! part of the published package: run this from a checkout of the repository with
//! `git submodule update --init`.
//!
//! Limits that matter here:
//!
//! - A read is strict: what the type does not declare is refused. The types are checked against
//!   what orgs return at API versions 66.0 to 68.0.
//! - A write is a new document. It does not keep the order, the comments or the empty elements
//!   of the text that was read (see the `document_model` example for an edit that does).
//! - `from_metadata_xml` reads under `document::Limits::DEFAULT` (32 MiB, 128 open elements).

use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::traits::{XmlError, XmlSerializable};

// region: read-change-write
/// Reads an `ApexClass` document, marks the class inactive and writes a new document.
fn deactivate(xml: &str) -> Result<String, busbar_sf_types::traits::XmlError> {
    use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
    use busbar_sf_types::traits::XmlSerializable;

    let mut class = ApexClass::from_metadata_xml(xml)?;
    class.status = Some(ApexCodeUnitStatus::Inactive);
    class.to_metadata_xml()
}
// endregion

// region: refused-read
/// Returns the path of every element or attribute that `ApexClass` does not declare. Every
/// other refusal is returned as the error it is.
fn undeclared_paths(xml: &str) -> Result<Vec<String>, busbar_sf_types::traits::XmlError> {
    use busbar_sf_types::metadata::apex::ApexClass;
    use busbar_sf_types::traits::{XmlError, XmlSerializable};

    match ApexClass::from_metadata_xml(xml) {
        Ok(_) => Ok(Vec::new()),
        Err(XmlError::Undeclared(found)) => {
            Ok(found.iter().map(|one| one.path().to_owned()).collect())
        }
        Err(other) => Err(other),
    }
}
// endregion

fn main() -> Result<(), XmlError> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml"
    );
    let xml =
        std::fs::read_to_string(path).expect("the fixtures submodule: git submodule update --init");

    let retrieved = ApexClass::from_metadata_xml(&xml)?;
    assert_eq!(retrieved.status, Some(ApexCodeUnitStatus::Active));
    println!(
        "read ApexClass: apiVersion {}, status Active",
        retrieved.api_version
    );

    let written = deactivate(&xml)?;
    let changed = ApexClass::from_metadata_xml(&written)?;
    let mut expected = retrieved.clone();
    expected.status = Some(ApexCodeUnitStatus::Inactive);
    assert_eq!(changed, expected, "only the status differs");
    println!("wrote it with status Inactive; every other field reads back unchanged");

    let broken = xml.replace("<status>", "<packageName>x</packageName>\n    <status>");
    let paths = undeclared_paths(&broken)?;
    assert_eq!(paths, ["ApexClass/packageName"]);
    println!("refused an edited copy, undeclared: {}", paths.join(", "));
    Ok(())
}
