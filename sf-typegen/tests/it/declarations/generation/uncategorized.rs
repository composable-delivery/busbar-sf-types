//! [`Generation::uncategorized_components`](sf_typegen::declarations::Generation): the
//! components no category matches, sorted, each still generated behind `uncategorized`.

use crate::generated::generate;

#[test]
fn uncategorized_components_are_exactly_the_components_no_category_matches_sorted() {
    let generated = generate("uncategorized_components");
    assert_eq!(
        generated.generation.uncategorized_components,
        ["ZzGadget", "ZzWidget"]
    );
}

#[test]
fn each_uncategorized_component_is_generated_behind_uncategorized() {
    let generated = generate("uncategorized_components");
    for name in ["ZzGadget", "ZzWidget"] {
        assert_eq!(generated.module_of(name), "uncategorized", "{name}");
        assert_eq!(generated.feature_of(name), "uncategorized", "{name}");
        assert!(generated.implements(name, "MetadataType"), "{name}");
    }
}

#[test]
fn nested_type_only_an_uncategorized_component_uses_is_in_uncategorized_but_not_listed() {
    let generated = generate("uncategorized_components");
    assert_eq!(generated.module_of("ZzPart"), "uncategorized");
    assert!(!generated
        .generation
        .uncategorized_components
        .contains(&"ZzPart".to_owned()));
}

#[test]
fn no_component_is_listed_when_every_component_matches_a_category() {
    assert!(generate("placement_two_categories")
        .generation
        .uncategorized_components
        .is_empty());
}
