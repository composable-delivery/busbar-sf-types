//! The groups of the committed crate's `[features]` table: `full` is every feature, `all-types`
//! every generated type category and `all-sobjects` every `sobject-*` feature. The pages that
//! define the groups in prose, and those that list the features docs.rs builds with, say what
//! the manifest does.

use sf_typegen::declarations::{GENERATED_FEATURES_BEGIN, GENERATED_FEATURES_END};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The generated features that are not a type category.
const GENERATED_NOT_CATEGORIES: &[&str] = &[
    "all-types",
    "api-versions",
    "declaration-sources",
    "documentation-links",
    "scratch-org-requirements",
];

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

/// The pages that define the three groups in prose, each with one bullet for each group.
const DEFINITIONS: &[&str] = &[
    "crates/sf-types/README.md",
    "crates/sf-types/src/lib.md",
    "docs/reference/features.md",
    "docs/how-to/choose-features.md",
];

/// The pages that list the features docs.rs builds with.
const DOCS_RS_LISTS: &[&str] = &[
    "docs/reference/features.md",
    "docs/explanation/docs-rs-without-schemars.md",
];

const NUMBERS: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

fn page(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The one line of `text`, which `path` holds, that starts with `start`, without `start`.
fn line_after<'a>(path: &str, text: &'a str, start: &str) -> &'a str {
    let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix(start)).collect();
    assert_eq!(lines.len(), 1, "{path}: lines that start with {start:?}");
    lines[0]
}

/// The text between code marks in `text`.
fn code(text: &str) -> BTreeSet<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn names<'a>(names: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    names.into_iter().map(str::to_owned).collect()
}

/// The bundles: the features written by hand that enable other features and compile nothing
/// themselves, so each entry is a feature.
fn bundles(text: &str) -> BTreeSet<String> {
    let categories = categories(text);
    let table = table(text);
    table
        .keys()
        .filter(|name| {
            !["default", "full", "all-types", "all-sobjects"].contains(&name.as_str())
                && !name.starts_with("sobject-")
                && !categories.contains(*name)
                && enables_only_features(&table, name)
        })
        .cloned()
        .collect()
}

/// Whether `feature` enables something and each entry is a feature, not a dependency.
fn enables_only_features(table: &Table, feature: &str) -> bool {
    let entries = &table[feature];
    !entries.is_empty() && entries.iter().all(|entry| table.contains_key(entry))
}

/// The capabilities: what remains of `full` without the two groups, the types, the records and
/// the bundles.
fn capabilities(text: &str) -> BTreeSet<String> {
    let mut left = closure(&table(text), "full");
    for group in [categories(text), bundles(text)] {
        left.retain(|name| !group.contains(name));
    }
    left.retain(|name| {
        !["all-types", "all-sobjects"].contains(&name.as_str()) && !name.starts_with("sobject-")
    });
    left
}

fn docs_rs_features(text: &str) -> BTreeSet<String> {
    let document: toml_edit::DocumentMut = text.parse().expect("the manifest is TOML");
    document["package"]["metadata"]["docs"]["rs"]["features"]
        .as_array()
        .expect("[package.metadata.docs.rs] lists features")
        .iter()
        .map(|value| value.as_str().expect("an entry is a string").to_owned())
        .collect()
}

#[test]
fn the_pages_define_full_by_the_capabilities_of_the_manifest() {
    let capabilities = capabilities(&manifest_text());
    assert!(capabilities.contains("schemars"), "read {capabilities:?}");
    for path in DEFINITIONS {
        let text = page(path);
        let full = line_after(path, &text, "- `full`: ");
        let (groups, rest) = full
            .split_once("every capability feature (")
            .unwrap_or_else(|| panic!("{path}: `full` names no capability features"));
        let (listed, rest) = rest.split_once(')').expect("the list is closed");
        assert!(groups.starts_with("every feature of the crate: "), "{path}");
        assert_eq!(code(groups), names(["all-types", "all-sobjects"]), "{path}");
        assert_eq!(code(listed), capabilities, "{path}");
        assert_eq!(rest, " and every use-case bundle.", "{path}");
    }
}

