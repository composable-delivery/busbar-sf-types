//! The flat re-exports of the generated `lib.rs`: one explicit `pub use` per type at the crate
//! root, under the type's feature, and no glob; a Rust name two types share is listed in
//! `Generation::shared_rust_names` and not re-exported.

use crate::generated::{generate, ReExport};
use sf_typegen::declarations::SharedRustName;
use std::collections::BTreeSet;

const CASES: &[&str] = &[
    "exemplar",
    "placement_two_categories",
    "component_cycle",
    "root_holds_other_categories",
    "api_schema_types",
    "uncategorized_components",
    "same_name_imported",
    "inline_object",
];

#[test]
fn every_type_whose_rust_name_is_not_shared_has_one_root_re_export_under_its_feature() {
    for case in CASES {
        let generated = generate(case);
        let shared: BTreeSet<&str> = generated
            .generation
            .shared_rust_names
            .iter()
            .map(|s| s.rust_name.as_str())
            .collect();
        for t in &generated.generation.types {
            if shared.contains(t.rust_name.as_str()) {
                continue;
            }
            assert_eq!(
                generated.root_re_exports_of(&t.rust_name),
                [ReExport {
                    path: format!("{}::{}", t.module, t.rust_name),
                    cfgs: vec![format!("feature = \"{}\"", t.feature)],
                }],
                "fixture {case}: {}",
                t.rust_name
            );
        }
    }
}

#[test]
fn exactly_the_shared_rust_names_have_no_root_re_export() {
    for case in CASES {
        let generated = generate(case);
        let unexported: BTreeSet<String> = generated
            .generation
            .types
            .iter()
            .filter(|t| generated.root_re_exports_of(&t.rust_name).is_empty())
            .map(|t| t.rust_name.clone())
            .collect();
        let shared: BTreeSet<String> = generated
            .generation
            .shared_rust_names
            .iter()
            .map(|s| s.rust_name.clone())
            .collect();
        assert_eq!(unexported, shared, "fixture {case}");
    }
}

#[test]
fn generated_lib_has_no_glob_re_export() {
    for case in CASES {
        let globs: Vec<ReExport> = generate(case)
            .root_re_exports()
            .into_iter()
            .filter(|r| r.path.ends_with('*'))
            .collect();
        assert_eq!(globs, [], "fixture {case}");
    }
}

#[test]
fn shared_rust_names_lists_each_shared_name_with_its_modules_sorted() {
    let generated = generate("same_name_imported");
    assert_eq!(
        generated.generation.shared_rust_names,
        [SharedRustName {
            rust_name: "FlowShared".to_owned(),
            modules: vec![
                "metadata::flows::flows_a".to_owned(),
                "metadata::flows::flows_b".to_owned(),
            ],
        }]
    );
    assert_eq!(generated.root_re_exports_of("FlowShared"), []);
}

#[test]
fn shared_rust_names_is_empty_when_every_rust_name_is_distinct() {
    for case in ["placement_two_categories", "exemplar", "api_schema_types"] {
        assert_eq!(
            generate(case).generation.shared_rust_names,
            [],
            "fixture {case}"
        );
    }
}
