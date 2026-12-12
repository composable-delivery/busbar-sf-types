//! `DeclarationSources::with_requirements`, `with_ignored_features` and `with_baseline`: the
//! category a component's scratch org requirement gives it, before any name pattern.
//!
//! The fixture `requirement_categories` declares components whose names match no category
//! (`ZzOne`) and some that match `apex` by name (`ApexPlain`, `ApexNoisy`), so a test that
//! passes shows the requirement, not the pattern, placing the component.

use crate::generated::{fixture_source, generate_error_from, generate_from, sources, Generated};
use sf_typegen::categorizer::{CategorizerError, CategoryMerge, IgnoredFeatures};
use sf_typegen::declarations::{
    CycleExclusion, DeclarationSources, GenerationError, OutputCrate, TypeKind,
};
use sf_typegen::type_requirements::{BaselineTypes, TypeRequirements};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `names` in ascending order, as the files list them.
fn ascending<'n>(names: &[&'n str]) -> Vec<&'n str> {
    names
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The requirements of the types in `entries`: each type with its features and settings.
fn requirements(entries: &[(&str, &[&str], &[&str])]) -> TypeRequirements {
    let types: serde_json::Map<String, serde_json::Value> = entries
        .iter()
        .map(|(name, features, settings)| {
            (
                (*name).to_owned(),
                serde_json::json!({
                    "features": ascending(features),
                    "settings": ascending(settings),
                }),
            )
        })
        .collect();
    let json = serde_json::json!({
        "format": 1,
        "sources": [],
        "types": types,
        "undefined": [],
    });
    TypeRequirements::from_json(&json.to_string()).expect("requirements of the current format")
}

/// A baseline of the given type names and settings type names.
fn baseline(types: &[&str], settings: &[&str]) -> BaselineTypes {
    let json = serde_json::json!({
        "format": 1,
        "sources": [{ "api_version": "68.0", "label": "a baseline" }],
        "types": ascending(types),
        "settings": ascending(settings),
    });
    BaselineTypes::from_json(&json.to_string()).expect("a baseline of the current format")
}

fn ignored(entries: &[(&str, &str)]) -> IgnoredFeatures {
    let text: String = entries
        .iter()
        .map(|(feature, reason)| {
            format!("[[ignored]]\nfeature = \"{feature}\"\nreason = \"{reason}\"\n")
        })
        .collect();
    IgnoredFeatures::from_toml(&text).expect("an ignore file")
}

fn fixture_sources() -> DeclarationSources {
    sources([fixture_source("requirement_categories")])
}

/// The requirements of the fixture's components.
fn fixture_requirements() -> TypeRequirements {
    requirements(&[
        ("ZzOne", &["ZZFIRST"], &[]),
        ("ZzThird", &["ZZFIRST"], &[]),
        ("ZzTwo", &["ZZFIRST", "ZZRARE"], &[]),
        ("ZzTied", &["ZZBETA", "ZZALPHA"], &[]),
        ("ZzFeatureSettings", &["ZZFIRST"], &["zzSettings"]),
        ("ZzSlackThing", &["SLACK"], &[]),
        ("ApexNoisy", &["ZZNOISE"], &[]),
        ("ApexListed", &["ZZFIRST"], &[]),
        ("ZzListedSettings", &["ZZFIRST"], &[]),
        ("ZzUsesPart", &["ZZFIRST"], &[]),
    ])
}

fn fixture_ignored() -> IgnoredFeatures {
    ignored(&[("ZZNOISE", "Names unrelated types.")])
}

/// What an org with no added feature supports: an `apex` component and a settings type, each
/// of which the requirements give a feature.
fn fixture_baseline() -> BaselineTypes {
    baseline(&["ApexListed"], &["ZzListedSettings"])
}

fn gated_sources() -> DeclarationSources {
    fixture_sources()
        .with_requirements(fixture_requirements())
        .with_ignored_features(fixture_ignored())
        .with_baseline(fixture_baseline())
}

fn generate_fixture() -> Generated {
    generate_from(gated_sources())
}

#[test]
fn a_component_with_one_feature_is_in_the_module_and_cargo_feature_of_its_lower_case_name() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ZzOne"), "metadata::zzfirst");
    assert_eq!(generated.feature_of("ZzOne"), "zzfirst");
    assert_eq!(generated.module_of("ZzThird"), "metadata::zzfirst");
}

#[test]
fn a_component_with_two_features_is_in_the_one_that_fewer_types_name() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ZzTwo"), "metadata::zzrare");
    assert_eq!(generated.feature_of("ZzTwo"), "zzrare");
}

