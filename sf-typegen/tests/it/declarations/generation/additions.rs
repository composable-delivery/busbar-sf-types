//! `DeclarationSources::with_additions`: what the generator writes for the types, elements,
//! enumerations and enumeration values of a schema additions file, on the fixture
//! `tests/fixtures/additions/` (`metadata.d.ts` and `additions.json`).

use crate::generated::{
    fixture, fixture_source, generate_error_from, generate_from, named, opt, sources, string,
    Generated, Shape,
};
use sf_typegen::declarations::{
    AdditionsError, DeclarationSources, GenerationError, OutputCrate, TypeKind,
};
use sf_typegen::schema_additions::{AddedType, Element, SchemaAdditions};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn additions() -> SchemaAdditions {
    let text = fs::read_to_string(fixture("additions").join("additions.json"))
        .expect("the additions fixture");
    SchemaAdditions::from_json(&text).expect("the additions fixture is an additions file")
}

fn with(additions: SchemaAdditions) -> DeclarationSources {
    sources([fixture_source("additions")]).with_additions(additions)
}

fn generated() -> Generated {
    generate_from(with(additions()))
}

/// The text of `dyn_component_parser.rs` that generating `sources` writes.
fn parser_table(sources: &DeclarationSources) -> String {
    let output = tempfile::tempdir().expect("a temporary output directory");
    sources
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    fs::read_to_string(output.path().join("dyn_component_parser.rs")).expect("the parser table")
}

fn element(name: &str, type_name: &str) -> Element {
    Element {
        name: name.to_owned(),
        type_name: type_name.to_owned(),
        optional: false,
        list: false,
    }
}

/// The additions that add one element of `type_name` to the declared `ZzWidget`.
fn one_element(type_name: &str) -> SchemaAdditions {
    SchemaAdditions {
        elements: BTreeMap::from([("ZzWidget".to_owned(), vec![element("extra", type_name)])]),
        ..SchemaAdditions::default()
    }
}

