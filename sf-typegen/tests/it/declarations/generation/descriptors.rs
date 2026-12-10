//! [`Generation::types`] and [`Generation::modules`]: the descriptors agree with the code the
//! generator writes, and, for the exemplar's declarations, with the exemplar in
//! `busbar-sf-types` (`src/descriptor/exemplar.rs`).

use crate::generated::{generate, Generated, Shape};
use sf_typegen::declarations::{
    FieldDescriptor, FieldTarget, Generation, ListSemantics, Multiplicity, Presence, ScalarKind,
    TypeDescriptor, TypeKind, TypePath,
};
use std::collections::BTreeSet;

/// The fixtures every agreement test runs over.
const CASES: &[&str] = &[
    "exemplar",
    "metadata_bases",
    "cross_file_references",
    "cyclic_references",
    "dates",
    "inline_object",
    "untyped_members",
    "xsi_values",
];

fn path(text: &str) -> TypePath {
    TypePath::try_from(text.to_owned()).unwrap_or_else(|e| panic!("{e}"))
}

fn field(
    rust_name: &str,
    wire_name: &str,
    presence: Presence,
    multiplicity: Multiplicity,
    target: FieldTarget,
) -> FieldDescriptor {
    FieldDescriptor {
        rust_name: rust_name.to_owned(),
        wire_name: wire_name.to_owned(),
        presence,
        multiplicity,
        target,
        list_semantics: (multiplicity == Multiplicity::List).then_some(ListSemantics::Unclassified),
        text_kind: None,
    }
}

fn optional_string(rust_name: &str, wire_name: &str) -> FieldDescriptor {
    field(
        rust_name,
        wire_name,
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    )
}

/// The leaf of a shape under every wrapper.
fn leaf(shape: &Shape) -> &Shape {
    match shape {
        Shape::Option(i) | Shape::Vec(i) | Shape::Map(i) | Shape::Boxed(i) => leaf(i),
        other => other,
    }
}

/// The multiplicity a shape has under its optional `Option` and `Box`.
fn multiplicity(shape: &Shape) -> Multiplicity {
    match shape {
        Shape::Option(i) | Shape::Boxed(i) => multiplicity(i),
        Shape::Vec(_) => Multiplicity::List,
        Shape::Map(_) => Multiplicity::Map,
        _ => Multiplicity::One,
    }
}

/// The containment edges (owner path -> field type path) the written fields give.
fn edges_from_code(generated: &Generated) -> BTreeSet<(String, String)> {
    generated
        .all_fields()
        .into_iter()
        .filter_map(|(module, owner, _, shape)| match leaf(&shape) {
            Shape::Type(target) => Some((format!("{module}::{owner}"), target.clone())),
            _ => None,
        })
        .collect()
}

/// The containment edges (owner path -> field type path) the field descriptors give.
fn edges_from_descriptors(generation: &Generation) -> BTreeSet<(String, String)> {
    generation
        .types
        .iter()
        .flat_map(|t| {
            t.fields.iter().filter_map(move |f| match &f.target {
                FieldTarget::Type(target) => Some((
                    format!("crate::{}::{}", t.module, t.rust_name),
                    format!("crate::{target}"),
                )),
                _ => None,
            })
        })
        .collect()
}

#[test]
fn exemplar_component_descriptor_is_the_exemplars() {
    let generated = generate("exemplar");
    let expected = TypeDescriptor {
        rust_name: "ApexTrigger".to_owned(),
        salesforce_name: Some("ApexTrigger".to_owned()),
        kind: TypeKind::MetadataComponent,
        module: "metadata::apex".to_owned(),
        feature: "apex".to_owned(),
        bases: vec![path("metadata::apex::MetadataWithContent")],
        fields: vec![
            optional_string("full_name", "fullName"),
            optional_string("content", "content"),
            field(
                "api_version",
                "apiVersion",
                Presence::Required,
                Multiplicity::One,
                FieldTarget::Scalar(ScalarKind::Number),
            ),
            field(
                "package_versions",
                "packageVersions",
                Presence::Optional,
                Multiplicity::List,
                FieldTarget::Type(path("packaging::packages::PackageVersion")),
            ),
            field(
                "status",
                "status",
                Presence::Required,
                Multiplicity::One,
                FieldTarget::Type(path("metadata::apex::ApexCodeUnitStatus")),
            ),
        ],
        registry_type_name: None,
        settings_member: None,
    };
    assert_eq!(generated.descriptor("ApexTrigger"), &expected);
}

