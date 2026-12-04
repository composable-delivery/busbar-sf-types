//! [`OutputCrate::with_manifest`]: the generator rewrites the lines of the `[features]` table
//! between its two marker comments and keeps every other byte of the manifest, and it deletes
//! the generated files it no longer emits.

use crate::generated::{fixture, fixture_source, sources};
use sf_typegen::declarations::{
    Generation, GenerationError, OutputCrate, GENERATED_FEATURES_BEGIN, GENERATED_FEATURES_END,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// A generation of fixture `case` whose output crate has a manifest of the given text, with the
/// manifest's text before and after.
struct ManifestRun {
    generation: Result<Generation, GenerationError>,
    path: PathBuf,
    before: String,
    after: String,
    _dir: tempfile::TempDir,
}

fn run_text(case: &str, before: &str) -> ManifestRun {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let path = dir.path().join("Cargo.toml");
    fs::write(&path, before).expect("writing the manifest");
    let output = OutputCrate::new(dir.path().join("src")).with_manifest(&path);
    let generation = sources([fixture_source(case)]).generate(&output);
    let after = fs::read_to_string(&path).expect("reading the manifest back");
    ManifestRun {
        generation,
        path,
        before: before.to_owned(),
        after,
        _dir: dir,
    }
}

fn run(case: &str, manifest_case: &str) -> ManifestRun {
    let before = fs::read_to_string(fixture(manifest_case).join("Cargo.toml"))
        .expect("the manifest fixture");
    run_text(case, &before)
}

impl ManifestRun {
    fn generation(&self) -> &Generation {
        self.generation
            .as_ref()
            .unwrap_or_else(|e| panic!("generating failed: {e}"))
    }
}

/// The text before the begin marker line, and the text from the end marker line on.
fn outside_markers(text: &str) -> (&str, &str) {
    let begin = text
        .find(GENERATED_FEATURES_BEGIN)
        .expect("the begin marker");
    let end = text.find(GENERATED_FEATURES_END).expect("the end marker");
    (&text[..begin], &text[end..])
}

/// The lines between the markers.
fn generated_lines(text: &str) -> Vec<&str> {
    let begin = text
        .find(GENERATED_FEATURES_BEGIN)
        .expect("the begin marker");
    let end = text.find(GENERATED_FEATURES_END).expect("the end marker");
    text[begin + GENERATED_FEATURES_BEGIN.len()..end]
        .lines()
        .filter(|line| !line.is_empty())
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
fn manifest_outside_the_markers_is_byte_for_byte_unchanged() {
    let run = run("feature_dependencies", "manifest");
    run.generation();
    assert_eq!(outside_markers(&run.after), outside_markers(&run.before));
}

#[test]
fn hand_kept_features_and_comments_survive_with_their_text_and_order() {
    let run = run("feature_dependencies", "manifest");
    let generation = run.generation();
    let table = features_table(&run.after);
    for kept in ["default", "schemars", "deployments", "sobject-extra"] {
        assert!(table.contains_key(kept), "{kept} is gone");
        assert!(!generation.features.contains_key(kept));
    }
    for line in [
        "# The default build",
        "default = [\"common\"]",
        "schemars = []   # an extra the generator does not own",
        "deployments = [\"objects\", \"flows\"]",
        "sobject-extra = [\"deployments\"]",
    ] {
        assert!(run.after.contains(line), "{line} is not kept");
    }
}

#[test]
fn the_lines_between_the_markers_are_the_generations_table() {
    let run = run("feature_dependencies", "manifest");
    let table = features_table(&run.after);
    for (feature, enabled) in &run.generation().features {
        assert_eq!(table.get(feature), Some(enabled), "feature {feature}");
    }
    assert_eq!(
        generated_lines(&run.after).len(),
        run.generation().features.len()
    );
}

#[test]
fn a_generated_feature_the_generation_no_longer_emits_is_removed() {
    let run = run("feature_dependencies", "manifest");
    run.generation();
    assert!(run.before.contains("gone = [\"common\"]"));
    assert!(!features_table(&run.after).contains_key("gone"));
    assert!(!run.after.contains("stale"));
}

#[test]
fn rewritten_manifest_is_in_the_files_written() {
    let run = run("feature_dependencies", "manifest");
    assert!(run.generation().files_written.contains(&run.path));
}

#[test]
fn generating_twice_leaves_the_manifest_unchanged() {
    let first = run("feature_dependencies", "manifest");
    first.generation();
    let second = run_text("feature_dependencies", &first.after);
    second.generation();
    assert_eq!(second.after, first.after);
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
    let run = run_text("feature_dependencies", "[package\nname = \"broken\"\n");
    let error = run.generation.expect_err("the manifest is not TOML");
    assert!(
        matches!(&error, GenerationError::Manifest { path, .. } if path == Path::new(&run.path)),
        "got {error}"
    );
    assert_eq!(run.after, run.before);
}

#[test]
fn manifest_without_the_markers_is_an_error_and_is_left_as_it_is() {
    let run = run_text("feature_dependencies", "[features]\ndefault = []\n");
    let error = run.generation.expect_err("the markers are missing");
    assert!(
        matches!(&error, GenerationError::ManifestMarkers { path } if path == Path::new(&run.path)),
        "got {error}"
    );
    assert_eq!(run.after, run.before);
}

#[test]
fn manifest_with_the_markers_in_the_wrong_order_is_an_error() {
    let text = format!("[features]\n{GENERATED_FEATURES_END}\n{GENERATED_FEATURES_BEGIN}\n");
    let run = run_text("feature_dependencies", &text);
    assert!(matches!(
        run.generation,
        Err(GenerationError::ManifestMarkers { .. })
    ));
}

#[test]
fn a_hand_kept_feature_that_enables_a_missing_feature_is_an_error_naming_both() {
    let text = format!(
        "[features]\nai-dev = [\"apex\", \"discovery\"]\n{GENERATED_FEATURES_BEGIN}\n{GENERATED_FEATURES_END}\n"
    );
    let run = run_text("feature_dependencies", &text);
    let error = run.generation.expect_err("discovery does not exist");
    assert!(
        matches!(
            &error,
            GenerationError::UnknownFeature { feature, enables, .. }
                if feature == "ai-dev" && enables == "discovery"
        ),
        "got {error}"
    );
    let message = error.to_string();
    assert!(
        message.contains("ai-dev") && message.contains("discovery"),
        "{message}"
    );
    assert_eq!(run.after, run.before);
}

#[test]
fn a_hand_kept_feature_may_enable_a_package_a_generated_feature_and_a_hand_kept_one() {
    let text = format!(
        "[features]\nextra = [\"dep:serde\", \"serde/derive\", \"apex\", \"other\"]\nother = []\n{GENERATED_FEATURES_BEGIN}\n{GENERATED_FEATURES_END}\n"
    );
    let run = run_text("feature_dependencies", &text);
    run.generation();
}

#[test]
fn markers_under_another_table_are_an_error_and_the_manifest_is_left_as_it_is() {
    let text = format!(
        "[features]\ndefault = []\n\n[dependencies]\n{GENERATED_FEATURES_BEGIN}\n{GENERATED_FEATURES_END}\n"
    );
    let run = run_text("feature_dependencies", &text);
    let error = run
        .generation
        .expect_err("the markers are not in [features]");
    assert!(
        matches!(&error, GenerationError::FeatureOutsideFeaturesTable { path, .. } if path == Path::new(&run.path)),
        "got {error}"
    );
    assert_eq!(run.after, run.before);
}

#[test]
fn markers_in_a_manifest_with_no_features_table_are_an_error() {
    let text =
        format!("[package]\nname = \"x\"\n{GENERATED_FEATURES_BEGIN}\n{GENERATED_FEATURES_END}\n");
    let run = run_text("feature_dependencies", &text);
    assert!(matches!(
        run.generation,
        Err(GenerationError::FeatureOutsideFeaturesTable { .. })
    ));
}

/// A manifest with the optional dependency `serde`, the dependency `plain`, the hand-kept
/// feature `kept` listing `entry`, and the generated lines.
fn run_enabling(entry: &str) -> ManifestRun {
    let text = format!(
        "[dependencies]\nserde = {{ version = \"1\", optional = true }}\nplain = \"1\"\n\n[features]\nkept = [\"{entry}\"]\n{GENERATED_FEATURES_BEGIN}\n{GENERATED_FEATURES_END}\n"
    );
    run_text("feature_dependencies", &text)
}

#[test]
fn a_hand_kept_feature_may_enable_each_form_cargo_accepts() {
    for entry in [
        "serde",
        "dep:serde",
        "serde/derive",
        "serde?/derive",
        "plain/x",
        "kept",
    ] {
        let run = run_enabling(entry);
        if let Err(error) = &run.generation {
            panic!("{entry} is refused: {error}");
        }
    }
}

#[test]
fn a_hand_kept_feature_may_not_enable_a_dependency_that_is_not_optional_or_an_unknown_name() {
    for entry in ["plain", "nope"] {
        let run = run_enabling(entry);
        let error = run.generation.expect_err(entry);
        assert!(
            matches!(&error, GenerationError::UnknownFeature { enables, .. } if enables == entry),
            "{entry}: got {error}"
        );
    }
}

/// The first line of every generated file.
const HEADER: &str =
    "//! Generated by `sf-typegen` from the Salesforce TypeScript declarations. Do not edit.";

#[test]
fn a_generated_file_the_generation_no_longer_emits_is_deleted_and_listed() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let src = dir.path().join("src");
    let stale = src.join("metadata").join("old.rs");
    fs::create_dir_all(stale.parent().expect("a parent")).expect("a directory");
    fs::write(&stale, format!("{HEADER}\npub struct Old;\n")).expect("a stale module");
    let only_stale = src.join("gone").join("deep");
    fs::create_dir_all(&only_stale).expect("directories");
    fs::write(only_stale.join("mod.rs"), format!("{HEADER}\n")).expect("a stale module");
    let generation = sources([fixture_source("feature_dependencies")])
        .generate(&OutputCrate::new(&src))
        .unwrap_or_else(|e| panic!("generating failed: {e}"));
    assert!(!stale.exists());
    assert!(!src.join("gone").exists(), "the empty directories stay");
    assert_eq!(
        generation.files_removed,
        [only_stale.join("mod.rs"), stale.clone()]
    );
    assert!(src.join("lib.rs").is_file());
}

#[test]
fn a_file_without_the_generated_header_is_never_deleted() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let src = dir.path().join("src");
    fs::create_dir_all(src.join("values")).expect("a directory");
    let kept = [
        src.join("values").join("mod.rs"),
        src.join("traits.rs"),
        src.join("registry_table.rs"),
    ];
    fs::write(&kept[0], "//! Written by hand.\n").expect("a hand-written module");
    fs::write(&kept[1], "pub trait T {}\n").expect("a hand-written module");
    fs::write(
        &kept[2],
        "//! Generated by `sf-typegen` from the committed `metadataRegistry.json`. Do not edit.\n",
    )
    .expect("another generator's file");
    let generation = sources([fixture_source("feature_dependencies")])
        .generate(&OutputCrate::new(&src))
        .unwrap_or_else(|e| panic!("generating failed: {e}"));
    assert!(generation.files_removed.is_empty());
    for path in &kept {
        assert!(path.is_file(), "{} was deleted", path.display());
    }
}

#[test]
fn generating_over_its_own_output_removes_nothing() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let src = dir.path().join("src");
    let generate = || {
        sources([fixture_source("feature_dependencies")])
            .generate(&OutputCrate::new(&src))
            .unwrap_or_else(|e| panic!("generating failed: {e}"))
    };
    generate();
    assert!(generate().files_removed.is_empty());
}