/// Every file under `root`, by path relative to it, with its bytes.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, directory: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(directory).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .expect("under the root")
                    .to_string_lossy()
                    .into_owned();
                out.insert(relative, fs::read(&path).expect("a file"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn an_added_type_that_extends_metadata_is_a_component_with_everything_a_declared_one_has() {
    let generated = generated();
    let gadget = named(&generated.generation, "ZzGadget");
    assert_eq!(gadget.kind, TypeKind::MetadataComponent);
    assert_eq!(gadget.module, "uncategorized");
    assert_eq!(gadget.feature, "uncategorized");
    assert!(generated.implements("ZzGadget", "MetadataType"));
    assert!(generated
        .generation
        .uncategorized_components
        .contains(&"ZzGadget".to_owned()));
    assert!(generated.generation.features.contains_key(&gadget.feature));
}

#[test]
fn an_added_component_is_parseable_by_name() {
    let table = parser_table(&with(additions()));
    assert!(table.contains("\"ZzGadget\""), "{table}");
    assert!(
        table.contains("entry::<crate::uncategorized::ZzGadget>"),
        "{table}"
    );
    let declared = parser_table(&sources([fixture_source("additions")]));
    assert!(declared.contains("\"ZzWidget\""));
    assert!(!declared.contains("\"ZzGadget\""));
}

#[test]
fn an_added_type_whose_name_ends_in_settings_is_a_settings_type() {
    let generated = generated();
    assert_eq!(
        named(&generated.generation, "ZzToolSettings").kind,
        TypeKind::Settings
    );
    assert!(parser_table(&with(additions())).contains("\"ZzToolSettings\""));
}

#[test]
fn an_added_type_with_no_base_is_a_nested_value_type_with_no_parser_arm() {
    let generated = generated();
    assert_eq!(
        named(&generated.generation, "ZzPart").kind,
        TypeKind::NestedValue
    );
    assert!(!generated.implements("ZzPart", "MetadataType"));
    assert!(!parser_table(&with(additions())).contains("\"ZzPart\""));
    assert_eq!(generated.field_names("ZzPart"), ["note"]);
}

#[test]
fn the_elements_of_an_added_type_have_the_shapes_of_declared_members() {
    let generated = generated();
    let part = generated.path_of("ZzPart");
    let mode = generated.path_of("ZzMode");
    assert_eq!(
        generated.field_names("ZzGadget"),
        ["full_name", "size", "parts", "mode", "ghost", "kind", "any"]
    );
    assert_eq!(
        generated.shape("ZzGadget", "size"),
        generated.shape("ZzWidget", "count"),
        "an int is the type a declared number has"
    );
    assert_eq!(
        generated.shape("ZzGadget", "parts"),
        opt(crate::generated::list(crate::generated::ty(&part)))
    );
    assert_eq!(
        generated.shape("ZzGadget", "mode"),
        opt(crate::generated::ty(&mode))
    );
}

#[test]
fn an_added_element_of_a_declared_type_follows_the_members_it_has() {
    let generated = generated();
    assert_eq!(
        generated.field_names("ZzWidget"),
        [
            "full_name",
            "count",
            "declared_list",
            "declared_optional",
            "status",
            "tags",
            "weight",
            "owner",
            "note"
        ]
    );
}

#[test]
fn an_added_element_has_the_optional_and_list_shapes_of_a_declared_member() {
    let generated = generated();
    assert_eq!(
        generated.shape("ZzWidget", "tags"),
        generated.shape("ZzWidget", "declared_list"),
        "an optional list"
    );
    assert_eq!(
        generated.shape("ZzWidget", "note"),
        generated.shape("ZzWidget", "declared_optional"),
        "an optional value"
    );
    assert_eq!(
        generated.shape("ZzWidget", "weight"),
        generated.shape("ZzWidget", "count"),
        "a required double is the type a declared number has"
    );
    assert_eq!(
        generated.shape("ZzWidget", "owner"),
        crate::generated::ty(&generated.path_of("ZzPart")),
        "a required value of an added type"
    );
}

#[test]
fn an_added_enumeration_is_a_generated_enum_with_its_values_in_order() {
    let generated = generated();
    assert_eq!(named(&generated.generation, "ZzMode").kind, TypeKind::Enum);
    assert_eq!(
        generated.enum_variants("ZzMode"),
        [("Fast".to_owned(), None), ("Slow".to_owned(), None)]
    );
}

#[test]
fn an_added_enumeration_value_follows_the_declared_ones_and_a_repeat_is_one_variant() {
    let generated = generated();
    assert_eq!(
        generated.enum_variants("ZzStatus"),
        [
            ("Open".to_owned(), None),
            ("Closed".to_owned(), None),
            ("Pending".to_owned(), None)
        ]
    );
}

#[test]
fn an_added_enumeration_named_like_a_declared_scalar_alias_is_skipped_and_reported() {
    let generated = generated();
    assert_eq!(generated.generation.skipped_enums, ["ZzKind"]);
    assert!(generated
        .generation
        .types
        .iter()
        .all(|t| t.salesforce_name.as_deref() != Some("ZzKind")));
    assert_eq!(generated.shape("ZzGadget", "kind"), opt(string()));
}

#[test]
fn an_element_of_a_name_listed_as_undeclared_is_an_untyped_value_like_any_type() {
    let generated = generated();
    assert_eq!(generated.shape("ZzGadget", "ghost"), opt(Shape::Value));
    assert_eq!(generated.shape("ZzGadget", "any"), opt(Shape::Value));
}

#[test]
fn an_element_of_a_name_nothing_declares_is_an_error_that_lists_it() {
    let error = generate_error_from(with(one_element("ZzNowhere")));
    let GenerationError::Additions(AdditionsError::UnknownTypeNames { names }) = &error else {
        panic!("{error:?}");
    };
    assert_eq!(names, &["ZzNowhere"]);
    assert!(error.to_string().contains("ZzNowhere"), "{error}");
}

#[test]
fn every_unknown_name_is_listed() {
    let additions = SchemaAdditions {
        types: BTreeMap::from([(
            "ZzBox".to_owned(),
            AddedType {
                base: Some("ZzNoBase".to_owned()),
                elements: vec![element("a", "ZzNoType"), element("b", "ZzNoOther")],
            },
        )]),
        ..SchemaAdditions::default()
    };
    let GenerationError::Additions(AdditionsError::UnknownTypeNames { names }) =
        generate_error_from(with(additions))
    else {
        panic!("not an unknown name");
    };
    assert_eq!(names, ["ZzNoBase", "ZzNoOther", "ZzNoType"]);
}

#[test]
fn an_xml_schema_scalar_with_no_mapping_is_an_error_that_names_it() {
    let error = generate_error_from(with(one_element("decimal")));
    let GenerationError::Additions(AdditionsError::UnsupportedScalars { names }) = &error else {
        panic!("{error:?}");
    };
    assert_eq!(names, &["decimal"]);
}

#[test]
fn an_added_type_whose_name_a_declared_struct_has_is_an_error() {
    let additions = SchemaAdditions {
        types: BTreeMap::from([(
            "ZzWidget".to_owned(),
            AddedType {
                base: None,
                elements: Vec::new(),
            },
        )]),
        ..SchemaAdditions::default()
    };
    assert!(matches!(
        generate_error_from(with(additions)),
        GenerationError::Additions(AdditionsError::AlreadyDeclared { .. })
    ));
}

#[test]
fn without_additions_and_with_empty_additions_the_output_is_byte_identical() {
    let none = tempfile::tempdir().expect("a temporary output directory");
    let empty = tempfile::tempdir().expect("a temporary output directory");
    sources([fixture_source("additions")])
        .generate(&OutputCrate::new(none.path()))
        .expect("generating without additions");
    with(SchemaAdditions::default())
        .generate(&OutputCrate::new(empty.path()))
        .expect("generating with empty additions");
    assert_eq!(files(none.path()), files(empty.path()));
}

#[test]
fn additions_keep_every_declared_type_and_its_declared_fields_in_place() {
    let none = tempfile::tempdir().expect("a temporary output directory");
    let some = tempfile::tempdir().expect("a temporary output directory");
    let before = sources([fixture_source("additions")])
        .generate(&OutputCrate::new(none.path()))
        .expect("generating without additions");
    let after = with(additions())
        .generate(&OutputCrate::new(some.path()))
        .expect("generating with additions");
    for old in &before.types {
        let new = after
            .types
            .iter()
            .find(|t| t.rust_name == old.rust_name)
            .expect("a declared type is still generated");
        assert_eq!(new.salesforce_name, old.salesforce_name);
        assert!(
            new.fields.starts_with(&old.fields),
            "{}: the declared fields come first and are unchanged",
            old.rust_name
        );
    }
}
