//! [`OutputCrate::with_manifest`]: the generator rewrites the entries of the `[features]`
//! table it owns and keeps every other byte of the manifest.

use crate::generated::{fixture, fixture_source, sources};
use sf_typegen::declarations::{Generation, GenerationError, OutputCrate};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// A generation of fixture `case` whose output crate has a copy of the manifest fixture
/// `manifest_case`, with the manifest's text before and after.
struct ManifestRun {
    generation: Result<Generation, GenerationError>,
    path: PathBuf,
    before: String,
    after: String,
    _dir: tempfile::TempDir,
}

fn run(case: &str, manifest_case: &str) -> ManifestRun {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let path = dir.path().join("Cargo.toml");
    let before = fs::read_to_string(fixture(manifest_case).join("Cargo.toml"))
        .expect("the manifest fixture");
    fs::write(&path, &before).expect("copying the manifest");
    let output = OutputCrate::new(dir.path().join("src")).with_manifest(&path);
    let generation = sources([fixture_source(case)]).generate(&output);
    let after = fs::read_to_string(&path).expect("reading the manifest back");
    ManifestRun {
        generation,
        path,
        before,
        after,
        _dir: dir,
    }
}

impl ManifestRun {
    fn generation(&self) -> &Generation {
        self.generation
            .as_ref()
            .unwrap_or_else(|e| panic!("generating failed: {e}"))
    }
}

/// The text before the `[features]` header, and the text from the first table header after
/// it to the end.
fn outside_features(text: &str) -> (&str, &str) {
    let start = text.find("\n[features]\n").expect("a [features] table") + 1;
    let rest = &text[start + "[features]\n".len()..];
    let end = rest
        .find("\n[")
        .map_or(text.len(), |i| start + "[features]\n".len() + i + 1);
    (&text[..start], &text[end..])
}

/// The lines of the `[features]` table whose key the generator does not own, in order.
fn unowned_feature_lines<'t>(text: &'t str, owned: &BTreeSet<String>) -> Vec<&'t str> {
    let start = text.find("\n[features]\n").expect("a [features] table") + "\n[features]\n".len();
    text[start..]
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter(|line| {
            let key = line
                .split('=')
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            line.trim_start().starts_with('#') || (!key.is_empty() && !owned.contains(key))
        })
        .collect()
}

/// The `[features]` table of `text`, as feature -> enabled features.
fn features_table(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let document: toml_edit::DocumentMut = text.parse().expect("a valid manifest");
    let table = document["features"].as_table().expect("a [features] table");
    table
        .iter()
        .map(|(key, value)| {
            let enabled = value
                .as_array()
                .expect("a feature is an array")
                .iter()
                .map(|v| v.as_str().expect("a feature name").to_owned())
                .collect();
            (key.to_owned(), enabled)
        })
        .collect()
}

#[test]
fn manifest_outside_the_features_table_is_byte_for_byte_unchanged() {
    let run = run("feature_dependencies", "manifest");
    run.generation();
    assert_eq!(outside_features(&run.after), outside_features(&run.before));
}

#[test]
fn unowned_features_and_comments_keep_their_text_and_order() {
    let run = run("feature_dependencies", "manifest");
    let owned: BTreeSet<String> = run.generation().features.keys().cloned().collect();
    assert_eq!(
        unowned_feature_lines(&run.after, &owned),
        unowned_feature_lines(&run.before, &owned)
    );
    assert_eq!(
        unowned_feature_lines(&run.before, &owned),
        [
            "# The default build",
            "default = [\"common\"]",
            "schemars = []   # an extra the generator does not own",
            "deployments = [\"objects\", \"flows\"]",
        ]
    );
}

#[test]
fn owned_features_in_the_manifest_equal_the_generations_table() {
    let run = run("feature_dependencies", "manifest");
    let table = features_table(&run.after);
    for (feature, enabled) in &run.generation().features {
        assert_eq!(table.get(feature), Some(enabled), "feature {feature}");
    }
    assert_ne!(
        table.get("objects"),
        Some(&BTreeSet::from(["stale".to_owned()]))
    );
}

#[test]
fn rewritten_manifest_is_in_the_files_written() {
    let run = run("feature_dependencies", "manifest");
    assert!(run.generation().files_written.contains(&run.path));
}

#[test]
fn generating_twice_leaves_the_manifest_unchanged() {
    let first = run("cyclic_references", "manifest");
    first.generation();
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let path = dir.path().join("Cargo.toml");
    fs::write(&path, &first.after).expect("copying the manifest");
    sources([fixture_source("cyclic_references")])
        .generate(&OutputCrate::new(dir.path().join("src")).with_manifest(&path))
        .unwrap_or_else(|e| panic!("generating again failed: {e}"));
    assert_eq!(
        fs::read_to_string(&path).expect("the manifest"),
        first.after
    );
}

#[test]
fn without_a_manifest_no_manifest_is_written() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let generation = sources([fixture_source("feature_dependencies")])
        .generate(&OutputCrate::new(dir.path()))
        .unwrap_or_else(|e| panic!("generating failed: {e}"));
    assert!(
        generation
            .files_written
            .iter()
            .all(|f| f.extension().is_some_and(|e| e == "rs")),
        "{:?}",
        generation.files_written
    );
    assert!(!dir.path().join("Cargo.toml").exists());
}

#[test]
fn manifest_that_is_not_toml_is_a_manifest_error() {
    let run = run("feature_dependencies", "invalid_manifest");
    let error = run.generation.expect_err("the manifest is not TOML");
    assert!(
        matches!(&error, GenerationError::Manifest { path, .. } if path == Path::new(&run.path)),
        "got {error}"
    );
    assert_eq!(run.after, run.before);
}
