//! Roots and indexes, steps 0 and 1 of "Placement" on `DeclarationSources::generate`.
//!
//! A root (a type no home's walk passes and no other such type refers to) is a home: it lives
//! in its category's module, counts as a category above everything its walk reaches, and
//! makes its category's feature enable the categories of the homes it holds. An index, a type
//! named in `INDEX_TYPES`, lives alone in `cross_category::<name>`, only `all-types` enables its
//! feature, and no type's placement depends on it.

use crate::generated::{fixture, generate, generate_from, package, placement, sources, Generated};
use sf_typegen::declarations::{DeclarationSource, TypeKind};
use sf_typegen::INDEX_TYPES;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Asserts that no feature but `feature` itself and `all-types` enables `feature`, and that `all-types`
/// does.
fn assert_enabled_only_by_all_types(generated: &Generated, feature: &str) {
    for other in generated.generation.features.keys() {
        if other != feature && other != "all-types" {
            assert!(
                !generated.feature_closure(other).contains(feature),
                "{other} enables {feature}"
            );
        }
    }
    assert!(generated.feature_closure("all-types").contains(feature));
}

/// Asserts that `ApiSchemaTypes` is an index alone in its module, behind a feature only `all-types`
/// enables.
fn assert_is_the_index(generated: &Generated) {
    assert!(INDEX_TYPES.contains(&"ApiSchemaTypes"), "{INDEX_TYPES:?}");
    let index = generated.descriptor("ApiSchemaTypes");
    assert_eq!(index.kind, TypeKind::Index);
    assert_eq!(index.module, "cross_category::api_schema_types");
    assert_eq!(index.feature, "api_schema_types");
    assert!(generated
        .generation
        .types
        .iter()
        .filter(|t| t.module == index.module)
        .all(|t| t.rust_name == "ApiSchemaTypes"));
    assert_enabled_only_by_all_types(generated, "api_schema_types");
}

#[test]
fn root_that_reaches_only_its_category_joins_the_category_module() {
    let generated = generate("root_joins_category");
    assert_eq!(generated.module_of("ApexResult"), "metadata::apex");
    assert_eq!(generated.module_of("ApexResultDetail"), "metadata::apex");
    assert!(generated
        .generation
        .modules
        .iter()
        .all(|m| !m.path.starts_with("cross_category::")));
    assert_eq!(
        generated.feature_closure("apex"),
        BTreeSet::from(["apex".to_owned(), "common".to_owned()])
    );
}

#[test]
fn root_that_holds_components_of_other_categories_lives_in_its_categorys_module() {
    let generated = generate("root_holds_other_categories");
    assert_eq!(
        generated.module_of("DeployResult"),
        "metadata::metadata_api"
    );
    assert_eq!(generated.feature_of("DeployResult"), "metadata_api");
}

#[test]
fn root_feature_enables_what_its_fields_hold() {
    let generated = generate("root_holds_other_categories");
    let enabled = generated
        .generation
        .features
        .get("metadata_api")
        .expect("the root's category feature");
    for feature in ["apex", "objects", "common"] {
        assert!(enabled.contains(feature), "{enabled:?}");
    }
}

#[test]
fn types_only_a_root_reaches_are_placed_in_the_roots_module() {
    let generated = generate("root_holds_other_categories");
    assert_eq!(
        generated.module_of("DeployDetail"),
        "metadata::metadata_api"
    );
}

#[test]
fn components_a_root_holds_stay_in_their_categories_and_do_not_enable_the_root() {
    let generated = generate("root_holds_other_categories");
    assert_eq!(generated.module_of("ApexComp"), "metadata::apex");
    assert_eq!(generated.module_of("CustomObjectComp"), "metadata::objects");
    assert!(generated.generation.features.contains_key("metadata_api"));
    for category in ["apex", "objects"] {
        assert!(
            !generated.feature_closure(category).contains("metadata_api"),
            "{category}"
        );
    }
}

#[test]
fn root_that_passes_a_type_another_category_reaches_lives_in_its_category_and_the_type_in_common() {
    let generated = generate("root_passes_reached_type");
    assert_eq!(generated.module_of("ApexRunResult"), "metadata::apex");
    assert_eq!(generated.module_of("ZzPart"), "common");
    assert!(!generated.feature_closure("apex").contains("objects"));
}

