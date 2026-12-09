//! The committed `sf-typegen/schema/list-semantics.toml`: every entry cites a file of the
//! repository, the statement it cites is there and says what the entry says, and every child
//! type with a unique id in those files has an entry.

use sf_typegen::declarations::{ListEntry, ListSemanticsFile, Stage, Stated};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed() -> ListSemanticsFile {
    let path = repository().join("sf-typegen/schema/list-semantics.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    ListSemanticsFile::from_toml(&text)
        .unwrap_or_else(|error| panic!("{} is a list semantics file: {error}", path.display()))
}

fn json(source: &str) -> serde_json::Value {
    let path = repository().join(source);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{source} is JSON: {error}"))
}

/// The value at the dotted path `entry` of `value`, and the value of its parent type: the
/// value two steps up, past `children.types`.
fn at<'v>(
    value: &'v serde_json::Value,
    entry: &str,
) -> (&'v serde_json::Value, &'v serde_json::Value) {
    let steps: Vec<&str> = entry.split('.').collect();
    let walk = |steps: &[&str]| {
        steps.iter().fold(value, |value, step| {
            value
                .get(step)
                .unwrap_or_else(|| panic!("{entry}: no {step}"))
        })
    };
    let parent = steps.len().checked_sub(3).map(|end| walk(&steps[..end]));
    (
        walk(&steps),
        parent.unwrap_or_else(|| panic!("{entry} is not a child type")),
    )
}

/// Each child type with a `uniqueIdElement` in `value`, as `(parent name, element, key,
/// dotted path)`.
fn children_with_unique_ids(
    value: &serde_json::Value,
) -> BTreeSet<(String, String, String, String)> {
    fn walk(
        path: &str,
        parent: &serde_json::Value,
        out: &mut BTreeSet<(String, String, String, String)>,
    ) {
        let Some(children) = parent
            .get("children")
            .and_then(|children| children.get("types"))
            .and_then(serde_json::Value::as_object)
        else {
            return;
        };
        for (id, child) in children {
            let child_path = format!("{path}.children.types.{id}");
            if let Some(key) = child.get("uniqueIdElement").and_then(|v| v.as_str()) {
                let element = child
                    .get("xmlElementName")
                    .or_else(|| child.get("directoryName"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_else(|| panic!("{child_path} names no element"));
                let name = parent["name"].as_str().expect("a type has a name");
                out.insert((name.into(), element.into(), key.into(), child_path.clone()));
            }
            walk(&child_path, child, out);
        }
    }
    let mut out = BTreeSet::new();
    for (id, top) in value["types"].as_object().expect("a registry has types") {
        walk(&format!("types.{id}"), top, &mut out);
    }
    out
}

#[test]
fn every_entry_says_what_its_source_states() {
    let file = committed();
    assert!(!file.lists.is_empty());
    for entry in &file.lists {
        let name = entry.name();
        let source = json(&entry.source);
        let (child, parent) = at(&source, &entry.entry);
        assert_eq!(
            entry.semantics,
            Stated::Set,
            "{name}: a source states only sets"
        );
        assert_eq!(
            child.get("uniqueIdElement").and_then(|v| v.as_str()),
            entry.keys.first().map(String::as_str),
            "{name}: the key is the child's uniqueIdElement"
        );
        assert_eq!(entry.keys.len(), 1, "{name}");
        let element = child
            .get("xmlElementName")
            .or_else(|| child.get("directoryName"))
            .and_then(|v| v.as_str());
        assert_eq!(element, Some(entry.field.as_str()), "{name}: the element");
        assert_eq!(
            parent["name"].as_str(),
            Some(entry.type_name.as_str()),
            "{name}: the parent"
        );
        let beta = entry.source.contains("/presets/");
        assert_eq!(entry.stage == Stage::Beta, beta, "{name}: the stage");
    }
}

#[test]
fn every_child_type_with_a_unique_id_in_the_cited_files_has_an_entry() {
    let file = committed();
    let sources: BTreeSet<&str> = file
        .lists
        .iter()
        .map(|entry| entry.source.as_str())
        .collect();
    assert_eq!(
        sources,
        BTreeSet::from([
            "sf-typegen/registry/source-deploy-retrieve/metadataRegistry.json",
            "sf-typegen/registry/source-deploy-retrieve/presets/decomposePermissionSetBeta.json",
        ])
    );
    for source in sources {
        let stated = children_with_unique_ids(&json(source));
        let entered: BTreeSet<(String, String, String, String)> = file
            .lists
            .iter()
            .filter(|entry| entry.source == source)
            .map(|entry: &ListEntry| {
                (
                    entry.type_name.clone(),
                    entry.field.clone(),
                    entry.keys[0].clone(),
                    entry.entry.clone(),
                )
            })
            .collect();
        assert_eq!(entered, stated, "{source}");
    }
}

#[test]
fn the_preset_is_the_one_of_the_registry_commit() {
    let source = std::fs::read_to_string(
        repository().join("sf-typegen/registry/source-deploy-retrieve/SOURCE"),
    )
    .expect("the registry names its commit");
    assert!(
        source.contains("cd42d0ec964fa898c093f153e02c436e2deb6efa"),
        "the preset was copied from the commit cd42d0ec; copy it again when SOURCE changes"
    );
}
