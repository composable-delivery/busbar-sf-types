//! What placement by use moves and what it keeps: a nested type moves to `common` when a
//! second category's component starts to use it; its crate-root path and its Salesforce name
//! do not change.

use crate::generated::{fixture, generate_from, named, package, sources, Generated, ReExport};
use sf_typegen::declarations::DeclarationSource;
use std::path::PathBuf;

/// The `stability` fixture with only the listed files.
fn generate_listed(files: &[&str]) -> Generated {
    generate_from(sources([DeclarationSource::listed(
        package("fixture"),
        fixture("stability"),
        files.iter().map(PathBuf::from),
    )]))
}

fn before() -> Generated {
    generate_listed(&["metadata.d.ts", "parts.d.ts", "apex.d.ts"])
}

fn after() -> Generated {
    generate_listed(&["metadata.d.ts", "parts.d.ts", "apex.d.ts", "objects.d.ts"])
}

#[test]
fn nested_type_moves_to_common_when_a_second_categorys_component_uses_it() {
    assert_eq!(before().module_of("FlowPart"), "metadata::apex");
    assert_eq!(after().module_of("FlowPart"), "common");
}

#[test]
fn crate_root_path_of_a_moved_type_does_not_change() {
    for generated in [before(), after()] {
        let re_exports: Vec<ReExport> = generated.root_re_exports_of("FlowPart");
        assert_eq!(re_exports.len(), 1, "{re_exports:?}");
        assert_eq!(
            re_exports[0].path,
            format!("{}::FlowPart", generated.module_of("FlowPart"))
        );
    }
}

#[test]
fn salesforce_name_lookup_of_a_moved_type_does_not_change() {
    let (before, after) = (before(), after());
    let (old, new) = (
        named(&before.generation, "FlowPart"),
        named(&after.generation, "FlowPart"),
    );
    assert_eq!(old.rust_name, new.rust_name);
    assert_eq!(old.fields, new.fields);
}
