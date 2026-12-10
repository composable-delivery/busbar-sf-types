//! [`DeclarationSources`]: one source per package, and names resolved by TypeScript's rule.
//!
//! The order stated on [`DeclarationSources`]: the file's own declaration, then its `import`,
//! then a global script's declaration; one test per step, and one per stated failure.

use crate::generated::{
    file_names, fixture, fixture_source, generate, generate_error, generate_error_from,
    generate_from, package, sources, ty, Generated, Shape,
};
use sf_typegen::declarations::{
    DeclarationSource, DeclarationSources, DuplicatePackageError, GenerationError, UnresolvedField,
    UnresolvedReason,
};
use std::path::PathBuf;

const FLOW_THING: &str = "crate::metadata::flows::FlowThing";

/// The field names of the struct that `owner.field` names.
fn fields_of_referenced_struct(generated: &Generated, owner: &str, field: &str) -> Vec<String> {
    let Shape::Type(path) = generated.shape(owner, field) else {
        panic!("{owner}.{field} does not name a generated type");
    };
    generated.field_names_at(&path)
}

/// The `@salesforce/types` fixture package, exporting `metadata` as `lib/metadata.d.ts`.
fn types_package() -> DeclarationSource {
    DeclarationSource::all_under_root(package("@salesforce/types"), fixture("two_packages/types"))
        .with_export("metadata", "lib/metadata.d.ts")
}

/// The `@salesforce/packaging` fixture package whose files are under `two_packages/<dir>`.
fn packaging_package(dir: &str) -> DeclarationSource {
    DeclarationSource::all_under_root(
        package("@salesforce/packaging"),
        fixture(&format!("two_packages/{dir}")),
    )
}

#[test]
fn two_sources_with_one_package_name_are_a_duplicate_package_error() {
    let error = DeclarationSources::new([
        fixture_source("same_file_reference"),
        fixture_source("dates"),
    ])
    .expect_err("two sources are named fixture");
    assert_eq!(
        error,
        DuplicatePackageError {
            package: package("fixture")
        }
    );
}

#[test]
fn sources_keep_the_order_given_and_are_found_by_package() {
    let set = sources([types_package(), packaging_package("packaging_export")]);
    let names: Vec<&str> = set.iter().map(|s| s.package().as_str()).collect();
    assert_eq!(names, ["@salesforce/types", "@salesforce/packaging"]);
    assert!(set.get(&package("@salesforce/packaging")).is_some());
    assert!(set.get(&package("@salesforce/core")).is_none());
}

#[test]
fn own_files_declaration_wins_over_another_files_declaration_of_the_same_name() {
    let generated = generate("same_name_imported");
    assert_eq!(
        fields_of_referenced_struct(&generated, "FlowLocalUser", "shared"),
        ["from_a"]
    );
}

#[test]
fn own_files_declaration_wins_over_a_global_scripts_declaration() {
    let generated = generate("own_over_global");
    assert_eq!(
        fields_of_referenced_struct(&generated, "FlowUser", "shared"),
        ["from_own"]
    );
}

#[test]
fn imported_name_resolves_to_the_imported_files_declaration() {
    let generated = generate("same_name_imported");
    assert_eq!(
        fields_of_referenced_struct(&generated, "FlowImportingUser", "shared"),
        ["from_b"]
    );
}

#[test]
fn imported_name_wins_over_a_global_scripts_declaration() {
    let generated = generate("import_over_global");
    assert_eq!(
        fields_of_referenced_struct(&generated, "FlowImportingUser", "shared"),
        ["from_b"]
    );
}

#[test]
fn same_named_declarations_of_one_module_go_to_child_modules_named_for_their_files() {
    let generated = generate("same_name_imported");
    assert_eq!(
        generated.shape("FlowImportingUser", "shared"),
        ty("crate::metadata::flows::flows_b::FlowShared")
    );
    assert_eq!(
        generated.shape("FlowLocalUser", "shared"),
        ty("crate::metadata::flows::flows_a::FlowShared")
    );
}

#[test]
fn name_no_file_declares_or_imports_resolves_to_a_global_scripts_declaration() {
    let generated = generate("global_script");
    assert_eq!(
        fields_of_referenced_struct(&generated, "FlowHolder", "global"),
        ["label"]
    );
}

#[test]
fn renamed_import_resolves_to_the_original_declaration() {
    let generated = generate("reexports");
    assert_eq!(generated.shape("FlowUser", "renamed"), ty(FLOW_THING));
}

#[test]
fn import_through_a_named_re_export_resolves_to_the_original_declaration() {
    let generated = generate("reexports");
    assert_eq!(generated.shape("FlowUser", "via_named"), ty(FLOW_THING));
}