#[test]
fn root_and_component_of_two_categories_using_one_enum_leave_it_in_common() {
    let generated = generate("root_and_component_share_enum");
    assert_eq!(
        generated.module_of("DeployResult"),
        "metadata::metadata_api"
    );
    assert_eq!(generated.module_of("ZzCoverage"), "metadata::metadata_api");
    assert_eq!(generated.module_of("ZzProcessType"), "common");
    assert!(!generated.feature_closure("metadata_api").contains("flows"));
    assert!(!generated.feature_closure("flows").contains("metadata_api"));
}

#[test]
fn root_holding_a_component_that_holds_a_component_of_the_roots_category_merges_the_two() {
    let generated = generate("root_merges");
    assert_eq!(generated.module_of("ApexResult"), "metadata::apex");
    let merged = BTreeSet::from(["apex+objects".to_owned()]);
    let features = &generated.generation.features;
    assert_eq!(features.get("apex"), Some(&merged));
    assert_eq!(features.get("objects"), Some(&merged));
    for name in ["ApexResult", "ApexComp", "CustomObjectComp"] {
        assert_eq!(generated.feature_of(name), "apex+objects", "{name}");
    }
}

#[test]
fn root_of_a_cycle_of_unreached_types_is_the_member_with_the_smallest_name() {
    let generated = generate("root_of_a_cycle");
    assert_eq!(generated.module_of("ApexLoopB"), "metadata::apex");
    assert_eq!(generated.module_of("FlowLoopA"), "metadata::apex");
}

#[test]
fn index_lives_alone_in_its_cross_category_module_and_only_full_enables_it() {
    for case in ["api_schema_types", "index_ignored"] {
        assert_is_the_index(&generate(case));
    }
}

#[test]
fn index_feature_enables_every_feature_its_fields_need() {
    let generated = generate("api_schema_types");
    let enabled = generated
        .generation
        .features
        .get("api_schema_types")
        .expect("the index's feature");
    for feature in ["apex", "flows", "objects", "uncategorized", "common"] {
        assert!(enabled.contains(feature), "{enabled:?}");
    }
}

#[test]
fn type_only_an_index_mentions_is_a_root_of_its_category() {
    let generated = generate("api_schema_types");
    assert_eq!(generated.module_of("ZzSchemaOnly"), "uncategorized");
    assert_ne!(generated.descriptor("ZzSchemaOnly").kind, TypeKind::Index);
    assert!(!generated
        .generation
        .uncategorized_components
        .contains(&"ZzSchemaOnly".to_owned()));
}

#[test]
fn index_moves_no_type() {
    let with = generate("index_ignored");
    assert_eq!(with.module_of("ZzPart"), "metadata::apex");
    assert_eq!(with.module_of("ZzLonely"), "uncategorized");
    let without = generate_from(sources([DeclarationSource::listed(
        package("fixture"),
        fixture("index_ignored"),
        ["components.d.ts", "parts.d.ts"].map(PathBuf::from),
    )]));
    let mut placed = placement(&with.generation);
    assert!(placed.remove("ApiSchemaTypes").is_some());
    assert_eq!(placed, placement(&without.generation));
    let index_free = |generated: &Generated| {
        let mut features = generated.generation.features.clone();
        features.remove("api_schema_types");
        if let Some(all_types) = features.get_mut("all-types") {
            all_types.remove("api_schema_types");
        }
        features
    };
    assert_eq!(index_free(&with), index_free(&without));
}

#[test]
fn type_shaped_like_an_index_but_not_listed_is_placed_as_an_ordinary_type() {
    let generated = generate("index_shape_not_listed");
    assert!(!INDEX_TYPES.contains(&"ZzAllTypes"));
    let all = generated.descriptor("ZzAllTypes");
    assert_ne!(all.kind, TypeKind::Index);
    assert_eq!(all.module, "uncategorized");
    assert_eq!(all.feature, "uncategorized");
    assert_eq!(generated.module_of("ZzPart"), "common");
    let enabled = generated
        .generation
        .features
        .get("uncategorized")
        .expect("uncategorized");
    assert!(
        enabled.contains("apex") && enabled.contains("flows"),
        "{enabled:?}"
    );
    assert!(generated
        .generation
        .modules
        .iter()
        .all(|m| !m.path.starts_with("cross_category::")));
}
