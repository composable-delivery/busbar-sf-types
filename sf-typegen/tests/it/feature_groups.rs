//! The groups of the committed crate's `[features]` table: `full` is every feature, `all-types`
//! every generated type category and `all-sobjects` every `sobject-*` feature.

use sf_typegen::declarations::{GENERATED_FEATURES_BEGIN, GENERATED_FEATURES_END};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The generated features that are not a type category.
const GENERATED_NOT_CATEGORIES: &[&str] =
    &["all-types", "api-versions", "scratch-org-requirements"];

type Table = BTreeMap<String, Vec<String>>;

fn manifest_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/sf-types/Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The entries of the `[features]` table of `text`.
fn table(text: &str) -> Table {
    let document: toml_edit::DocumentMut = text.parse().expect("the manifest is TOML");
    let features = document["features"]
        .as_table()
        .expect("the manifest has a [features] table");
    features
        .iter()
        .map(|(name, item)| {
            let enables = item
                .as_array()
                .unwrap_or_else(|| panic!("feature {name} is not an array"))
                .iter()
                .map(|value| value.as_str().expect("an entry is a string").to_owned())
                .collect();
            (name.to_owned(), enables)
        })
        .collect()
}

/// The names of the generated type categories: the features between the generator's markers,
/// without the capabilities and the group it writes there.
fn categories(text: &str) -> BTreeSet<String> {
    let (_, rest) = text
        .split_once(GENERATED_FEATURES_BEGIN)
        .expect("the manifest has the opening marker");
    let (generated, _) = rest
        .split_once(GENERATED_FEATURES_END)
        .expect("the manifest has the closing marker");
    table(&format!("[features]\n{generated}"))
        .into_keys()
        .filter(|name| !GENERATED_NOT_CATEGORIES.contains(&name.as_str()))
        .collect()
}

/// The features `feature` enables, directly or through others, without itself. An entry that
/// names a dependency (`dep:x`, `x/y`) is not a feature.
fn closure(table: &Table, feature: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut next = vec![feature];
    while let Some(name) = next.pop() {
        for entry in table
            .get(name)
            .unwrap_or_else(|| panic!("no feature {name}"))
        {
            let is_feature = !entry.starts_with("dep:") && !entry.contains('/');
            if is_feature && seen.insert(entry.clone()) {
                next.push(entry);
            }
        }
    }
    seen
}

/// The features of `table` that `full` does not enable. `default` is left out: it names what a
/// dependent gets without asking, and `full` enables each of its entries.
fn missing_from_full(table: &Table) -> Vec<&str> {
    let enabled = closure(table, "full");
    table
        .keys()
        .map(String::as_str)
        .filter(|name| !["full", "default"].contains(name) && !enabled.contains(*name))
        .collect()
}

#[test]
fn full_enables_every_other_feature() {
    let table = table(&manifest_text());
    let missing = missing_from_full(&table);
    assert!(
        missing.is_empty(),
        "add these to `full` in crates/sf-types/Cargo.toml: {missing:?}"
    );
    let full = closure(&table, "full");
    for feature in closure(&table, "default") {
        assert!(full.contains(&feature), "`full` lacks default's {feature}");
    }
}

#[test]
fn all_types_enables_every_type_category_and_nothing_else() {
    let text = manifest_text();
    let categories = categories(&text);
    assert!(categories.len() > 100, "read only {categories:?}");
    assert_eq!(closure(&table(&text), "all-types"), categories);
}

#[test]
fn all_sobjects_lists_every_sobject_feature() {
    let table = table(&manifest_text());
    let listed: BTreeSet<&str> = table["all-sobjects"].iter().map(String::as_str).collect();
    let sobjects: BTreeSet<&str> = table
        .keys()
        .map(String::as_str)
        .filter(|name| name.starts_with("sobject-"))
        .collect();
    assert!(!sobjects.is_empty());
    assert_eq!(listed, sobjects);
}

#[test]
fn a_feature_left_out_of_full_is_reported() {
    let mut table = table(&manifest_text());
    table.insert("zz-new-feature".to_owned(), Vec::new());
    assert_eq!(missing_from_full(&table), ["zz-new-feature"]);
}
