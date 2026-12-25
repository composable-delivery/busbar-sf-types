//! [`Generation::features`]: the Cargo `[features]` table, by the rules stated on it.
//!
//! Placement is by use, so a feature refers to another only where a component holds a
//! component, or a type holds a base, of another module; the fixtures declare components
//! (types whose base chain reaches `Metadata`) for that reason.

use crate::generated::{generate, generate_error, Generated, Shape};
use sf_typegen::declarations::{Generation, GenerationError, MAX_MERGED_FEATURE_NAME_LEN};
use std::collections::BTreeSet;

/// The fixtures the table-wide rules are checked on.
const CASES: &[&str] = &[
    "feature_dependencies",
    "bases_by_reach",
    "component_cycle",
    "three_component_cycle",
    "placement_two_categories",
    "placement_stops_at_component",
    "root_holds_other_categories",
    "api_schema_types",
    "uncategorized_module",
    "uncategorized_components",
    "metadata_bases",
];

/// The features the table lists for `feature`, which must be an entry.
fn enables<'g>(generation: &'g Generation, feature: &str) -> &'g BTreeSet<String> {
    generation
        .features
        .get(feature)
        .unwrap_or_else(|| panic!("no feature {feature} in {:?}", generation.features))
}

/// The set of `names`.
fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

/// Every generated type a shape names, under any wrapper.
fn named_types(shape: &Shape) -> Vec<String> {
    match shape {
        Shape::Type(path) => vec![path.clone()],
        Shape::Option(i) | Shape::Vec(i) | Shape::Map(i) | Shape::Boxed(i) => named_types(i),
        _ => Vec::new(),
    }
}

/// The number of fields that name a type in another module; asserts that each one's feature
/// enables the other module's feature.
fn assert_cross_module_fields_enable_their_targets(generated: &Generated) -> usize {
    let mut cross_module = 0;
    for (module, owner, field, shape) in generated.all_fields() {
        for target in named_types(&shape) {
            let target_module = target.rsplit_once("::").expect("a path").0;
            if target_module == module {
                continue;
            }
            cross_module += 1;
            let owner_feature = generated.feature_of_module(&module);
            let target_feature = generated.feature_of_module(target_module);
            assert!(
                generated.feature_closure(&owner_feature).contains(&target_feature),
                "{owner}.{field} names {target}, but feature {owner_feature} does not enable {target_feature}"
            );
        }
    }
    cross_module
}

#[test]
fn every_module_has_an_entry_for_its_feature() {
    for case in CASES {
        let generated = generate(case);
        assert!(!generated.generation.modules.is_empty(), "fixture {case}");
        for module in &generated.generation.modules {
            assert!(
                generated.generation.features.contains_key(&module.feature),
                "fixture {case}: module {} has feature {}, which is not in {:?}",
                module.path,
                module.feature,
                generated.generation.features
            );
        }
    }
}

#[test]
fn uncategorized_module_has_the_feature_uncategorized() {
    let generated = generate("uncategorized_module");
    assert_eq!(
        generated.feature_of_module("crate::uncategorized"),
        "uncategorized"
    );
    assert!(enables(&generated.generation, "all-types").contains("uncategorized"));
}

#[test]
fn component_holding_another_categorys_component_enables_its_feature() {
    let generated = generate("feature_dependencies");
    assert!(enables(&generated.generation, "objects").contains("flows"));
    assert!(enables(&generated.generation, "flows").contains("apex"));
}

#[test]
fn every_feature_enables_the_feature_of_each_type_its_modules_name() {
    let generated = generate("feature_dependencies");
    assert_eq!(
        assert_cross_module_fields_enable_their_targets(&generated),
        2,
        "the fixture has two component-to-component references across categories"
    );
}

#[test]
fn every_cross_module_field_is_enabled_in_every_fixture() {
    for case in CASES {
        assert_cross_module_fields_enable_their_targets(&generate(case));
    }
}

#[test]
fn module_feature_does_not_enable_modules_it_does_not_reference() {
    let generated = generate("feature_dependencies");
    assert_eq!(generated.feature_closure("apex"), set(&["apex", "common"]));
}

#[test]
fn base_in_another_category_makes_the_feature_enable_the_bases_feature() {
    let generated = generate("bases_by_reach");
    let child = generated.descriptor("CustomObjectChild");
    for base in &child.bases {
        let base_feature = &generated.descriptor(&base.rust_name).feature;
        assert!(
            generated
                .feature_closure(&child.feature)
                .contains(base_feature),
            "{} does not enable {base_feature} for its base {base}",
            child.feature
        );
    }
}

#[test]
fn base_shared_by_two_categories_makes_neither_category_enable_the_other() {
    let generated = generate("bases_by_reach");
    assert!(!generated.feature_closure("objects").contains("flows"));
    assert!(!generated.feature_closure("flows").contains("objects"));
}

