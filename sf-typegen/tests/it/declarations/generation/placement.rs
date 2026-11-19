//! Placement by use, one test per clause of "Placement" on `DeclarationSources::generate`.
//!
//! The nested types and enums in these fixtures are named for a category they are not used
//! by (`FlowPart` used by `apex`), so a test that passes shows placement by use, not by name.

use crate::generated::{
    every_fixture, fixture, generate, generate_from, has_cycle, module_graph, package, placement,
    sources, Generated, Reach,
};
use sf_typegen::declarations::{DeclarationSource, FieldTarget, Generation, TypeKind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[test]
fn nested_type_and_enum_reached_from_one_category_live_in_its_module() {
    let generated = generate("placement_one_category");
    assert_eq!(generated.module_of("FlowPart"), "metadata::apex");
    assert_eq!(generated.module_of("FlowStatus"), "metadata::apex");
    assert_eq!(generated.feature_of("FlowPart"), "apex");
}

#[test]
fn nested_type_and_enum_reached_from_two_categories_live_in_common() {
    let generated = generate("placement_two_categories");
    assert_eq!(generated.module_of("FlowPart"), "common");
    assert_eq!(generated.module_of("FlowStatus"), "common");
    assert_eq!(generated.feature_of("FlowPart"), "common");
}

#[test]
fn nested_type_reached_from_one_of_two_categories_stays_in_that_categorys_module() {
    let generated = generate("placement_two_categories");
    assert_eq!(generated.module_of("ApexOnly"), "metadata::apex");
}

#[test]
fn component_lives_in_its_categorys_module() {
    let generated = generate("placement_two_categories");
    assert_eq!(generated.module_of("ApexComp"), "metadata::apex");
    assert_eq!(generated.module_of("CustomObjectComp"), "metadata::objects");
}

#[test]
fn type_reached_through_a_chain_of_nested_types_takes_the_reach_of_the_components_on_top() {
    let generated = generate("placement_chain");
    assert_eq!(generated.module_of("ZzOuter"), "metadata::apex");
    assert_eq!(generated.module_of("ZzMiddle"), "common");
    assert_eq!(generated.module_of("ZzInner"), "common");
}

#[test]
fn reach_stops_at_a_component_of_another_category() {
    let generated = generate("placement_stops_at_component");
    assert_eq!(generated.module_of("FlowComp"), "metadata::flows");
    assert_eq!(generated.module_of("ZzFlowInner"), "metadata::flows");
}

#[test]
fn feature_of_a_component_holding_another_categorys_component_enables_it() {
    let generated = generate("placement_stops_at_component");
    let apex = generated.generation.features.get("apex").expect("apex");
    assert!(apex.contains("flows"), "{apex:?}");
    assert!(!generated.feature_closure("flows").contains("apex"));
}

#[test]
fn base_reached_by_one_category_lives_in_its_module_and_by_two_in_common() {
    let generated = generate("bases_by_reach");
    assert_eq!(generated.module_of("ObjectsOnlyBits"), "metadata::objects");
    assert_eq!(generated.module_of("SharedBits"), "common");
    assert_eq!(generated.module_of("Metadata"), "common");
}

#[test]
fn metadata_reached_only_from_one_category_lives_in_its_module() {
    let generated = generate("placement_one_category");
    assert_eq!(generated.module_of("Metadata"), "metadata::apex");
}

#[test]
fn placement_does_not_depend_on_file_names_file_order_or_declaration_order() {
    let original = generate("placement_two_categories").generation;
    let shuffled = generate("placement_two_categories_shuffled").generation;
    assert_eq!(placement(&original), placement(&shuffled));
    assert_eq!(original.features, shuffled.features);
}

#[test]
fn placement_does_not_depend_on_the_order_sources_are_given() {
    let base = || {
        DeclarationSource::all_under_root(
            package("@fixture/base"),
            fixture("placement_packages/base"),
        )
        .with_export("metadata", "metadata.d.ts")
        .with_export("parts", "parts.d.ts")
    };
    let components = || {
        DeclarationSource::all_under_root(
            package("@fixture/components"),
            fixture("placement_packages/components"),
        )
    };
    let forward = generate_from(sources([base(), components()])).generation;
    let backward = generate_from(sources([components(), base()])).generation;
    assert_eq!(placement(&forward), placement(&backward));
    assert_eq!(forward.features, backward.features);
    assert_eq!(
        placement(&forward),
        placement(&generate("placement_two_categories").generation)
    );
}

#[test]
fn module_graph_has_a_cycle_only_where_homes_of_different_categories_reach_each_other() {
    let fixtures = every_fixture();
    assert!(
        fixtures.len() > 40,
        "only {} fixtures generate",
        fixtures.len()
    );
    for (case, generated) in &fixtures {
        let generation = &generated.generation;
        let homes = Reach::of(generation).home_reach_graph();
        assert_eq!(
            has_cycle(&module_graph(generation)),
            has_cycle(&homes),
            "fixture {case}: module graph {:?}, home reach {homes:?}",
            module_graph(generation),
        );
    }
}

#[test]
fn cross_category_holds_exactly_the_indexes_and_the_types_whose_below_spans_categories_none_above_in_any_fixture(
) {
    for (case, generated) in every_fixture() {
        let generation = &generated.generation;
        let reach = Reach::of(generation);
        for t in generation
            .types
            .iter()
            .filter(|t| t.kind == TypeKind::Index)
        {
            assert!(
                t.module.starts_with("cross_category::"),
                "fixture {case}: index {} in {}",
                t.rust_name,
                t.module
            );
        }
        for (path, t) in reach.non_homes() {
            let below = reach.below(path);
            let spans = below.len() > 1 && reach.above(path).is_disjoint(&below);
            assert_eq!(
                t.module.starts_with("cross_category::"),
                spans,
                "fixture {case}: {path}, above {:?}, below {below:?}",
                reach.above(path)
            );
        }
        for home in reach.homes() {
            assert!(
                !home.starts_with("cross_category::"),
                "fixture {case}: the home {home} is in a cross-category module"
            );
        }
    }
}

/// Asserts the invariant of `common`: every field target and base of a type gated on
/// `common` is gated on `common`, and `common` enables nothing.
fn assert_common_holds_only_common(case: &str, generation: &Generation) {
    let feature_of: BTreeMap<String, &str> = generation
        .types
        .iter()
        .map(|t| (format!("{}::{}", t.module, t.rust_name), t.feature.as_str()))
        .collect();
    for t in generation.types.iter().filter(|t| t.feature == "common") {
        let targets = t
            .bases
            .iter()
            .chain(t.fields.iter().filter_map(|f| match &f.target {
                FieldTarget::Type(target) => Some(target),
                _ => None,
            }));
        for target in targets {
            assert_eq!(
                feature_of.get(&target.to_string()).copied(),
                Some("common"),
                "fixture {case}: {}::{} in common names {target}",
                t.module,
                t.rust_name
            );
        }
    }
    if let Some(enabled) = generation.features.get("common") {
        assert!(
            enabled.is_empty(),
            "fixture {case}: common enables {enabled:?}"
        );
    }
}

#[test]
fn no_type_in_common_holds_a_type_of_another_feature_in_any_fixture() {
    for (case, generated) in every_fixture() {
        assert_common_holds_only_common(&case, &generated.generation);
    }
}

#[test]
fn nested_type_two_categories_use_that_holds_a_component_lives_in_that_components_category() {
    let generated = generate("common_holds_component");
    assert_common_holds_only_common("common_holds_component", &generated.generation);
    assert_eq!(generated.module_of("ZzHolder"), "metadata::apex");
    assert!(generated.feature_closure("objects").contains("apex"));
    assert!(!has_cycle(&module_graph(&generated.generation)));
}

#[test]
fn below_shared_with_above_places_the_type_in_the_shared_category() {
    let generated = generate("below_shared_with_above");
    assert_eq!(generated.module_of("ZzBoth"), "metadata::apex");
    assert!(generated.feature_closure("apex").contains("flows"));
    assert!(!generated.feature_closure("flows").contains("apex"));
}

#[test]
fn below_one_category_not_above_places_the_type_in_the_category_below() {
    let generated = generate("below_one_category");
    assert_eq!(generated.module_of("ZzHolder"), "metadata::apex");
    assert!(generated.feature_closure("objects").contains("apex"));
    assert!(!generated.feature_closure("apex").contains("objects"));
}

#[test]
fn below_several_categories_none_above_gives_the_type_a_cross_category_module() {
    let generated = generate("below_several_categories");
    assert_eq!(generated.module_of("ZzBoth"), "cross_category::zz_both");
    assert_eq!(generated.feature_of("ZzBoth"), "zz_both");
    let enabled = generated
        .generation
        .features
        .get("zz_both")
        .expect("zz_both");
    assert_eq!(
        enabled,
        &BTreeSet::from(["apex".to_owned(), "common".to_owned(), "flows".to_owned()])
    );
    assert!(generated.feature_closure("objects").contains("zz_both"));
    for category in ["apex", "flows"] {
        assert!(
            !generated.feature_closure(category).contains("zz_both"),
            "{category}"
        );
    }
}

#[test]
fn nothing_below_and_referrers_in_one_module_places_the_type_there() {
    let generated = generate("nothing_below_one_referrer_module");
    assert_eq!(generated.module_of("ZzOuter"), "metadata::apex");
    assert_eq!(generated.module_of("ZzLeaf"), "metadata::apex");
}

#[test]
fn nothing_below_and_a_referrer_in_common_places_the_type_in_common() {
    let generated = generate("nothing_below_common_referrer");
    assert_eq!(generated.module_of("ZzShared"), "common");
    assert_eq!(generated.module_of("ZzLeaf"), "common");
}

#[test]
fn nothing_below_and_referrers_a_root_and_a_component_of_two_categories_places_the_type_in_common()
{
    let generated = generate("nothing_below_root_and_component_referrers");
    assert_eq!(
        generated.module_of("DeployResult"),
        "metadata::metadata_api"
    );
    assert_eq!(generated.module_of("ZzLeaf"), "common");
}

/// The `pq_cycle` fixture with its shared files and the listed users.
fn generate_pq(users: &[&str]) -> Generated {
    let files = ["metadata.d.ts", "components.d.ts", "pq.d.ts"]
        .iter()
        .chain(users)
        .map(PathBuf::from);
    generate_from(sources([DeclarationSource::listed(
        package("fixture"),
        fixture("pq_cycle"),
        files,
    )]))
}

#[test]
fn nested_cycle_holding_apex_and_flows_components_used_by_objects_gets_one_cross_category_module() {
    let generated = generate_pq(&["objects_user.d.ts"]);
    for name in ["ZzP", "ZzQ"] {
        assert_eq!(generated.module_of(name), "cross_category::zz_p", "{name}");
    }
    let enabled = generated.generation.features.get("zz_p").expect("zz_p");
    assert!(
        enabled.contains("apex") && enabled.contains("flows"),
        "{enabled:?}"
    );
    assert!(generated.feature_closure("objects").contains("zz_p"));
}

#[test]
fn nested_cycle_holding_apex_and_flows_components_used_by_apex_lives_in_apex() {
    let generated = generate_pq(&["apex_user.d.ts"]);
    for name in ["ZzP", "ZzQ"] {
        assert_eq!(generated.module_of(name), "metadata::apex", "{name}");
    }
    assert!(generated.feature_closure("apex").contains("flows"));
    assert!(!generated.feature_closure("flows").contains("apex"));
    assert!(generated
        .generation
        .features
        .keys()
        .all(|f| !f.contains('+')));
}

#[test]
fn nested_cycle_holding_apex_and_flows_components_used_by_both_merges_apex_and_flows() {
    let generated = generate_pq(&["apex_user.d.ts", "flow_user.d.ts"]);
    for name in ["ZzP", "ZzQ"] {
        assert_eq!(generated.module_of(name), "metadata::apex", "{name}");
    }
    let features = &generated.generation.features;
    assert_eq!(
        features.get("apex"),
        Some(&BTreeSet::from(["apex+flows".to_owned()]))
    );
    assert_eq!(
        features.get("flows"),
        Some(&BTreeSet::from(["apex+flows".to_owned()]))
    );
}
