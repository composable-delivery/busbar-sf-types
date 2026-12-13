//! `DeclarationSources::with_additions`: what the generator writes for the types, elements,
//! enumerations and enumeration values of a schema additions file, on the fixture
//! `tests/fixtures/additions/` (`metadata.d.ts` and `additions.json`).

use crate::generated::{
    fixture, fixture_source, generate_error_from, generate_from, list, named, opt, sources, string,
    Generated, Shape,
};
use sf_typegen::declarations::{
    AdditionsError, DeclarationSources, FieldDescriptor, FieldTarget, GenerationError,
    Multiplicity, OutputCrate, Presence, ScalarKind, TypeKind,
};
use sf_typegen::schema_additions::{AddedType, Element, NumericKind, SchemaAdditions};
use std::collections::{BTreeMap, BTreeSet};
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

fn primitive(name: &str) -> Shape {
    Shape::Primitive(name.to_owned())
}

/// The descriptor of the field with the Rust name `field` of the type `owner`.
fn field_descriptor<'g>(generated: &'g Generated, owner: &str, field: &str) -> &'g FieldDescriptor {
    generated
        .descriptor(owner)
        .fields
        .iter()
        .find(|descriptor| descriptor.rust_name == field)
        .unwrap_or_else(|| panic!("{owner} has no field {field}"))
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
    one_element_named("extra", type_name)
}