#[test]
fn a_component_with_two_features_named_by_as_many_types_is_in_the_one_that_sorts_first() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ZzTied"), "metadata::zzalpha");
    assert_eq!(generated.feature_of("ZzTied"), "zzalpha");
}

#[test]
fn a_settings_type_with_a_feature_is_in_the_module_of_the_feature() {
    let generated = generate_fixture();
    let settings = generated
        .generation
        .types
        .iter()
        .find(|t| t.salesforce_name.as_deref() == Some("ZzFeatureSettings"))
        .expect("the settings type");
    assert_eq!(settings.kind, TypeKind::Settings);
    assert_eq!(settings.module, "metadata::zzfirst");
    assert_eq!(settings.feature, "zzfirst");
}

#[test]
fn a_component_the_baseline_lists_is_categorized_by_its_name_whatever_feature_it_names() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ApexListed"), "metadata::apex");
    assert_eq!(generated.feature_of("ApexListed"), "apex");
}

#[test]
fn a_settings_type_the_baseline_lists_is_categorized_by_its_name_whatever_feature_it_names() {
    let generated = generate_fixture();
    assert_eq!(
        generated.module_of("ZzListedSettings"),
        "settings::org_settings"
    );
    assert_eq!(generated.feature_of("ZzListedSettings"), "settings");
}

#[test]
fn the_report_lists_the_components_the_baseline_returned_to_their_names() {
    let report = generate_fixture().generation.requirements;
    assert!(report.requirements_given && report.baseline_given);
    assert_eq!(report.baseline_listed, ["ApexListed", "ZzListedSettings"]);
    assert_eq!(report.gated_components, 7);
    assert!(report.cycle_exclusions.is_empty());
}

#[test]
fn with_no_baseline_no_component_is_gated_and_the_report_says_so() {
    let generated = generate_from(
        fixture_sources()
            .with_requirements(fixture_requirements())
            .with_ignored_features(fixture_ignored()),
    );
    for name in ["ZzOne", "ZzTwo", "ZzFeatureSettings", "ZzSlackThing"] {
        assert!(
            !generated.module_of(name).starts_with("metadata::zz"),
            "{name} is in {}",
            generated.module_of(name)
        );
    }
    assert_eq!(generated.module_of("ApexNoisy"), "metadata::apex");
    let report = generated.generation.requirements;
    assert!(report.requirements_given);
    assert!(!report.baseline_given);
    assert_eq!(report.gated_components, 0);
    assert!(report.baseline_listed.is_empty());
}

#[test]
fn the_scratch_org_settings_container_has_a_feature_of_its_own_that_enables_what_it_holds() {
    let generated = generate_fixture();
    let container = generated
        .generation
        .types
        .iter()
        .find(|t| t.rust_name == "ScratchOrgSettings")
        .expect("the container");
    assert_eq!(container.module, "settings::scratch_def");
    assert_eq!(container.feature, "scratch-org-settings");
    for key in ["zzFeatureSettings", "zzListedSettings"] {
        assert!(
            container.fields.iter().any(|f| f.wire_name == key),
            "no field {key}"
        );
    }
    let enabled = &generated.generation.features["scratch-org-settings"];
    assert!(enabled.contains("settings"), "{enabled:?}");
    assert!(enabled.contains("zzfirst"), "{enabled:?}");
}

#[test]
fn the_settings_feature_enables_no_requirement_feature() {
    let generated = generate_fixture();
    let enabled = &generated.generation.features["settings"];
    assert!(
        enabled.iter().all(|f| !f.starts_with("zz")),
        "settings enables {enabled:?}"
    );
}

#[test]
fn an_ignored_feature_is_removed_so_the_component_is_categorized_by_its_name() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ApexNoisy"), "metadata::apex");
    assert_eq!(generated.feature_of("ApexNoisy"), "apex");
}

#[test]
fn an_ignored_feature_is_removed_before_the_rarest_feature_of_a_type_is_chosen() {
    let requirements = requirements(&[
        ("ZzOne", &["ZZNOISE", "ZZQUIET"], &[]),
        ("ZzTwo", &["ZZQUIET"], &[]),
    ]);
    let kept = generate_from(
        fixture_sources()
            .with_requirements(requirements.clone())
            .with_baseline(baseline(&[], &[])),
    );
    assert_eq!(kept.module_of("ZzOne"), "metadata::zznoise");
    let ignoring = generate_from(
        fixture_sources()
            .with_requirements(requirements)
            .with_baseline(baseline(&[], &[]))
            .with_ignored_features(ignored(&[("ZZNOISE", "Names unrelated types.")])),
    );
    assert_eq!(ignoring.module_of("ZzOne"), "metadata::zzquiet");
    assert_eq!(ignoring.module_of("ZzTwo"), "metadata::zzquiet");
}

