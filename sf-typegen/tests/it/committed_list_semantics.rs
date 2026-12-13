//! The sets the generator derives from the committed registry and its beta preset: the
//! statements are those of the files, and the presets are of the registry's commit.

use sf_typegen::declarations::{stated_sets, StatedBy, StatedKey, StatedSet};
use sf_typegen::registry::RegistryFile;
use std::collections::BTreeSet;
use std::path::Path;

/// The directory of the files copied from source-deploy-retrieve.
const REGISTRY: &str = "sf-typegen/registry/source-deploy-retrieve";

fn text(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()))
}

fn sets_of(file: &str, stated_by: &StatedBy) -> Vec<StatedSet> {
    let path = format!("{REGISTRY}/{file}");
    let registry: RegistryFile = serde_json::from_str(&text(&path))
        .unwrap_or_else(|error| panic!("{path} is a registry file: {error}"));
    stated_sets(stated_by, &registry)
}

fn registry_sets() -> Vec<StatedSet> {
    sets_of("metadataRegistry.json", &StatedBy::Registry)
}

fn preset_sets() -> Vec<StatedSet> {
    let name = "decomposePermissionSetBeta.json";
    sets_of(&format!("presets/{name}"), &StatedBy::Preset(name.into()))
}

fn find<'a>(sets: &'a [StatedSet], owner: &str, field: &str) -> Option<&'a StatedSet> {
    sets.iter()
        .find(|set| set.owner() == owner && set.field() == field)
}

#[test]
fn no_list_is_stated_twice_across_the_committed_files() {
    let registry = registry_sets();
    let preset = preset_sets();
    let mut lists = BTreeSet::new();
    for set in registry.iter().chain(&preset) {
        assert!(
            lists.insert((set.owner(), set.field())),
            "{set} states a list another statement states"
        );
    }
}

#[test]
fn the_registry_states_both_ways_a_key_is_stated() {
    let registry = registry_sets();
    let alerts = find(&registry, "Workflow", "alerts").expect("Workflow.alerts is stated");
    assert_eq!(alerts.key(), &StatedKey::UniqueIdElement("fullName".into()));
    let fields = find(&registry, "CustomObject", "fields").expect("CustomObject.fields is stated");
    assert_eq!(fields.key(), &StatedKey::DecomposedFileName);
}

#[test]
fn the_preset_states_the_sets_of_a_decomposed_permission_set() {
    let preset = preset_sets();
    let class_access =
        find(&preset, "PermissionSet", "classAccesses").expect("PermissionSet.classAccesses");
    assert_eq!(
        class_access.key(),
        &StatedKey::UniqueIdElement("apexClass".into())
    );
    assert_eq!(
        class_access.stated_by(),
        &StatedBy::Preset("decomposePermissionSetBeta.json".into())
    );
}

#[test]
fn a_child_without_a_key_of_a_parent_that_is_not_decomposed_states_nothing() {
    let registry = registry_sets();
    assert!(!registry.iter().any(|set| set.owner() == "ManagedTopics"));
}

#[test]
fn the_presets_are_of_the_registry_commit() {
    assert_eq!(
        text(&format!("{REGISTRY}/presets/SOURCE")),
        text(&format!("{REGISTRY}/SOURCE")),
        "copy the presets again from the commit the registry is of, with their SOURCE"
    );
}