#[test]
fn the_pages_define_all_types_without_a_capability() {
    let text = manifest_text();
    let all_types = closure(&table(&text), "all-types");
    assert!(all_types.is_disjoint(&capabilities(&text)));
    for path in DEFINITIONS {
        assert_eq!(
            line_after(path, &page(path), "- `all-types`: "),
            "every generated metadata, settings and packaging type category. \
             It enables no capability feature.",
            "{path}"
        );
    }
}

#[test]
fn the_pages_count_the_sobject_features() {
    let table = table(&manifest_text());
    let count = NUMBERS[table["all-sobjects"].len()];
    for path in DEFINITIONS {
        let text = page(path);
        assert_eq!(
            line_after(path, &text, "- `all-sobjects`: "),
            format!("the {count} `sobject-…` record features."),
            "{path}"
        );
        // The rows of the feature tables; a page may have none, or one that gives no number.
        for row in text
            .lines()
            .filter_map(|l| l.strip_prefix("| `all-sobjects` | The "))
        {
            assert_eq!(
                row,
                format!("{count} `sobject-…` record features |"),
                "{path}"
            );
        }
    }
}

#[test]
fn the_reference_page_lists_each_sobject_feature_and_bundle() {
    let text = manifest_text();
    let table = table(&text);
    let path = "docs/reference/features.md";
    let page = page(path);
    let section = |heading: &str| {
        let (_, rest) = page
            .split_once(&format!("\n## {heading}\n"))
            .unwrap_or_else(|| panic!("{path} has no section {heading}"));
        rest.split("\n## ").next().unwrap_or_default().to_owned()
    };
    // The cells of each row that starts with a feature's name.
    let rows = |heading: &str| -> BTreeMap<String, BTreeSet<String>> {
        section(heading)
            .lines()
            .filter_map(|line| line.strip_prefix("| `")?.split_once("` | "))
            .map(|(name, rest)| (name.to_owned(), code(rest)))
            .collect()
    };

    let sobjects: BTreeSet<String> = rows("Standard object features").into_keys().collect();
    assert_eq!(sobjects, table["all-sobjects"].iter().cloned().collect());

    let expected: BTreeMap<String, BTreeSet<String>> = bundles(&text)
        .into_iter()
        .map(|name| {
            let enables = table[&name].iter().cloned().collect();
            (name, enables)
        })
        .collect();
    assert_eq!(rows("Bundles"), expected);
}

#[test]
fn the_pages_list_the_features_docs_rs_builds_with() {
    let text = manifest_text();
    let features = docs_rs_features(&text);
    for path in DOCS_RS_LISTS {
        let page = page(path);
        let lines: Vec<&str> = page
            .lines()
            .filter(|line| {
                line.starts_with("The documentation") && line.contains("is built with `")
            })
            .collect();
        assert_eq!(lines.len(), 1, "{path}: lines that list the features");
        let (_, list) = lines[0]
            .split_once("is built with ")
            .expect("matched above");
        // The list ends at the end of its sentence or at the clause that follows it.
        let end = [", which", "."]
            .iter()
            .filter_map(|mark| list.find(mark))
            .min()
            .unwrap_or(list.len());
        assert_eq!(code(&list[..end]), features, "{path}");
    }

    // Both pages say what is left out: `schemars` alone, as the bundles add no item.
    let table = table(&text);
    let mut built = features.clone();
    for feature in &features {
        built.extend(closure(&table, feature));
    }
    let mut full = closure(&table, "full");
    for bundle in bundles(&text) {
        full.remove(&bundle);
        built.remove(&bundle);
    }
    let missing: BTreeSet<String> = full.difference(&built).cloned().collect();
    assert_eq!(missing, names(["schemars"]));
}
