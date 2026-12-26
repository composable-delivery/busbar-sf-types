//! A field names its TypeScript type's Rust type, wherever that type is declared.
//!
//! The types are placed by use: `FlowThing` and `FlowKind`, declared in `flows.d.ts`, are used
//! only by the `objects` component `CustomObjectHolder`, so they live in `metadata::objects`;
//! in `cross_file_shared` a `flows` component uses them too, so they live in `common`.

use crate::generated::{generate, list, map, opt, string, ty, Generated, Shape};
use std::collections::{BTreeMap, BTreeSet};

const FLOW_THING: &str = "crate::metadata::objects::FlowThing";
const FLOW_KIND: &str = "crate::metadata::objects::FlowKind";
const FLOW_ALIAS: &str = "crate::metadata::objects::FlowAlias";

/// Asserts that the `{stem}_thing`, `{stem}_kind` and `{stem}_alias` fields of
/// `CustomObjectHolder` are `wrap` of the struct, the enum, and the alias's own struct, each
/// generated from its declaration in `flows.d.ts`.
fn assert_resolved_across_files(stem: &str, wrap: fn(Shape) -> Shape) {
    let generated = generate("cross_file_references");
    assert_eq!(generated.path_of("FlowThing"), FLOW_THING);
    assert_eq!(generated.path_of("FlowKind"), FLOW_KIND);
    assert_eq!(generated.path_of("FlowAlias"), FLOW_ALIAS);
    assert_eq!(generated.field_names_at(FLOW_THING), ["label"]);
    for (kind, target) in [
        ("thing", FLOW_THING),
        ("kind", FLOW_KIND),
        ("alias", FLOW_ALIAS),
    ] {
        let field = format!("{stem}_{kind}");
        assert_eq!(
            generated.shape("CustomObjectHolder", &field),
            wrap(ty(target)),
            "field {field}"
        );
    }
}

#[test]
fn types_from_another_file_resolve_as_plain_fields() {
    assert_resolved_across_files("plain", |s| s);
}

#[test]
fn types_from_another_file_resolve_as_list_fields() {
    assert_resolved_across_files("list", list);
}

#[test]
fn types_from_another_file_resolve_as_optional_fields() {
    assert_resolved_across_files("optional", opt);
}

#[test]
fn types_from_another_file_resolve_as_optional_list_fields() {
    assert_resolved_across_files("optional_list", |s| opt(list(s)));
}

#[test]
fn types_from_another_file_resolve_as_record_maps() {
    assert_resolved_across_files("record", map);
}

#[test]
fn types_from_another_file_resolve_as_index_signature_maps() {
    assert_resolved_across_files("index", map);
}

#[test]
fn types_from_another_file_in_a_union_with_null_resolve_as_optional_fields() {
    assert_resolved_across_files("nullable", opt);
}

#[test]
fn types_from_another_file_in_an_optional_union_with_undefined_resolve_as_optional_fields() {
    assert_resolved_across_files("undefined", opt);
}

#[test]
fn alias_of_an_object_type_from_another_file_is_its_own_type_based_on_its_target() {
    let generated = generate("cross_file_references");
    let alias = generated.descriptor("FlowAlias");
    let bases: Vec<&str> = alias.bases.iter().map(|b| b.rust_name.as_str()).collect();
    assert_eq!(bases, ["FlowThing"]);
    assert_eq!(generated.field_names_at(FLOW_ALIAS), ["label"]);
}

#[test]
fn alias_of_an_enum_or_a_primitive_from_another_file_resolves_to_its_target() {
    let generated = generate("cross_file_references");
    assert_eq!(
        generated.shape("CustomObjectHolder", "kind_alias"),
        ty(FLOW_KIND)
    );
    assert_eq!(generated.shape("CustomObjectHolder", "id"), string());
    for name in ["FlowKindAlias", "FlowId"] {
        assert!(
            generated
                .generation
                .types
                .iter()
                .all(|t| t.salesforce_name.as_deref() != Some(name)),
            "{name} generated a type"
        );
    }
}

#[test]
fn cross_file_references_are_not_reported() {
    let generated = generate("cross_file_references");
    assert_eq!(generated.generation.unresolved, []);
}

#[test]
fn type_from_the_same_file_resolves() {
    let generated = generate("same_file_reference");
    assert_eq!(
        generated.shape("FlowHolder", "thing"),
        ty(&generated.path_of("FlowThing"))
    );
    assert_eq!(
        generated.module_of("FlowThing"),
        generated.module_of("FlowHolder")
    );
}