/// The additions that add the element `name` of `type_name` to the declared `ZzWidget`.
fn one_element_named(name: &str, type_name: &str) -> SchemaAdditions {
    SchemaAdditions {
        elements: BTreeMap::from([("ZzWidget".to_owned(), vec![element(name, type_name)])]),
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
    assert_eq!(generated.shape("ZzGadget", "size"), primitive("i32"));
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
        primitive("Decimal"),
        "a required double"
    );
    assert_eq!(
        generated.shape("ZzWidget", "count"),
        primitive("f64"),
        "a declared number that no numeric kind covers"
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
fn an_added_enumeration_value_follows_the_declared_ones() {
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
fn an_added_element_the_type_declares_is_an_error_naming_both() {
    let error = generate_error_from(with(one_element_named("count", "string")));
    assert!(
        matches!(
            &error,
            GenerationError::Additions(AdditionsError::ElementAlreadyDeclared { owner, element })
                if owner == "ZzWidget" && element == "count"
        ),
        "{error:?}"
    );
}

#[test]
fn an_element_listed_twice_for_one_type_is_an_error() {
    let mut additions = one_element("string");
    additions
        .elements
        .get_mut("ZzWidget")
        .expect("the element")
        .push(element("extra", "string"));
    let error = generate_error_from(with(additions));
    assert!(
        matches!(
            &error,
            GenerationError::Additions(AdditionsError::ElementAlreadyDeclared { element, .. })
                if element == "extra"
        ),
        "{error:?}"
    );
}

#[test]
fn an_added_value_the_enumeration_has_is_an_error_naming_both() {
    let additions = SchemaAdditions {
        enum_values: BTreeMap::from([("ZzStatus".to_owned(), vec!["Open".to_owned()])]),
        ..SchemaAdditions::default()
    };
    let error = generate_error_from(with(additions));
    assert!(
        matches!(
            &error,
            GenerationError::Additions(AdditionsError::ValueAlreadyDeclared { name, value })
                if name == "ZzStatus" && value == "Open"
        ),
        "{error:?}"
    );
}

#[test]
fn a_value_listed_twice_for_one_enumeration_is_an_error() {
    let additions = SchemaAdditions {
        enum_values: BTreeMap::from([(
            "ZzStatus".to_owned(),
            vec!["New".to_owned(), "New".to_owned()],
        )]),
        ..SchemaAdditions::default()
    };
    assert!(matches!(
        generate_error_from(with(additions)),
        GenerationError::Additions(AdditionsError::ValueAlreadyDeclared { .. })
    ));
}

#[test]
fn an_added_enumeration_named_like_a_declared_string_alias_replaces_the_alias() {
    let generated = generated();
    assert_eq!(named(&generated.generation, "ZzKind").kind, TypeKind::Enum);
    assert_eq!(
        generated.enum_variants("ZzKind"),
        [("A".to_owned(), None), ("B".to_owned(), None)]
    );
    let kind = generated.path_of("ZzKind");
    assert_eq!(
        generated.shape("ZzGadget", "kind"),
        opt(crate::generated::ty(&kind)),
        "an added element"
    );
    assert_eq!(
        generated.shape("ZzNumbers", "kind_field"),
        opt(crate::generated::ty(&kind)),
        "a declared field"
    );
    assert_eq!(
        generated.shape("ZzNumbers", "kind_list"),
        opt(list(crate::generated::ty(&kind))),
        "a declared list"
    );
}

#[test]
fn an_added_enumeration_named_like_a_declared_non_alias_is_an_error() {
    let additions = SchemaAdditions {
        enums: BTreeMap::from([("ZzStatus".to_owned(), vec!["A".to_owned()])]),
        ..SchemaAdditions::default()
    };
    assert!(matches!(
        generate_error_from(with(additions)),
        GenerationError::Additions(AdditionsError::AlreadyDeclared { .. })
    ));
}

/// The kinds of the nine numeric fields of `owner`: each of `int`, `long` and `double` in the
/// required, the optional and the list shape, in that order.
fn numeric_shapes(generated: &Generated, owner: &str, prefix: &str) -> Vec<Shape> {
    let mut shapes = Vec::new();
    for kind in ["int", "long", "double"] {
        let one = format!("{kind}_required");
        let optional = format!("{kind}_optional");
        let many = format!("{kind}_list");
        shapes.push(generated.shape(owner, &format!("{prefix}{one}")));
        shapes.push(generated.shape(owner, &format!("{prefix}{optional}")));
        shapes.push(generated.shape(owner, &format!("{prefix}{many}")));
    }
    shapes
}

fn expected_numeric_shapes() -> Vec<Shape> {
    ["i32", "i64", "Decimal"]
        .into_iter()
        .flat_map(|name| {
            [
                primitive(name),
                opt(primitive(name)),
                opt(list(primitive(name))),
            ]
        })
        .collect()
}

#[test]
fn a_declared_number_with_a_numeric_kind_is_written_as_that_kind_in_every_shape() {
    let generated = generated();
    assert_eq!(
        numeric_shapes(&generated, "ZzNumbers", ""),
        expected_numeric_shapes()
    );
}

#[test]
fn an_added_element_with_a_numeric_kind_is_written_as_that_kind_in_every_shape() {
    let generated = generated();
    assert_eq!(
        numeric_shapes(&generated, "ZzAddedNumbers", ""),
        expected_numeric_shapes()
    );
}

#[test]
fn a_declared_number_with_no_numeric_kind_stays_f64() {
    let generated = generated();
    assert_eq!(generated.shape("ZzNumbers", "plain"), primitive("f64"));
    assert_eq!(
        field_descriptor(&generated, "ZzNumbers", "plain").target,
        FieldTarget::Scalar(ScalarKind::Number)
    );
}

#[test]
fn the_descriptor_of_a_field_says_its_numeric_kind() {
    let generated = generated();
    let kinds = |owner: &str| -> Vec<FieldTarget> {
        ["int", "long", "double"]
            .into_iter()
            .flat_map(|kind| {
                ["required", "optional", "list"].map(|shape| format!("{kind}_{shape}"))
            })
            .map(|field| field_descriptor(&generated, owner, &field).target.clone())
            .collect()
    };
    let expected: Vec<FieldTarget> = [ScalarKind::Int, ScalarKind::Long, ScalarKind::Decimal]
        .into_iter()
        .flat_map(|kind| std::iter::repeat_n(FieldTarget::Scalar(kind), 3))
        .collect();
    assert_eq!(kinds("ZzNumbers"), expected);
    assert_eq!(kinds("ZzAddedNumbers"), expected);
    assert_eq!(
        field_descriptor(&generated, "ZzNumbers", "int_list").multiplicity,
        Multiplicity::List
    );
    assert_eq!(
        field_descriptor(&generated, "ZzNumbers", "int_optional").presence,
        Presence::Optional
    );
}

#[test]
fn the_generated_crate_re_exports_decimal_at_its_root() {
    let generated = generated();
    let lib = generated.lib();
    let exported = lib.items.iter().any(|item| match item {
        syn::Item::Use(item) => quote::ToTokens::to_token_stream(item)
            .to_string()
            .replace(' ', "")
            .contains("pubuserust_decimal::Decimal"),
        _ => false,
    });
    assert!(exported);
}

#[test]
fn an_element_the_declarations_have_as_one_value_is_a_list_when_the_additions_say_so() {
    let generated = generated();
    assert_eq!(generated.shape("ZzNumbers", "listed"), list(string()));
    assert_eq!(
        generated.shape("ZzNumbers", "listed_optional"),
        opt(list(string()))
    );
    let descriptor = field_descriptor(&generated, "ZzNumbers", "listed");
    assert_eq!(descriptor.multiplicity, Multiplicity::List);
    assert_eq!(descriptor.presence, Presence::Required);
    assert_eq!(descriptor.target, FieldTarget::Scalar(ScalarKind::String));
}

#[test]
fn a_list_of_an_untyped_element_is_a_list_of_values() {
    let generated = generated();
    assert_eq!(
        generated.shape("ZzNumbers", "untyped_list"),
        list(Shape::Value)
    );
    let descriptor = field_descriptor(&generated, "ZzNumbers", "untyped_list");
    assert_eq!(descriptor.multiplicity, Multiplicity::List);
    assert_eq!(descriptor.target, FieldTarget::Untyped);
}

#[test]
fn a_numeric_kind_for_an_element_the_type_does_not_declare_is_an_error() {
    let mut additions = additions();
    additions.numbers.insert(
        "ZzNumbers".to_owned(),
        BTreeMap::from([("nowhere".to_owned(), NumericKind::Int)]),
    );
    let error = generate_error_from(with(additions));
    assert!(
        matches!(
            &error,
            GenerationError::Additions(AdditionsError::NotANumber { owner, element })
                if owner == "ZzNumbers" && element == "nowhere"
        ),
        "{error:?}"
    );
}

#[test]
fn a_numeric_kind_for_an_element_that_is_not_a_number_is_an_error() {
    let mut additions = additions();
    additions.numbers.insert(
        "ZzNumbers".to_owned(),
        BTreeMap::from([("listed".to_owned(), NumericKind::Int)]),
    );
    assert!(matches!(
        generate_error_from(with(additions)),
        GenerationError::Additions(AdditionsError::NotANumber { .. })
    ));
}

#[test]
fn a_list_for_an_element_the_type_does_not_declare_is_an_error() {
    let mut additions = additions();
    additions.lists.insert(
        "ZzNumbers".to_owned(),
        BTreeSet::from(["nowhere".to_owned()]),
    );
    let error = generate_error_from(with(additions));
    assert!(
        matches!(
            &error,
            GenerationError::Additions(AdditionsError::NotAnElement { owner, element })
                if owner == "ZzNumbers" && element == "nowhere"
        ),
        "{error:?}"
    );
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
    let without_retyping = SchemaAdditions {
        numbers: BTreeMap::new(),
        lists: BTreeMap::new(),
        ..additions()
    };
    let after = with(without_retyping)
        .generate(&OutputCrate::new(some.path()))
        .expect("generating with additions");
    let retyped_by_an_enumeration = [("ZzNumbers", "kindField"), ("ZzNumbers", "kindList")];
    for old in &before.types {
        let new = after
            .types
            .iter()
            .find(|t| t.rust_name == old.rust_name)
            .expect("a declared type is still generated");
        assert_eq!(new.salesforce_name, old.salesforce_name);
        assert!(
            new.fields.len() >= old.fields.len(),
            "{}: no declared field is dropped",
            old.rust_name
        );
        for (old_field, new_field) in old.fields.iter().zip(&new.fields) {
            let retyped = retyped_by_an_enumeration
                .contains(&(old.rust_name.as_str(), old_field.wire_name.as_str()));
            if retyped {
                assert!(
                    matches!(new_field.target, FieldTarget::Type(_)),
                    "{}.{}: typed by the enumeration",
                    old.rust_name,
                    old_field.wire_name
                );
                assert_eq!(
                    (
                        &new_field.rust_name,
                        &new_field.wire_name,
                        new_field.presence,
                        new_field.multiplicity
                    ),
                    (
                        &old_field.rust_name,
                        &old_field.wire_name,
                        old_field.presence,
                        old_field.multiplicity
                    ),
                );
            } else {
                assert_eq!(
                    new_field, old_field,
                    "{}: the declared fields come first and are unchanged",
                    old.rust_name
                );
            }
        }
    }
}