#[test]
fn every_module_feature_but_common_enables_common() {
    for case in CASES {
        let generated = generate(case);
        let module_features: BTreeSet<&str> = generated
            .generation
            .modules
            .iter()
            .map(|m| m.feature.as_str())
            .collect();
        for (feature, enabled) in &generated.generation.features {
            if feature != "common" && module_features.contains(feature.as_str()) {
                assert!(
                    enabled.contains("common"),
                    "fixture {case}: {feature} enables {enabled:?}"
                );
            }
        }
    }
}

#[test]
fn no_feature_enables_itself() {
    for case in CASES {
        let generated = generate(case);
        for (feature, enabled) in &generated.generation.features {
            assert!(!enabled.contains(feature), "fixture {case}: {feature}");
        }
    }
}

#[test]
fn nothing_merges_when_no_two_components_of_different_categories_hold_each_other() {
    for case in [
        "feature_dependencies",
        "bases_by_reach",
        "placement_two_categories",
    ] {
        let generated = generate(case);
        assert!(
            generated
                .generation
                .features
                .keys()
                .all(|f| !f.contains('+')),
            "fixture {case}: {:?}",
            generated.generation.features
        );
    }
}

#[test]
fn two_components_holding_each_other_merge_into_one_feature_named_by_their_sorted_categories() {
    let generated = generate("component_cycle");
    let features = &generated.generation.features;
    assert_eq!(
        enables(&generated.generation, "apex+flows"),
        &set(&["common"])
    );
    assert_eq!(features.get("apex"), Some(&set(&["apex+flows"])));
    assert_eq!(features.get("flows"), Some(&set(&["apex+flows"])));
}

#[test]
fn two_component_cycle_gates_both_modules_on_the_merged_feature() {
    let generated = generate("component_cycle");
    for module in ["crate::metadata::apex", "crate::metadata::flows"] {
        assert_eq!(
            generated.feature_of_module(module),
            "apex+flows",
            "{module}"
        );
    }
    assert_eq!(
        assert_cross_module_fields_enable_their_targets(&generated),
        2
    );
}

#[test]
fn three_components_in_a_cycle_merge_into_one_feature_named_by_their_sorted_categories() {
    let generated = generate("three_component_cycle");
    let features = &generated.generation.features;
    assert_eq!(
        enables(&generated.generation, "apex+flows+objects"),
        &set(&["common"])
    );
    for alias in ["apex", "flows", "objects"] {
        assert_eq!(
            features.get(alias),
            Some(&set(&["apex+flows+objects"])),
            "{alias}"
        );
    }
    for module in [
        "crate::metadata::apex",
        "crate::metadata::flows",
        "crate::metadata::objects",
    ] {
        assert_eq!(generated.feature_of_module(module), "apex+flows+objects");
    }
}

#[test]
fn all_types_enables_every_module_feature_after_merging_and_no_capability() {
    for case in ["component_cycle", "api_schema_types"] {
        let generated = generate(case);
        let wanted: BTreeSet<String> = generated
            .generation
            .modules
            .iter()
            .map(|m| m.feature.clone())
            .collect();
        for feature in ["api-versions", "scratch-org-requirements"] {
            assert!(!wanted.contains(feature), "{case}: no module has {feature}");
        }
        assert_eq!(
            enables(&generated.generation, "all-types"),
            &wanted,
            "{case}"
        );
        assert!(
            !generated.generation.features.contains_key("full"),
            "{case}: `full` is hand-written"
        );
        for feature in ["api-versions", "scratch-org-requirements"] {
            assert!(
                enables(&generated.generation, feature).is_empty(),
                "{case}: {feature}"
            );
        }
    }
}

#[test]
fn the_features_of_the_other_tables_enable_nothing_and_all_types_does_not_enable_them() {
    for case in ["component_cycle", "api_schema_types"] {
        let generated = generate(case);
        for feature in ["declaration-sources", "documentation-links"] {
            assert!(
                enables(&generated.generation, feature).is_empty(),
                "{case}: {feature}"
            );
            assert!(
                !enables(&generated.generation, "all-types").contains(feature),
                "{case}: {feature}"
            );
        }
    }
}

#[test]
fn merged_feature_name_over_the_limit_is_a_merged_feature_name_too_long_error() {
    let members = [
        "digitalexperience",
        "mobilesecurity",
        "servicecatalog",
        "transactionsecurity",
    ];
    let expected_name = members.join("+");
    assert!(expected_name.len() > MAX_MERGED_FEATURE_NAME_LEN);
    let error = generate_error("long_merged_name");
    let GenerationError::MergedFeatureNameTooLong { name, members: got } = error else {
        panic!("expected a merged feature name too long error, got {error}");
    };
    assert_eq!(name, expected_name);
    assert_eq!(got, members);
}