#[test]
fn a_component_with_a_feature_that_is_a_categorys_cargo_feature_joins_that_category() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ZzSlackThing"), "metadata::slack");
    assert_eq!(generated.feature_of("ZzSlackThing"), "slack");
}

#[test]
fn the_report_lists_each_requirement_category_merged_with_a_category() {
    let generated = generate_fixture();
    assert_eq!(
        generated.generation.requirements.merges,
        [CategoryMerge {
            scratch_feature: "SLACK".to_owned(),
            category: "slack".to_owned(),
            types: 1,
        }]
    );
}

#[test]
fn a_component_with_no_requirement_is_categorized_by_its_name_as_before() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ApexPlain"), "metadata::apex");
    assert_eq!(generated.module_of("ZzNothing"), "uncategorized");
    assert_eq!(generated.generation.uncategorized_components, ["ZzNothing"]);
}

#[test]
fn types_only_a_component_with_a_feature_uses_follow_it_into_its_module() {
    let generated = generate_fixture();
    assert_eq!(generated.module_of("ZzPart"), "metadata::zzfirst");
    assert_eq!(generated.module_of("ZzStatus"), "metadata::zzfirst");
}

#[test]
fn the_module_of_a_requirement_category_is_documented_with_the_feature_it_needs() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    gated_sources()
        .generate(&OutputCrate::new(output.path()))
        .expect("generates");
    let text = std::fs::read_to_string(output.path().join("metadata/zzfirst.rs"))
        .expect("the module file");
    assert!(
        text.contains("Components that need the ZZFIRST scratch org feature."),
        "{text}"
    );
}

