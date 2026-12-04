//! What a declaration becomes: the kind rule of `TypeKind` (a type whose bases reach
//! `Metadata` is a component unless named in `ABSTRACT_METADATA_BASES`; being extended changes
//! nothing), and "What a declaration becomes" on `DeclarationSources` for `type A = B`.

use crate::generated::{generate, list, string, ty, Generated, Shape};
use sf_typegen::declarations::{TypeKind, UnresolvedReason};
use sf_typegen::{find_category, ABSTRACT_METADATA_BASES};

/// The module a home named `name` lives in: its category's module, or `uncategorized`.
fn category_module(name: &str) -> String {
    find_category(name).map_or_else(
        || "uncategorized".to_owned(),
        |c| c.module_path.trim_end_matches(".rs").replace('/', "::"),
    )
}

/// The Rust names of the direct bases of the type whose Rust name is `name`.
fn bases(generated: &Generated, name: &str) -> Vec<String> {
    generated
        .descriptor(name)
        .bases
        .iter()
        .map(|b| b.rust_name.clone())
        .collect()
}

/// Asserts that `name` is a metadata component (or settings type) with `MetadataType`.
fn assert_component(generated: &Generated, name: &str, kind: TypeKind) {
    assert_eq!(generated.descriptor(name).kind, kind, "{name}");
    assert!(generated.implements(name, "MetadataType"), "{name}");
}

#[test]
fn component_with_a_subtype_keeps_its_kind_and_metadata_type_and_so_does_the_subtype() {
    let generated = generate("component_with_subtype");
    for name in ["PermissionSet", "MutingPermissionSet"] {
        assert_component(&generated, name, TypeKind::MetadataComponent);
    }
    assert_eq!(bases(&generated, "MutingPermissionSet"), ["PermissionSet"]);
    assert_eq!(
        generated.field_names("MutingPermissionSet"),
        ["full_name", "label", "muted"]
    );
}

#[test]
fn listed_abstract_base_has_no_metadata_type_and_its_subtypes_are_components() {
    assert!(ABSTRACT_METADATA_BASES.contains(&"RoleOrTerritory"));
    let generated = generate("abstract_base_by_name");
    let base = generated.descriptor("RoleOrTerritory");
    assert_eq!(base.kind, TypeKind::MetadataBase);
    assert!(!generated.implements("RoleOrTerritory", "MetadataType"));
    assert!(generated.implements("RoleOrTerritory", "Described"));
    for name in ["Role", "Territory"] {
        assert_component(&generated, name, TypeKind::MetadataComponent);
        assert_eq!(bases(&generated, name), ["RoleOrTerritory"], "{name}");
    }
}

#[test]
fn abstract_bases_are_read_by_name_so_an_unlisted_type_shaped_like_one_is_a_component() {
    assert!(!ABSTRACT_METADATA_BASES.contains(&"ZzRoleOrRegion"));
    let generated = generate("abstract_base_by_name");
    for name in ["ZzRoleOrRegion", "ZzRole", "ZzRegion"] {
        assert_component(&generated, name, TypeKind::MetadataComponent);
    }
}

#[test]
fn alias_of_a_component_is_its_own_component_with_the_target_as_base() {
    let generated = generate("object_aliases");
    assert_component(&generated, "DashboardFolder", TypeKind::MetadataComponent);
    let alias = generated.descriptor("DashboardFolder");
    assert_eq!(alias.salesforce_name.as_deref(), Some("DashboardFolder"));
    assert_eq!(bases(&generated, "DashboardFolder"), ["Folder"]);
    assert_eq!(
        generated.field_names("DashboardFolder"),
        generated.field_names("Folder")
    );
    assert_eq!(alias.module, category_module("DashboardFolder"));
    assert_eq!(
        generated.shape("ApexComp", "folder"),
        ty(&generated.path_of("DashboardFolder"))
    );
}

#[test]
fn alias_of_metadata_named_settings_is_its_own_settings_type() {
    let generated = generate("object_aliases");
    let name = "ServiceMgmtKnwlgArtclConfigSettings";
    assert_component(&generated, name, TypeKind::Settings);
    assert_eq!(bases(&generated, name), ["Metadata"]);
    assert_eq!(generated.field_names(name), ["full_name"]);
    assert_eq!(generated.descriptor(name).module, category_module(name));
}

#[test]
fn alias_of_a_nested_value_is_its_own_nested_value_and_fields_typed_by_it_name_it() {
    let generated = generate("object_aliases");
    let alias = generated.descriptor("FlowEnd");
    assert_eq!(alias.kind, TypeKind::NestedValue);
    assert!(!generated.implements("FlowEnd", "MetadataType"));
    assert_eq!(bases(&generated, "FlowEnd"), ["FlowNode"]);
    assert_eq!(generated.field_names("FlowEnd"), ["label"]);
    assert_eq!(
        generated.shape("Flow", "ends"),
        list(ty(&generated.path_of("FlowEnd")))
    );
}

#[test]
fn alias_of_an_object_type_is_never_a_rust_type_alias() {
    let generated = generate("object_aliases");
    for name in [
        "DashboardFolder",
        "ServiceMgmtKnwlgArtclConfigSettings",
        "FlowEnd",
    ] {
        let path = generated.path_of(name);
        assert!(
            generated.type_paths().contains(&path),
            "{path} is not a struct"
        );
    }
}

#[test]
fn other_aliases_generate_no_type_and_a_field_is_typed_by_what_they_stand_for() {
    let generated = generate("object_aliases");
    for name in [
        "ZzColorAlias",
        "ID",
        "PackageSaveResult",
        "ZzUnion",
        "ZzUnionAlias",
    ] {
        assert!(
            generated
                .generation
                .types
                .iter()
                .all(|t| t.salesforce_name.as_deref() != Some(name)),
            "{name} generated a type"
        );
    }
    assert_eq!(
        generated.shape("ApexComp", "color"),
        ty(&generated.path_of("ZzColor"))
    );
    assert_eq!(generated.shape("ApexComp", "id"), string());
    for (field, reason) in [
        ("saved", UnresolvedReason::NotDeclared),
        ("either", UnresolvedReason::Union),
    ] {
        assert_eq!(generated.shape("ApexComp", field), Shape::Value, "{field}");
        let reasons: Vec<UnresolvedReason> = generated
            .generation
            .unresolved
            .iter()
            .filter(|u| u.owner == "ApexComp" && u.field == field)
            .map(|u| u.reason)
            .collect();
        assert_eq!(reasons, [reason], "{field}");
    }
}