/// A shape with every `Box` removed.
fn unboxed(shape: Shape) -> Shape {
    match shape {
        Shape::Boxed(i) => unboxed(*i),
        Shape::Option(i) => opt(unboxed(*i)),
        Shape::Vec(i) => list(unboxed(*i)),
        Shape::Map(i) => map(unboxed(*i)),
        other => other,
    }
}

/// The types a field holds by value: through `Option`, and through `Box` only if `through_box`.
fn held_by_value(shape: &Shape, through_box: bool) -> Vec<String> {
    match shape {
        Shape::Type(path) => vec![path.clone()],
        Shape::Option(i) => held_by_value(i, through_box),
        Shape::Boxed(i) if through_box => held_by_value(i, through_box),
        _ => Vec::new(),
    }
}

/// Whether the by-value containment graph (struct -> types its fields hold by value) has a
/// cycle; the one field `(struct path, field)` in `unbox`, if any, counts its `Box` as by value.
fn has_by_value_cycle(generated: &Generated, unbox: Option<(&str, &str)>) -> bool {
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (module, owner, field, shape) in generated.all_fields() {
        let path = format!("{module}::{owner}");
        let through_box = unbox == Some((path.as_str(), field.as_str()));
        edges
            .entry(path)
            .or_default()
            .extend(held_by_value(&shape, through_box));
    }
    fn visit(
        node: &str,
        edges: &BTreeMap<String, Vec<String>>,
        stack: &mut Vec<String>,
        done: &mut BTreeSet<String>,
    ) -> bool {
        if stack.iter().any(|n| n == node) {
            return true;
        }
        if !done.insert(node.to_owned()) {
            return false;
        }
        stack.push(node.to_owned());
        let cyclic = edges
            .get(node)
            .is_some_and(|next| next.iter().any(|n| visit(n, edges, stack, done)));
        stack.pop();
        cyclic
    }
    let mut done = BTreeSet::new();
    edges
        .keys()
        .any(|node| visit(node, &edges, &mut Vec::new(), &mut done))
}

#[test]
fn cyclic_references_between_files_resolve_to_their_types() {
    let generated = generate("cyclic_references");
    let apex_cycle = generated.path_of("ApexCycle");
    let flow_cycle = generated.path_of("FlowCycle");
    assert_eq!(
        unboxed(generated.shape("FlowCycle", "apex")),
        ty(&apex_cycle)
    );
    assert_eq!(
        unboxed(generated.shape("ApexCycle", "flow")),
        opt(ty(&flow_cycle))
    );
    assert_eq!(
        unboxed(generated.shape("ApexCycle", "flows")),
        list(ty(&flow_cycle))
    );
}

#[test]
fn type_used_by_components_of_two_categories_resolves_to_its_path_in_common() {
    let generated = generate("cross_file_shared");
    assert_eq!(
        generated.shape("CustomObjectHolder", "thing"),
        ty("crate::common::FlowThing")
    );
    assert_eq!(
        generated.shape("FlowHolder", "kind"),
        opt(ty("crate::common::FlowKind"))
    );
}

#[test]
fn cyclic_references_between_components_resolve_to_their_types() {
    let generated = generate("component_cycle");
    assert_eq!(
        unboxed(generated.shape("ApexComp", "flow")),
        opt(ty("crate::metadata::flows::FlowComp"))
    );
    assert_eq!(
        unboxed(generated.shape("FlowComp", "apex")),
        opt(ty("crate::metadata::apex::ApexComp"))
    );
}

#[test]
fn cyclic_references_between_files_generate_types_of_finite_size() {
    let generated = generate("cyclic_references");
    assert!(
        !has_by_value_cycle(&generated, None),
        "a struct holds itself by value through {:?}",
        generated.all_fields()
    );
}

#[test]
fn box_appears_only_on_a_field_whose_unboxing_reintroduces_a_cycle() {
    let generated = generate("cyclic_references");
    for (module, owner, field, shape) in generated.all_fields() {
        if unboxed(shape.clone()) != shape {
            let path = format!("{module}::{owner}");
            assert!(
                has_by_value_cycle(&generated, Some((&path, &field))),
                "{owner}.{field} is boxed but no cycle needs it: {shape:?}"
            );
        }
    }
}

#[test]
fn extract_of_a_declared_enum_is_an_enum_of_the_named_values_in_the_order_of_the_source() {
    let generated = generate("extract_aliases");
    let path = generated.path_of("SettableKind");
    assert_eq!(generated.shape("Holder", "settable"), opt(ty(&path)));
    assert_eq!(
        generated.enum_variants("SettableKind"),
        [("Second".to_owned(), None), ("Third".to_owned(), None)]
    );
}