#[test]
fn import_through_a_star_re_export_resolves_to_the_original_declaration() {
    let generated = generate("reexports");
    assert_eq!(generated.shape("FlowUser", "via_star"), ty(FLOW_THING));
}

#[test]
fn relative_import_of_a_directory_resolves_to_its_index_file() {
    let generated = generate("reexports");
    assert_eq!(generated.shape("FlowUser", "via_index"), ty(FLOW_THING));
}

#[test]
fn import_from_another_package_resolves_through_its_export_path() {
    let generated = generate_from(sources([
        types_package(),
        packaging_package("packaging_export"),
    ]));
    assert_resolves_to_the_types_packages_flow_thing(&generated);
}

#[test]
fn import_from_another_package_without_an_export_resolves_under_its_root() {
    let generated = generate_from(sources([
        types_package(),
        packaging_package("packaging_root"),
    ]));
    assert_resolves_to_the_types_packages_flow_thing(&generated);
}

/// Asserts that `PackageRequest.thing` names the `FlowThing` that `@salesforce/types`
/// declares. Its only user being the packaging Tooling record `PackageRequest`, placement by
/// use puts it in that record's module, `packaging::packages`.
fn assert_resolves_to_the_types_packages_flow_thing(generated: &Generated) {
    const PACKAGED_FLOW_THING: &str = "crate::packaging::packages::FlowThing";
    assert_eq!(generated.path_of("FlowThing"), PACKAGED_FLOW_THING);
    assert_eq!(
        generated.shape("PackageRequest", "thing"),
        ty(PACKAGED_FLOW_THING)
    );
    assert_eq!(
        fields_of_referenced_struct(generated, "PackageRequest", "thing"),
        ["label"]
    );
}

#[test]
fn listed_source_reads_only_its_listed_files() {
    let generated = generate_from(sources([DeclarationSource::listed(
        package("fixture"),
        fixture("listed_files"),
        [PathBuf::from("listed.d.ts")],
    )]));
    assert_eq!(generated.shape("FlowUser", "thing"), Shape::Value);
    assert_eq!(
        generated.generation.unresolved,
        [UnresolvedField {
            owner: "FlowUser".to_owned(),
            field: "thing".to_owned(),
            type_name: "FlowUnlisted".to_owned(),
            reason: UnresolvedReason::NotDeclared,
        }]
    );
}

#[test]
fn name_declared_by_two_global_scripts_is_an_ambiguous_reference_error() {
    let error = generate_error("same_name_ambiguous");
    let GenerationError::AmbiguousReference {
        owner,
        field,
        type_name,
        declared_in,
    } = error
    else {
        panic!("expected an ambiguous reference error, got {error}");
    };
    assert_eq!(
        (owner.as_str(), field.as_str(), type_name.as_str()),
        ("FlowUser", "shared", "FlowShared")
    );
    assert_eq!(file_names(&declared_in), ["flows_a.d.ts", "flows_b.d.ts"]);
}

#[test]
fn relative_import_of_no_input_file_is_an_unresolved_import_error() {
    let error = generate_error("unresolved_import");
    assert!(
        matches!(
            &error,
            GenerationError::UnresolvedImport { file, specifier }
                if file.ends_with("flows.d.ts") && specifier == "./missing"
        ),
        "got {error}"
    );
}

#[test]
fn import_from_a_source_package_of_no_file_is_an_unresolved_import_error() {
    let error = generate_error_from(sources([
        types_package(),
        packaging_package("packaging_missing"),
    ]));
    assert!(
        matches!(
            &error,
            GenerationError::UnresolvedImport { file, specifier }
                if file.ends_with("request.d.ts") && specifier == "@salesforce/types/nowhere"
        ),
        "got {error}"
    );
}

#[test]
fn import_of_a_name_the_file_does_not_export_is_a_not_exported_error() {
    let error = generate_error("not_exported");
    assert!(
        matches!(
            &error,
            GenerationError::NotExported { file, specifier, name }
                if file.ends_with("user.d.ts") && specifier == "./flows" && name == "FlowNope"
        ),
        "got {error}"
    );
}

#[test]
fn import_of_a_name_another_package_does_not_export_is_a_not_exported_error() {
    let error = generate_error_from(sources([
        types_package(),
        packaging_package("packaging_not_exported"),
    ]));
    assert!(
        matches!(
            &error,
            GenerationError::NotExported { specifier, name, .. }
                if specifier == "@salesforce/types/metadata" && name == "FlowNope"
        ),
        "got {error}"
    );
}
