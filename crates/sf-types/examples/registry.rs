//! Classify the files of a project by directory and suffix, and find parent and child
//! components, with the `registry` module.
//!
//! ```sh
//! cargo run -p busbar-sf-types --example registry --features registry
//! ```
//!
//! The files are those of the retrieve in `tests/fixtures/retrieved/68.0` and two documents of
//! `tests/fixtures/built`. The fixtures are a git submodule and are not part of the published
//! package, so run this in a checkout with `git submodule update --init`.
//!
//! Limits:
//!
//! - The registry is a table of names and strategies. The module does not resolve files or
//!   convert between formats: the rules of `classify` below are this example's own, not the
//!   library's, and do not cover every layout.
//! - The table is a copy of source-deploy-retrieve's registry at `registry::SOURCE_COMMIT`. A
//!   type Salesforce added later is not in it.
//! - Several types may share a suffix, and `type_with_suffix` names one of them.

use std::path::{Path, PathBuf};

// region: classify
/// Returns the type of the component a file belongs to. `path` is relative to the directory
/// that holds `classes`, `objects` and the rest, with `/` between its parts.
fn classify(path: &str) -> Option<&'static busbar_sf_types::registry::RegisteredType> {
    use busbar_sf_types::registry;

    let (directory, rest) = path.split_once('/')?;
    let file = rest.rsplit('/').next()?;
    let name = file.strip_suffix("-meta.xml").unwrap_or(file);
    let suffix = name.rsplit_once('.').map(|(_, suffix)| suffix);

    if let Some(suffix) = suffix {
        // A type of this directory with this suffix: `classes/A.cls`.
        if let Some(found) = registry::types_in(directory).find(|t| t.suffix() == Some(suffix)) {
            return Some(found);
        }
        // A child in its own file: `objects/A__c/fields/B__c.field-meta.xml`.
        if let Some(child) = registry::type_with_suffix(suffix) {
            if registry::parent_of(child).is_some_and(|p| p.directory_name() == directory) {
                return Some(child);
            }
        }
    } else if file.ends_with("-meta.xml") {
        // The document of a folder: `reports/Sales-meta.xml`.
        if let Some(folder) = registry::types_in(directory).find_map(|t| t.folder()) {
            return Some(folder);
        }
    }
    // A bundle, or a directory whose files have any suffix: `lwc/card/card.js`.
    registry::strict_directory(directory).or_else(|| {
        let mut types = registry::types_in(directory);
        types.next().filter(|_| types.next().is_none())
    })
}
// endregion

fn files_under(directory: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            files_under(&path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

fn lookups() {
    // region: type-by-name
    use busbar_sf_types::registry::{self, Adapter};

    let class = registry::type_named("ApexClass").expect("the registry lists ApexClass");
    assert_eq!(class.directory_name(), "classes");
    assert_eq!(class.suffix(), Some("cls"));
    assert_eq!(class.adapter(), Adapter::MatchingContentFile);
    // endregion
}

fn parents() {
    // region: type-by-suffix
    use busbar_sf_types::registry;

    let field = registry::type_with_suffix("field").expect("field is the suffix of CustomField");
    let parent = registry::parent_of(field).expect("CustomField has a parent");
    assert_eq!(parent.name(), "CustomObject");
    // endregion
}

fn inline_children() {
    // region: inline-children
    use busbar_sf_types::registry::{self, child_components};

    let object = registry::type_named("CustomObject").expect("the registry lists CustomObject");
    let xml = r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
        <fields><fullName>Status__c</fullName></fields>
        <listViews><fullName>All</fullName></listViews>
    </CustomObject>"#;

    let children = child_components(object, xml).expect("a well-formed document");
    let found: Vec<(&str, &str)> = children
        .iter()
        .map(|child| (child.metadata_type().name(), child.name()))
        .collect();
    assert_eq!(found, [("CustomField", "Status__c"), ("ListView", "All")]);
    // endregion
}

/// Returns `Type:Name` for each child component of the document at `path`.
fn children_of(path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    use busbar_sf_types::registry::child_components;

    let built = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/built/");
    let parent = classify(path).ok_or("the path has no type")?;
    let xml = std::fs::read_to_string(format!("{built}{path}"))?;
    Ok(child_components(parent, &xml)?
        .iter()
        .map(|child| format!("{}:{}", child.metadata_type().name(), child.name()))
        .collect())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    lookups();
    parents();
    inline_children();

    // Paths of both project formats.
    for (path, expected) in [
        ("classes/Invoice.cls", "ApexClass"),
        ("classes/Invoice.cls-meta.xml", "ApexClass"),
        ("objects/Invoice__c.object", "CustomObject"),
        (
            "objects/Invoice__c/fields/Total__c.field-meta.xml",
            "CustomField",
        ),
        ("reports/Sales-meta.xml", "ReportFolder"),
        ("reports/Sales/Pipeline.report", "Report"),
        ("lwc/card/card.js", "LightningComponentBundle"),
        ("settings/Security.settings", "Settings"),
    ] {
        let found = classify(path).map(|t| t.name());
        assert_eq!(found, Some(expected), "{path}");
        println!("{path} -> {expected}");
    }

    // Every file of a retrieve.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/retrieved/68.0");
    let mut files = Vec::new();
    files_under(&root, &mut files)?;
    let mut types = std::collections::BTreeSet::new();
    let mut unclassified = Vec::new();
    for file in &files {
        let relative = file
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");
        if relative == "package.xml" {
            continue;
        }
        match classify(&relative) {
            Some(found) => {
                types.insert(found.name());
            }
            None => unclassified.push(relative),
        }
    }
    println!(
        "{} files, {} types, {} unclassified",
        files.len(),
        types.len(),
        unclassified.len()
    );
    for path in unclassified.iter().take(20) {
        println!("  unclassified: {path}");
    }
    assert!(files.len() > 1000);
    assert!(unclassified.is_empty());

    assert_eq!(
        children_of("objects/Built_Record__c.object")?,
        [
            "CustomField:Amount__c",
            "CustomField:Count__c",
            "CustomField:Due__c"
        ]
    );
    let workflow = children_of("workflows/Built_Record__c.workflow")?;
    assert_eq!(
        workflow,
        [
            "WorkflowAlert:Built_First_Alert",
            "WorkflowAlert:Built_Second_Alert",
            "WorkflowFieldUpdate:Built_Set_Count",
            "WorkflowRule:Built Amount Rule"
        ]
    );
    println!("children of the workflow: {}", workflow.join(", "));
    Ok(())
}
