//! Check the documents of a package as an API version, to find what an older org does not
//! declare before deploying to it: here a retrieve at 68.0 bound for an org at 67.0 or 66.0.
//!
//! ```text
//! cargo run -p busbar-sf-types --example api_versions --features api-versions,dyn-component,packaging,integration,flows,automation
//! ```
//!
//! It reads the retrieves of `tests/fixtures`, a git submodule that is not part of the published
//! crate: run it in a clone after `git submodule update --init`.
//!
//! Limits that matter here:
//! - Only 66.0 to 68.0 can be checked; any other version is an error.
//! - The check refuses only what an org is known not to declare. A clean result does not mean
//!   the deploy will succeed. No enum value has a known range.
//! - The caller names the type of each file; this example lists three.

// region: imports
use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
use busbar_sf_types::dyn_component::{parse_component_at, ParseComponentError};
use busbar_sf_types::metadata::integration::ConnectedApp;
use busbar_sf_types::packaging::packages::Package;
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::SUPPORTED_API_VERSIONS;
// endregion
use std::error::Error;
use std::path::PathBuf;

/// The type and the path, within a retrieve, of each file checked.
const FILES: [(&str, &str); 3] = [
    ("ConnectedApp", "connectedApps/Built_App.connectedApp"),
    (
        "Flow",
        "flows/sfdc_default_ReportExport_Protection_Flow.flow",
    ),
    ("Workflow", "workflows/Built_Record__c.workflow"),
];

/// The text of a file of the fixtures' retrieve at `version`.
fn retrieved(version: &str, path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/retrieved")
            .join(version)
            .join(path),
    )
}

// region: check-package
/// What the files of a package hold that is not declared at `version`, one line each.
fn check(
    files: &[(&str, String)],
    version: ApiVersion,
) -> Result<Vec<String>, ParseComponentError> {
    let mut findings = Vec::new();
    for (type_name, xml) in files {
        match parse_component_at(type_name, version, xml) {
            Ok(_) => {}
            Err(ParseComponentError::Undeclared(elements)) => {
                for element in elements {
                    let declared = element
                        .declared_in()
                        .map_or_else(|| "no version".to_owned(), |range| range.to_string());
                    findings.push(format!("{}: declared in {declared}", element.path()));
                }
            }
            Err(other) => return Err(other),
        }
    }
    Ok(findings)
}
// endregion

fn main() -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    for (type_name, path) in FILES {
        files.push((type_name, retrieved("68.0", path)?));
    }

    // region: version
    // The version a package states, from its package.xml.
    let manifest = Package::from_metadata_xml(&retrieved("68.0", "package.xml")?)?;
    let stated: ApiVersion = manifest.version.parse()?;
    assert_eq!(stated, ApiVersion::new(68));
    // endregion
    assert_eq!(check(&files, stated)?, Vec::<String>::new());
    println!("the package states {stated} and is clean at it");

    // region: older-org
    let findings = check(&files, ApiVersion::new(67))?;
    assert!(findings
        .iter()
        .any(|finding| finding.starts_with("ConnectedApp/oauthConfig/isDPopEnabled")));
    // endregion
    for finding in &findings {
        println!("at 67.0: {finding}");
    }

    // region: elements
    let version = ApiVersion::new(66);
    let undeclared = undeclared_elements_at(ConnectedApp::DESCRIPTOR, version, &files[0].1)?;
    let dpop = undeclared
        .iter()
        .find(|element| element.path() == "ConnectedApp/oauthConfig/isDPopEnabled")
        .expect("an org at 66.0 declares no isDPopEnabled");
    assert_eq!(dpop.version(), version);
    assert!(!dpop
        .declared_in()
        .expect("a later version declares it")
        .contains(version));
    // endregion

    // region: each-version
    for text in ["66.0", "67.0", "68.0"] {
        let version: ApiVersion = text.parse()?;
        println!("at {version}: {} findings", check(&files, version)?.len());
    }
    // endregion

    // What the org returned at 66.0 and at 67.0 is clean at the version that returned it.
    for text in ["66.0", "67.0"] {
        let mut older = Vec::new();
        for (type_name, path) in FILES {
            older.push((type_name, retrieved(text, path)?));
        }
        assert_eq!(check(&older, text.parse()?)?, Vec::<String>::new());
    }
    println!("the retrieves at 66.0 and 67.0 are clean at their own versions");

    // region: unsupported
    let Err(ParseComponentError::UnsupportedApiVersion(error)) = check(&files, ApiVersion::new(58))
    else {
        panic!("58.0 is not a supported version");
    };
    assert_eq!(error.version(), ApiVersion::new(58));
    assert_eq!(error.supported(), SUPPORTED_API_VERSIONS);
    // endregion
    println!("refused: {error}");
    Ok(())
}