#[test]
fn exemplar_bases_descriptors_are_the_exemplars() {
    let generated = generate("exemplar");
    assert_eq!(
        generated.descriptor("Metadata"),
        &TypeDescriptor {
            rust_name: "Metadata".to_owned(),
            salesforce_name: Some("Metadata".to_owned()),
            kind: TypeKind::MetadataBase,
            module: "metadata::apex".to_owned(),
            feature: "apex".to_owned(),
            bases: vec![],
            fields: vec![optional_string("full_name", "fullName")],
            registry_type_name: None,
            settings_member: None,
        }
    );
    assert_eq!(
        generated.descriptor("MetadataWithContent"),
        &TypeDescriptor {
            rust_name: "MetadataWithContent".to_owned(),
            salesforce_name: Some("MetadataWithContent".to_owned()),
            kind: TypeKind::MetadataBase,
            module: "metadata::apex".to_owned(),
            feature: "apex".to_owned(),
            bases: vec![path("metadata::apex::Metadata")],
            fields: vec![
                optional_string("full_name", "fullName"),
                optional_string("content", "content"),
            ],
            registry_type_name: None,
            settings_member: None,
        }
    );
}

#[test]
fn exemplar_tooling_record_lives_in_packaging_and_apex_enables_packaging() {
    let generated = generate("exemplar");
    let record = generated.descriptor("PackageVersion");
    assert_eq!(record.kind, TypeKind::ToolingRecord);
    assert_eq!(record.module, "packaging::packages");
    assert_eq!(record.feature, "packaging");
    assert_eq!(
        generated.generation.features.get("apex"),
        Some(&BTreeSet::from([
            "common".to_owned(),
            "packaging".to_owned()
        ]))
    );
}

#[test]
fn exemplar_enum_descriptor_has_no_fields_and_no_bases() {
    let generated = generate("exemplar");
    let status = generated.descriptor("ApexCodeUnitStatus");
    assert_eq!(status.kind, TypeKind::Enum);
    assert!(status.fields.is_empty() && status.bases.is_empty());
}

#[test]
fn type_path_serializes_as_module_and_name_joined_by_colons() {
    let generated = generate("exemplar");
    let json = serde_json::to_value(generated.descriptor("ApexTrigger")).expect("JSON");
    assert_eq!(
        json["bases"],
        serde_json::json!(["metadata::apex::MetadataWithContent"])
    );
    assert_eq!(json["kind"], "metadata_component");
}

#[test]
fn every_written_struct_and_enum_has_exactly_one_descriptor() {
    for case in CASES {
        let generated = generate(case);
        let described: Vec<String> = generated
            .generation
            .types
            .iter()
            .map(|t| format!("crate::{}::{}", t.module, t.rust_name))
            .collect();
        let unique: BTreeSet<String> = described.iter().cloned().collect();
        assert_eq!(unique.len(), described.len(), "fixture {case}: a duplicate");
        assert_eq!(unique, generated.type_paths(), "fixture {case}");
    }
}

#[test]
fn every_written_struct_and_enum_implements_described() {
    for case in CASES {
        let generated = generate(case);
        for t in &generated.generation.types {
            assert!(
                generated.implements(&t.rust_name, "Described"),
                "fixture {case}: {}",
                t.rust_name
            );
        }
    }
}

#[test]
fn types_are_ordered_by_salesforce_name_then_module_then_rust_name() {
    for case in CASES {
        let types = &generate(case).generation.types;
        let keys: Vec<_> = types
            .iter()
            .map(|t| {
                (
                    t.salesforce_name.clone(),
                    t.module.clone(),
                    t.rust_name.clone(),
                )
            })
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "fixture {case}");
    }
}

#[test]
fn modules_are_ordered_by_path_and_hold_every_types_module_and_feature() {
    for case in CASES {
        let generation = generate(case).generation;
        let paths: Vec<&str> = generation.modules.iter().map(|m| m.path.as_str()).collect();
        let mut sorted = paths.clone();
        sorted.sort_unstable();
        assert_eq!(paths, sorted, "fixture {case}");
        for t in &generation.types {
            assert!(
                generation
                    .modules
                    .iter()
                    .any(|m| m.path == t.module && m.feature == t.feature),
                "fixture {case}: {}::{} in feature {}",
                t.module,
                t.rust_name,
                t.feature
            );
        }
    }
}