/// Every file under `root`, by its path relative to `root`, with its text.
fn files_under(root: &Path) -> BTreeMap<PathBuf, String> {
    fn walk(root: &Path, directory: &Path, into: &mut BTreeMap<PathBuf, String>) {
        for entry in std::fs::read_dir(directory).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(root, &path, into);
            } else {
                let relative = path.strip_prefix(root).expect("under the root").to_owned();
                into.insert(relative, std::fs::read_to_string(&path).expect("text"));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

/// Every file `sources` generates, by path relative to the source directory.
fn written(sources: DeclarationSources) -> BTreeMap<PathBuf, String> {
    let output = tempfile::tempdir().expect("a temporary output directory");
    sources
        .generate(&OutputCrate::new(output.path()))
        .expect("generates");
    files_under(output.path())
}

/// `files` without the requirement table, which states the sources and the requirements of the
/// files it was given and so differs whenever they do (`requirement_table.rs` tests it).
fn without_requirement_table(mut files: BTreeMap<PathBuf, String>) -> BTreeMap<PathBuf, String> {
    files.remove(Path::new("requirement_table.rs"));
    files
}

#[test]
fn with_no_requirements_the_output_is_that_of_the_names_alone() {
    let plain = written(fixture_sources());
    let every_feature_ignored = written(
        fixture_sources()
            .with_requirements(requirements(&[("ZzOne", &["ZZNOISE"], &[])]))
            .with_baseline(baseline(&[], &[]))
            .with_ignored_features(ignored(&[("ZZNOISE", "Names unrelated types.")])),
    );
    let empty = written(
        fixture_sources()
            .with_requirements(requirements(&[]))
            .with_baseline(baseline(&[], &[])),
    );
    let no_baseline = written(fixture_sources().with_requirements(fixture_requirements()));
    assert_eq!(plain, no_baseline, "every file, the requirement table too");
    let plain = without_requirement_table(plain);
    assert_eq!(plain, without_requirement_table(every_feature_ignored));
    assert_eq!(plain, without_requirement_table(empty));
    assert!(!plain.contains_key(Path::new("metadata/zzfirst.rs")));
}

#[test]
fn a_feature_that_is_not_a_cargo_feature_and_module_name_is_an_error_naming_it() {
    for feature in ["ZZ-BAD", "9LIVES", "TYPE", "ZZ.BAD"] {
        let error = generate_error_from(
            fixture_sources()
                .with_requirements(requirements(&[("ZzOne", &[feature], &[])]))
                .with_baseline(baseline(&[], &[])),
        );
        match error {
            GenerationError::Categories(CategorizerError::InvalidName {
                feature: named, ..
            }) => {
                assert_eq!(named, feature);
            }
            other => panic!("{feature}: unexpected error {other}"),
        }
    }
}

#[test]
fn a_feature_that_the_generator_reserves_is_an_error_naming_it() {
    let error = generate_error_from(
        fixture_sources()
            .with_requirements(requirements(&[("ZzOne", &["FULL"], &[])]))
            .with_baseline(baseline(&[], &[])),
    );
    assert!(
        matches!(
            error,
            GenerationError::Categories(CategorizerError::ReservedName { ref feature, .. })
                if feature == "FULL"
        ),
        "{error}"
    );
}

#[test]
fn an_ignored_feature_that_the_requirements_do_not_contain_is_an_error_naming_it() {
    let error = generate_error_from(
        fixture_sources()
            .with_requirements(requirements(&[("ZzOne", &["ZZFIRST"], &[])]))
            .with_ignored_features(ignored(&[("ZZMISSING", "Not named by any type.")])),
    );
    assert!(
        matches!(
            error,
            GenerationError::Categories(CategorizerError::UnknownIgnoredFeature { ref feature })
                if feature == "ZZMISSING"
        ),
        "{error}"
    );
}

#[test]
fn an_ignored_feature_without_a_reason_is_an_error_naming_it() {
    let error = generate_error_from(
        fixture_sources()
            .with_requirements(requirements(&[("ZzOne", &["ZZFIRST"], &[])]))
            .with_ignored_features(ignored(&[("ZZFIRST", "  ")])),
    );
    assert!(
        matches!(
            error,
            GenerationError::Categories(CategorizerError::NoReason { ref feature })
                if feature == "ZZFIRST"
        ),
        "{error}"
    );
}

#[test]
fn an_ignore_file_entry_needs_a_reason_and_names_no_other_key() {
    for text in [
        "[[ignored]]\nfeature = \"ZZFIRST\"\n",
        "[[ignored]]\nfeature = \"ZZFIRST\"\nreason = \"x\"\nwhy = \"y\"\n",
        "[[ignore]]\nfeature = \"ZZFIRST\"\nreason = \"x\"\n",
    ] {
        assert!(
            matches!(
                IgnoredFeatures::from_toml(text),
                Err(CategorizerError::IgnoredFile(_))
            ),
            "{text}"
        );
    }
}

#[test]
fn a_feature_ignored_twice_is_an_error_naming_it() {
    let error = generate_error_from(
        fixture_sources()
            .with_requirements(requirements(&[("ZzOne", &["ZZFIRST"], &[])]))
            .with_ignored_features(ignored(&[("ZZFIRST", "One."), ("ZZFIRST", "Two.")])),
    );
    assert!(
        matches!(
            error,
            GenerationError::Categories(CategorizerError::IgnoredTwice { ref feature })
                if feature == "ZZFIRST"
        ),
        "{error}"
    );
}

fn cycle_sources() -> DeclarationSources {
    sources([fixture_source("requirement_cycle")])
        .with_requirements(requirements(&[
            ("ApexGated", &["ZZGATED"], &[]),
            ("ZzFree", &["ZZFREE"], &[]),
            ("ZzFreeToo", &["ZZFREE"], &[]),
        ]))
        .with_baseline(baseline(&[], &[]))
}

#[test]
fn an_assignment_that_would_make_two_features_depend_on_each_other_is_not_made() {
    let generated = generate_from(cycle_sources());
    assert_eq!(generated.module_of("ApexGated"), "metadata::apex");
    assert_eq!(generated.feature_of("ApexGated"), "apex");
    assert!(generated
        .generation
        .features
        .keys()
        .all(|feature| !feature.contains('+')));
    assert!(!generated.generation.features.contains_key("zzgated"));
}

#[test]
fn the_report_lists_a_component_the_cycle_rule_excluded_with_the_two_features() {
    let report = generate_from(cycle_sources()).generation.requirements;
    assert_eq!(
        report.cycle_exclusions,
        [CycleExclusion {
            component: "ApexGated".to_owned(),
            feature: "zzgated".to_owned(),
            other_feature: "apex".to_owned(),
        }]
    );
}

#[test]
fn a_component_that_makes_no_cycle_keeps_its_requirement_category() {
    let generated = generate_from(cycle_sources());
    assert_eq!(generated.module_of("ZzFree"), "metadata::zzfree");
    assert_eq!(generated.module_of("ZzFreeToo"), "metadata::zzfree");
    assert_eq!(generated.generation.requirements.gated_components, 2);
}
