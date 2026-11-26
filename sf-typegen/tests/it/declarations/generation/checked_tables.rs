//! `DeclarationSources::with_checked_categories` and `with_checked_overlays`: a component no
//! category claims, a category entry that names no declared type and an overlay that matches no
//! generated type or field are refused, each error names every offending entry, and the
//! committed tables generate cleanly.

use crate::generated::{committed_sources, fixture_source, sources};
use sf_typegen::categories::{unmatched_explicit_types, TypeCategory, CATEGORIES};
use sf_typegen::declarations::{DeclarationSources, GenerationError, OutputCrate};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Generates `sources` into a new directory and returns the error, which must be one, and the
/// number of entries the directory then holds.
fn refused(sources: &DeclarationSources) -> (GenerationError, usize) {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let src = dir.path().join("src");
    let error = sources
        .generate(&OutputCrate::new(&src))
        .expect_err("the tables are refused");
    let written = fs::read_dir(dir.path())
        .expect("a readable directory")
        .count();
    (error, written)
}

/// The two-category fixture, whose components every category claims, with the overlays `text`
/// in a file of `dir`.
fn with_overlays(dir: &tempfile::TempDir, text: &str) -> DeclarationSources {
    let path = dir.path().join("overlays.toml");
    fs::write(&path, text).expect("an overlay file");
    sources([fixture_source("placement_two_categories")])
        .with_overlays(path)
        .with_checked_overlays()
}

const MATCHING_OVERLAYS: &str = r#"
[ApexComp]
description = "A component."
[ApexComp.fields]
part = "Its part."
fullName = "Its name, from the base."

[FlowStatus]
description = "An enumeration."
"#;

#[test]
fn a_component_no_category_claims_is_refused_naming_every_one_and_nothing_is_written() {
    let checked = sources([fixture_source("uncategorized_components")]).with_checked_categories();
    let (error, written) = refused(&checked);
    assert!(
        matches!(
            &error,
            GenerationError::UncategorizedComponents { names } if names == &["ZzGadget", "ZzWidget"]
        ),
        "got {error}"
    );
    let text = error.to_string();
    assert!(
        text.contains("ZzGadget") && text.contains("ZzWidget"),
        "{text}"
    );
    assert_eq!(written, 0);
}

#[test]
fn an_unchecked_generation_still_places_the_component_in_uncategorized() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let generation = sources([fixture_source("uncategorized_components")])
        .generate(&OutputCrate::new(dir.path()))
        .expect("an unchecked generation");
    assert_eq!(
        generation.uncategorized_components,
        ["ZzGadget", "ZzWidget"]
    );
}

#[test]
fn overlays_that_match_generated_types_and_fields_are_accepted() {
    let dir = tempfile::tempdir().expect("a temporary output crate");
    let overlays = tempfile::tempdir().expect("a temporary overlay directory");
    with_overlays(&overlays, MATCHING_OVERLAYS)
        .generate(&OutputCrate::new(dir.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
}

#[test]
fn an_overlay_of_a_type_that_is_not_generated_is_refused_naming_every_one() {
    let overlays = format!(
        "{MATCHING_OVERLAYS}\n[ZzNoSuchType]\ndescription = \"x\"\n\n[AaNoSuchType]\ndescription = \"x\"\n"
    );
    let directory = tempfile::tempdir().expect("a temporary overlay directory");
    let (error, written) = refused(&with_overlays(&directory, &overlays));
    assert!(
        matches!(
            &error,
            GenerationError::UnmatchedOverlays { entries } if entries == &["AaNoSuchType", "ZzNoSuchType"]
        ),
        "got {error}"
    );
    assert!(error.to_string().contains("ZzNoSuchType"));
    assert_eq!(written, 0);
}

#[test]
fn an_overlay_of_a_field_the_type_lacks_is_refused_naming_every_one() {
    let overlays = r#"
[ApexComp]
description = "A component."
[ApexComp.fields]
part = "Its part."
phantom = "No such field."

[CustomObjectComp.fields]
statuses = "Its statuses."
ghost = "No such field."

[FlowStatus.fields]
On = "An enumeration has no fields."
"#;
    let directory = tempfile::tempdir().expect("a temporary overlay directory");
    let (error, written) = refused(&with_overlays(&directory, overlays));
    assert!(
        matches!(
            &error,
            GenerationError::UnmatchedOverlays { entries }
                if entries == &["ApexComp.phantom", "CustomObjectComp.ghost", "FlowStatus.On"]
        ),
        "got {error}"
    );
    assert_eq!(written, 0);
}

fn category(name: &'static str, explicit: &'static [&'static str]) -> TypeCategory {
    TypeCategory {
        name,
        feature: name,
        module_path: "metadata/x.rs",
        description: "A category",
        patterns: &[],
        explicit_types: explicit,
    }
}

#[test]
fn a_category_entry_that_names_no_declared_type_is_listed_with_its_category_sorted() {
    let categories = [
        category("flows", &["FlowPart", "ZzGone"]),
        category("apex", &["ApexComp", "AaGone"]),
    ];
    let declared: BTreeSet<&str> = ["ApexComp", "FlowPart"].into();
    assert_eq!(
        unmatched_explicit_types(&categories, &declared),
        ["apex: AaGone", "flows: ZzGone"]
    );
}

#[test]
fn a_generation_refuses_the_category_entries_that_its_declarations_do_not_declare() {
    let checked = sources([fixture_source("placement_two_categories")]).with_checked_categories();
    let (error, written) = refused(&checked);
    let declared: BTreeSet<&str> = [
        "Metadata",
        "ApexComp",
        "CustomObjectComp",
        "FlowPart",
        "FlowStatus",
        "ApexOnly",
    ]
    .into();
    let expected = unmatched_explicit_types(CATEGORIES, &declared);
    assert!(
        matches!(
            &error,
            GenerationError::UnmatchedCategoryEntries { entries } if entries == &expected
        ),
        "got {error}"
    );
    assert!(expected.contains(&"applications: AppMenu".to_owned()));
    assert!(error.to_string().contains("applications: AppMenu"));
    assert_eq!(written, 0);
}

#[test]
fn categories_whose_entries_all_name_declared_types_list_nothing() {
    let categories = [category("apex", &["ApexComp"])];
    let declared: BTreeSet<&str> = ["ApexComp", "Other"].into();
    assert!(unmatched_explicit_types(&categories, &declared).is_empty());
}

#[test]
fn the_committed_categories_and_overlays_generate_with_checked_tables() {
    let overlays = Path::new(env!("CARGO_MANIFEST_DIR")).join("overlays.toml");
    let dir = tempfile::tempdir().expect("a temporary output crate");
    committed_sources()
        .with_overlays(overlays)
        .with_checked_categories()
        .with_checked_overlays()
        .generate(&OutputCrate::new(dir.path()))
        .unwrap_or_else(|error| panic!("the committed tables are refused: {error}"));
}