#[test]
fn wire_names_are_the_serde_renames_written_on_each_field() {
    for case in CASES {
        let generated = generate(case);
        for t in generated
            .generation
            .types
            .iter()
            .filter(|t| t.kind != TypeKind::Enum)
        {
            let written = generated.serde_names(&t.rust_name);
            let described: Vec<(String, Option<String>)> = t
                .fields
                .iter()
                .map(|f| {
                    (
                        f.rust_name.trim_start_matches("r#").to_owned(),
                        Some(f.wire_name.clone()),
                    )
                })
                .collect();
            assert_eq!(written, described, "fixture {case}: {}", t.rust_name);
        }
    }
}

#[test]
fn presence_multiplicity_and_target_agree_with_the_written_field_types() {
    for case in CASES {
        let generated = generate(case);
        for t in generated
            .generation
            .types
            .iter()
            .filter(|t| t.kind != TypeKind::Enum)
        {
            for f in &t.fields {
                let rust = f.rust_name.trim_start_matches("r#");
                let shape = generated.shape(&t.rust_name, rust);
                let at = format!("fixture {case}: {}.{rust}", t.rust_name);
                assert_eq!(
                    f.presence == Presence::Optional,
                    matches!(shape, Shape::Option(_)),
                    "{at}: {shape:?}"
                );
                assert_eq!(f.multiplicity, multiplicity(&shape), "{at}: {shape:?}");
                match (&f.target, leaf(&shape)) {
                    (FieldTarget::Type(target), Shape::Type(written)) => {
                        assert_eq!(format!("crate::{target}"), *written, "{at}");
                    }
                    (FieldTarget::Scalar(ScalarKind::TemporalValue), Shape::TemporalValue)
                    | (FieldTarget::Scalar(ScalarKind::XsiValue), Shape::XsiValue)
                    | (FieldTarget::Untyped, Shape::Value) => {}
                    (FieldTarget::Scalar(ScalarKind::String), Shape::Primitive(p)) => {
                        assert_eq!(p, "String", "{at}");
                    }
                    (FieldTarget::Scalar(ScalarKind::Boolean), Shape::Primitive(p)) => {
                        assert_eq!(p, "bool", "{at}");
                    }
                    (FieldTarget::Scalar(ScalarKind::Number), Shape::Primitive(p)) => {
                        assert_eq!(p, "f64", "{at}");
                    }
                    (target, written) => panic!("{at}: described {target:?}, written {written:?}"),
                }
            }
        }
    }
}

#[test]
fn untyped_fields_are_exactly_the_reported_fields() {
    for case in CASES {
        let generation = generate(case).generation;
        let untyped: BTreeSet<(String, String)> = generation
            .types
            .iter()
            .flat_map(|t| {
                t.fields
                    .iter()
                    .filter(|f| f.target == FieldTarget::Untyped)
                    .map(move |f| {
                        (
                            t.salesforce_name.clone().unwrap_or_default(),
                            f.wire_name.clone(),
                        )
                    })
            })
            .collect();
        let reported: BTreeSet<(String, String)> = generation
            .unresolved
            .iter()
            .map(|u| (u.owner.clone(), u.field.clone()))
            .collect();
        assert_eq!(untyped, reported, "fixture {case}");
    }
}

#[test]
fn base_paths_name_described_types() {
    for case in CASES {
        let generation = generate(case).generation;
        let described: BTreeSet<String> = generation
            .types
            .iter()
            .map(|t| format!("{}::{}", t.module, t.rust_name))
            .collect();
        for t in &generation.types {
            for base in &t.bases {
                assert!(
                    described.contains(&base.to_string()),
                    "fixture {case}: {base}"
                );
            }
        }
    }
}

/// The generator exposes no graph of its own through [`Generation`]; this compares the
/// containment edges the field descriptors give with those the written field types give.
#[test]
fn containment_edges_from_descriptors_equal_those_of_the_written_fields() {
    for case in CASES {
        let generated = generate(case);
        assert_eq!(
            edges_from_descriptors(&generated.generation),
            edges_from_code(&generated),
            "fixture {case}"
        );
    }
}
