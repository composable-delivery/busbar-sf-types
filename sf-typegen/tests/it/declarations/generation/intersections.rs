//! An intersection `Base & { own }` generates one struct holding the base's members and its own.
//!
//! Order: the members of each operand in operand order, each operand's in declaration order, so
//! base members come first, as XSD type extension orders the elements of a Metadata API type.
//! A member that several operands declare appears once, at its first position; by TypeScript's
//! rule for intersections its type is the intersection of the declared types, so it is optional
//! only when every operand declares it optional.

use crate::generated::{generate, generate_error, is_none, opt, reads_self_field, string};
use sf_typegen::declarations::{GenerationError, TypeKind};

#[test]
fn intersection_with_one_named_base_has_the_base_members_then_its_own() {
    let generated = generate("intersections");
    assert_eq!(
        generated.field_names("FlowOneBase"),
        ["label", "note", "own"]
    );
}

#[test]
fn intersection_with_two_named_bases_has_both_bases_members_in_operand_order() {
    let generated = generate("intersections");
    assert_eq!(
        generated.field_names("FlowTwoBases"),
        ["label", "note", "extra", "own"]
    );
}

#[test]
fn intersection_whose_base_is_an_intersection_has_the_whole_chain_of_members() {
    let generated = generate("intersections");
    assert_eq!(
        generated.field_names("FlowNested"),
        ["label", "note", "middle", "own"]
    );
}

#[test]
fn intersection_with_a_base_from_another_file_has_that_bases_members() {
    let generated = generate("intersections");
    assert_eq!(generated.field_names("FlowRemote"), ["remote", "own"]);
}

#[test]
fn member_declared_by_the_base_and_the_own_part_appears_once_at_the_base_position() {
    let generated = generate("intersections");
    assert_eq!(
        generated.field_names("FlowOverride"),
        ["label", "note", "own"]
    );
}

#[test]
fn member_required_by_the_own_part_is_required_though_the_base_declares_it_optional() {
    let generated = generate("intersections");
    assert_eq!(generated.shape("FlowOverride", "note"), string());
}

#[test]
fn intersection_with_an_undeclared_base_is_an_unresolved_base_error() {
    let error = generate_error("unresolved_base");
    assert!(
        matches!(
            &error,
            GenerationError::UnresolvedBase { owner, base } if owner == "FlowOrphan" && base == "FlowMissing"
        ),
        "got {error}"
    );
}

#[test]
fn type_whose_base_chain_reaches_metadata_has_an_optional_full_name() {
    let generated = generate("metadata_bases");
    assert_eq!(generated.shape("ApexWidget", "full_name"), opt(string()));
}

#[test]
fn api_name_of_a_type_whose_base_chain_reaches_metadata_returns_its_full_name() {
    let generated = generate("metadata_bases");
    let body = generated.api_name_body("ApexWidget");
    assert!(
        reads_self_field(body, "full_name") && !is_none(body),
        "{body:?}"
    );
}

#[test]
fn type_whose_base_chain_reaches_metadata_with_content_has_full_name_and_content() {
    let generated = generate("metadata_bases");
    assert_eq!(
        generated.field_names("ApexScript"),
        ["full_name", "content", "status"]
    );
}

#[test]
fn api_name_of_a_type_reaching_metadata_through_metadata_with_content_returns_its_full_name() {
    let generated = generate("metadata_bases");
    let body = generated.api_name_body("ApexScript");
    assert!(
        reads_self_field(body, "full_name") && !is_none(body),
        "{body:?}"
    );
}

#[test]
fn type_with_no_metadata_base_has_neither_full_name_nor_content() {
    let generated = generate("metadata_bases");
    assert_eq!(generated.field_names("ApexPart"), ["label"]);
}

/// Only a metadata component or settings type implements `MetadataType`; a nested value
/// type implements only `Described`.
#[test]
fn nested_value_type_has_no_metadata_type_impl() {
    let generated = generate("metadata_bases");
    assert!(!generated.implements("ApexPart", "MetadataType"));
    assert!(generated.implements("ApexPart", "Described"));
}

#[test]
fn metadata_bases_have_no_metadata_type_impl() {
    let generated = generate("metadata_bases");
    for base in ["Metadata", "MetadataWithContent"] {
        assert!(!generated.implements(base, "MetadataType"), "{base}");
        assert!(generated.implements(base, "Described"), "{base}");
    }
}

#[test]
fn components_and_settings_implement_metadata_type() {
    let generated = generate("metadata_bases");
    for component in ["ApexWidget", "ApexScript", "ApexToolSettings"] {
        assert!(
            generated.implements(component, "MetadataType"),
            "{component}"
        );
    }
}

#[test]
fn with_content_is_implemented_only_for_types_whose_chain_reaches_metadata_with_content() {
    let generated = generate("metadata_bases");
    assert!(generated.implements("ApexScript", "WithContent"));
    for other in [
        "ApexWidget",
        "ApexToolSettings",
        "ApexPart",
        "Metadata",
        "MetadataWithContent",
    ] {
        assert!(!generated.implements(other, "WithContent"), "{other}");
    }
}

#[test]
fn each_type_has_the_kind_its_bases_give_it() {
    let generated = generate("metadata_bases");
    for (name, kind) in [
        ("ApexWidget", TypeKind::MetadataComponent),
        ("ApexScript", TypeKind::MetadataComponent),
        ("ApexToolSettings", TypeKind::Settings),
        ("Metadata", TypeKind::MetadataBase),
        ("MetadataWithContent", TypeKind::MetadataBase),
        ("ApexPart", TypeKind::NestedValue),
    ] {
        assert_eq!(generated.descriptor(name).kind, kind, "{name}");
    }
}

#[test]
fn descriptor_bases_name_the_direct_bases_only() {
    let generated = generate("metadata_bases");
    let bases = |name: &str| -> Vec<String> {
        generated
            .descriptor(name)
            .bases
            .iter()
            .map(|b| b.rust_name.clone())
            .collect()
    };
    assert_eq!(bases("ApexScript"), ["MetadataWithContent"]);
    assert_eq!(bases("MetadataWithContent"), ["Metadata"]);
    assert_eq!(bases("Metadata"), Vec::<String>::new());
}

#[test]
fn bases_are_placed_by_use_like_any_nested_type() {
    // `Metadata` is used by `apex` components and by the settings type `ApexToolSettings`;
    // `MetadataWithContent` only by the `apex` component `ApexScript`.
    let generated = generate("metadata_bases");
    assert_eq!(generated.descriptor("Metadata").module, "common");
    assert_eq!(generated.descriptor("Metadata").feature, "common");
    assert_eq!(
        generated.descriptor("MetadataWithContent").module,
        "metadata::apex"
    );
    assert_eq!(generated.descriptor("MetadataWithContent").feature, "apex");
}

#[test]
fn metadata_and_metadata_with_content_used_by_two_categories_are_in_the_common_feature() {
    let generated = generate("metadata_with_content_shared");
    for base in ["Metadata", "MetadataWithContent"] {
        assert_eq!(generated.descriptor(base).module, "common", "{base}");
        assert_eq!(generated.descriptor(base).feature, "common", "{base}");
    }
}
