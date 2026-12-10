//! The committed `sf-typegen/schema/list-semantics.toml`: every entry cites a file of the
//! repository, the statement it cites is there and says what the entry says, and every child
//! type those files state a key of has an entry.

use sf_typegen::declarations::{KeyStatement, ListEntry, ListSemanticsFile, Stage, Stated};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The directory of the files copied from source-deploy-retrieve.
const REGISTRY: &str = "sf-typegen/registry/source-deploy-retrieve";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn text(path: &str) -> String {
    let path = repository().join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()))
}

fn committed() -> ListSemanticsFile {
    let path = "sf-typegen/schema/list-semantics.toml";
    ListSemanticsFile::from_toml(&text(path))
        .unwrap_or_else(|error| panic!("{path} is a list semantics file: {error}"))
}

fn json(source: &str) -> serde_json::Value {
    serde_json::from_str(&text(source)).unwrap_or_else(|error| panic!("{source} is JSON: {error}"))
}

/// A child type a source states the key of: `(parent name, element, key, how the key is
/// stated, dotted path)`.
type StatedChild = (String, String, String, KeyStatement, String);

/// The key of a child the library names the file of: `fullName`, or `name` for an item type
/// without one. The generator checks which of the two an entry must state.
const FILE_NAME: &str = "fullName or name";

/// Returns the key `child` of `parent` is stated to have: its `uniqueIdElement`, or
/// [`FILE_NAME`] when it has none and the parent's `strategies.transformer` is `decomposed`.
fn stated_key(
    parent: &serde_json::Value,
    child: &serde_json::Value,
) -> Option<(String, KeyStatement)> {
    if let Some(key) = child.get("uniqueIdElement").and_then(|v| v.as_str()) {
        return Some((key.to_owned(), KeyStatement::UniqueIdElement));
    }
    let transformer = parent
        .get("strategies")
        .and_then(|strategies| strategies.get("transformer"))
        .and_then(|v| v.as_str());
    (transformer == Some("decomposed"))
        .then(|| (FILE_NAME.to_owned(), KeyStatement::DecomposedChild))
}

/// Each child type `value` states the key of.
fn children_with_keys(value: &serde_json::Value) -> BTreeSet<StatedChild> {
    fn walk(path: &str, parent: &serde_json::Value, out: &mut BTreeSet<StatedChild>) {
        let Some(children) = parent
            .get("children")
            .and_then(|children| children.get("types"))
            .and_then(serde_json::Value::as_object)
        else {
            return;
        };
        for (id, child) in children {
            let child_path = format!("{path}.children.types.{id}");
            if let Some((key, statement)) = stated_key(parent, child) {
                let element = child
                    .get("xmlElementName")
                    .or_else(|| child.get("directoryName"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_else(|| panic!("{child_path} names no element"));
                let name = parent["name"].as_str().expect("a type has a name");
                out.insert((
                    name.into(),
                    element.into(),
                    key,
                    statement,
                    child_path.clone(),
                ));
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

fn entered(entry: &ListEntry) -> StatedChild {
    let key = match entry.key_statement {
        KeyStatement::UniqueIdElement => entry.keys.join(","),
        KeyStatement::DecomposedChild => {
            assert!(
                entry.keys == ["fullName"] || entry.keys == ["name"],
                "{}: {:?}",
                entry.name(),
                entry.keys
            );
            FILE_NAME.to_owned()
        }
    };
    (
        entry.type_name.clone(),
        entry.field.clone(),
        key,
        entry.key_statement,
        entry.entry.clone(),
    )
}

#[test]
fn every_entry_is_a_set_its_source_states() {
    let file = committed();
    assert!(!file.lists.is_empty());
    for entry in &file.lists {
        let name = entry.name();
        assert_eq!(
            entry.semantics,
            Stated::Set,
            "{name}: a source states only sets"
        );
        let stated = children_with_keys(&json(&entry.source));
        assert!(
            stated.contains(&entered(entry)),
            "{name}: {} does not state it at {}",
            entry.source,
            entry.entry
        );
        let beta = entry.source.contains("/presets/");
        assert_eq!(entry.stage == Stage::Beta, beta, "{name}: the stage");
    }
}

#[test]
fn every_child_type_the_cited_files_state_a_key_of_has_an_entry() {
    let file = committed();
    let sources: BTreeSet<&str> = file
        .lists
        .iter()
        .map(|entry| entry.source.as_str())
        .collect();
    let registry = format!("{REGISTRY}/metadataRegistry.json");
    let preset = format!("{REGISTRY}/presets/decomposePermissionSetBeta.json");
    assert_eq!(
        sources,
        BTreeSet::from([registry.as_str(), preset.as_str()])
    );
    for source in sources {
        let entries: BTreeSet<StatedChild> = file
            .lists
            .iter()
            .filter(|entry| entry.source == source)
            .map(entered)
            .collect();
        assert_eq!(entries, children_with_keys(&json(source)), "{source}");
    }
}

#[test]
fn the_registry_states_both_ways_a_key_is_stated() {
    let stated = children_with_keys(&json(&format!("{REGISTRY}/metadataRegistry.json")));
    let has = |parent: &str, element: &str, key: &str, statement| {
        stated
            .iter()
            .any(|(p, e, k, s, _)| p == parent && e == element && k == key && *s == statement)
    };
    assert!(has(
        "Workflow",
        "alerts",
        "fullName",
        KeyStatement::UniqueIdElement
    ));
    assert!(has(
        "CustomObject",
        "fields",
        FILE_NAME,
        KeyStatement::DecomposedChild
    ));
    assert!(!stated.iter().any(|(parent, ..)| parent == "ManagedTopics"));
}

#[test]
fn the_presets_are_of_the_registry_commit() {
    assert_eq!(
        text(&format!("{REGISTRY}/presets/SOURCE")),
        text(&format!("{REGISTRY}/SOURCE")),
        "copy the presets again from the commit the registry is of, with their SOURCE"
    );
}
