//! Compare two copies of a component, and find what changed between two sets of files, by
//! canonical digest: formatting and the order of a list the types know to be a set do not
//! count, and a difference in an unclassified list's order is reported apart.
//!
//! ```text
//! cargo run -p busbar-sf-types --example canonical_digests --features canonical,automation
//! ```
//!
//! It reads the Workflow documents of `tests/fixtures`, a git submodule that is not part of the
//! published crate: run it in a clone after `git submodule update --init`.
//!
//! Limits that matter here:
//! - A document that holds anything its type does not declare has no digest; it is an error
//!   that lists the problems. Retrieve at a supported API version (66.0 to 68.0).
//! - `SameUpToOrder` is not an answer of "unchanged": no source says whether the order of
//!   that list is meaningful.
//! - Digests are compared only within one `basis`; a store keeps it beside each digest.
//! - The caller names the type of each document. See `canonical_tree` for a walk that finds
//!   each file's type in the registry.

// region: imports
use busbar_sf_types::canonical::{self, Comparison, Digests, Options};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::automation::Workflow;
// endregion
use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;

// region: digest
/// The digests of a Workflow document.
fn digests(xml: &str) -> Result<Digests, Box<dyn Error>> {
    let document = Document::parse(xml)?;
    Ok(canonical::digest(
        &document,
        Workflow::DESCRIPTOR,
        &Options::new(),
    )?)
}
// endregion

/// The directory of one of the fixtures' retrieves.
fn workflows(version: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/retrieved")
        .join(version)
        .join("workflows")
}

/// `xml` with its first `first` and its first `second` in each other's place.
fn exchange(xml: &str, first: &str, second: &str) -> String {
    assert!(xml.contains(first) && xml.contains(second), "{first}");
    xml.replacen(first, "\u{0}", 1)
        .replacen(second, first, 1)
        .replacen('\u{0}', second, 1)
}

/// The first `<alerts>` element of `xml` that holds `name`.
fn alert<'a>(xml: &'a str, name: &str) -> &'a str {
    let at = xml.find(name).expect("the alert is in the document");
    let start = xml[..at].rfind("<alerts>").expect("an opening tag");
    let end = at + xml[at..].find("</alerts>").expect("a closing tag") + "</alerts>".len();
    &xml[start..end]
}

fn main() -> Result<(), Box<dyn Error>> {
    let org = std::fs::read_to_string(workflows("68.0").join("Built_Record__c.workflow"))?;

    // The same component, written another way: the two alerts exchanged, a comment added, the
    // line breaks and indentation removed.
    let exchanged = exchange(
        &org,
        alert(&org, "Built_First_Alert"),
        alert(&org, "Built_Second_Alert"),
    );
    let rewritten = exchanged
        .lines()
        .map(str::trim)
        .collect::<String>()
        .replace("<alerts>", "<!-- sorted by a tool --><alerts>");
    assert_ne!(rewritten, org);

    // region: compare
    let verdict = digests(&org)?.compare(&digests(&rewritten)?);
    assert_eq!(verdict, Comparison::Same);
    // endregion
    println!("reordered, commented and unindented copy: {verdict:?}");

    let edited = org.replace("<value>100</value>", "<value>200</value>");
    // region: verdicts
    match digests(&org)?.compare(&digests(&edited)?) {
        Comparison::Same => println!("unchanged"),
        Comparison::Different => println!("changed"),
        Comparison::SameUpToOrder { lists } => println!("review the order of {lists:?}"),
        Comparison::DifferentBasis => println!("read differently: digest both again"),
        // `Comparison` is non-exhaustive.
        _ => println!("unknown verdict"),
    }
    // endregion
    assert_eq!(
        digests(&org)?.compare(&digests(&edited)?),
        Comparison::Different
    );

    // No source says the order of an alert's additional addresses is meaningless.
    let addresses = exchange(
        &org,
        "<ccEmails>first@example.com</ccEmails>",
        "<ccEmails>second@example.com</ccEmails>",
    );
    // region: up-to-order
    let Comparison::SameUpToOrder { lists } = digests(&org)?.compare(&digests(&addresses)?) else {
        panic!("only the order of one list differs");
    };
    assert_eq!(lists, ["Workflow/alerts/ccEmails"]);
    // endregion
    println!("exchanged addresses: same up to the order of {lists:?}");

    detect_changes(&org, &edited, &rewritten)?;
    refuse_undeclared(&org)?;
    Ok(())
}

/// Keeps the digests of a retrieve as JSON, then says which files of a later set changed.
fn detect_changes(org: &str, edited: &str, rewritten: &str) -> Result<(), Box<dyn Error>> {
    let mut before = BTreeMap::new();
    for entry in std::fs::read_dir(workflows("68.0"))? {
        let path = entry?.path();
        let name = path
            .file_name()
            .expect("a file")
            .to_string_lossy()
            .into_owned();
        before.insert(name, std::fs::read_to_string(path)?);
    }
    assert!(before.len() > 1, "{before:?}");

    // region: store
    // `Digests` serializes, and holds the basis it was made under.
    let mut store = BTreeMap::new();
    for (name, xml) in &before {
        store.insert(name.clone(), digests(xml)?);
    }
    let saved = serde_json::to_string(&store)?;
    // endregion

    // The later set: one file only rewritten, then the same file edited.
    let mut after = before.clone();
    assert_eq!(after["Built_Record__c.workflow"], org);
    after.insert("Built_Record__c.workflow".to_owned(), rewritten.to_owned());
    assert_eq!(changed(&saved, &after)?, Vec::<String>::new());
    after.insert("Built_Record__c.workflow".to_owned(), edited.to_owned());
    let names = changed(&saved, &after)?;
    assert_eq!(names, ["Built_Record__c.workflow"]);
    println!("of {} workflow files, changed: {names:?}", after.len());
    Ok(())
}

// region: changed
/// The names of the files of `after` that are new or are not the same as in the saved store.
fn changed(saved: &str, after: &BTreeMap<String, String>) -> Result<Vec<String>, Box<dyn Error>> {
    let store: BTreeMap<String, Digests> = serde_json::from_str(saved)?;
    let mut names = Vec::new();
    for (name, xml) in after {
        let now = digests(xml)?;
        if store.get(name).map(|old| old.compare(&now)) != Some(Comparison::Same) {
            names.push(name.clone());
        }
    }
    Ok(names)
}
// endregion

/// A document that holds an element its type does not declare has no digest.
fn refuse_undeclared(org: &str) -> Result<(), Box<dyn Error>> {
    let invented = org.replacen("<active>", "<isActive>true</isActive><active>", 1);
    let document = Document::parse(&invented)?;
    // region: refused
    let Err(error) = canonical::digest(&document, Workflow::DESCRIPTOR, &Options::new()) else {
        panic!("Workflow rules declare no isActive");
    };
    for problem in error.problems() {
        println!("no digest: {} ({})", problem.path(), problem.kind());
    }
    // endregion
    assert_eq!(error.problems().len(), 1);
    assert!(error.problems()[0].path().contains("isActive"));
    Ok(())
}
