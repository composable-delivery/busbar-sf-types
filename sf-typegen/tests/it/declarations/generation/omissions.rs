//! `DeclarationSources::with_omissions`: what the generator writes for the entries of an
//! omissions file, and the checks that refuse an entry, on the fixture
//! `tests/fixtures/additions/` (`metadata.d.ts` and `additions.json`). The corrections that
//! only make an element optional are also checked on `tests/fixtures/omission_corrections/`.

use crate::error_chains::chain;
use crate::generated::{
    fixture, fixture_source, generate_error_from, generate_from, list, named, opt, package,
    sources, Generated, Shape,
};
use sf_typegen::declarations::{
    DeclarationSource, DeclarationSources, FieldTarget, GenerationError, OmissionsError,
    OutputCrate, TypeKind,
};
use sf_typegen::schema_additions::{Omissions, OmissionsReadError, SchemaAdditions};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// One entry of every kind.
const EVERY_KIND: &str = r#"
[[type]]
name = "ZzOmitted"
base = "Metadata"
evidence = "a fixture"

[[type.element]]
name = "size"
type = "int"
optional = false
list = false

[[type.element]]
name = "mode"
type = "ZzOmittedMode"
optional = true
list = false

[[type.element]]
name = "flag"
type = "boolean"
optional = true
list = false

[[type]]
name = "ZzOmittedPart"
evidence = "a fixture"

[[type.element]]
name = "note"
type = "string"
optional = true
list = false

[[element]]
on = "ZzWidget"
name = "flags"
type = "boolean"
optional = true
list = true
evidence = "a fixture"

[[element]]
on = "ZzWidget"
name = "partner"
type = "ZzOmitted"
optional = false
list = false
evidence = "a fixture"

[[enum]]
name = "ZzOmittedMode"
values = ["Fast", "Slow"]
evidence = "a fixture"

[[enum_value]]
enum = "ZzStatus"
value = "Archived"
evidence = "a fixture"
"#;

fn omissions(toml: &str) -> Omissions {
    Omissions::from_toml(toml).unwrap_or_else(|error| panic!("omissions: {error}"))
}

fn declared() -> DeclarationSources {
    sources([fixture_source("additions")])
}

fn additions() -> SchemaAdditions {
    let text = fs::read_to_string(fixture("additions").join("additions.json"))
        .expect("the additions fixture");
    SchemaAdditions::from_json(&text).expect("the additions fixture is an additions file")
}

fn generated() -> Generated {
    generate_from(declared().with_omissions(omissions(EVERY_KIND)))
}

/// The error of omissions merged into the declarations.
fn refused(toml: &str) -> OmissionsError {
    refused_by(declared(), toml)
}

/// The error of omissions merged after the additions of the fixture.
fn refused_after_additions(toml: &str) -> OmissionsError {
    refused_by(declared().with_additions(additions()), toml)
}

fn refused_by(sources: DeclarationSources, toml: &str) -> OmissionsError {
    match generate_error_from(sources.with_omissions(omissions(toml))) {
        GenerationError::Omissions(error) => error,
        other => panic!("not an omissions error: {other:?}"),
    }
}

/// An element entry on `on`.
fn element(on: &str, name: &str, type_name: &str) -> String {
    format!(
        "[[element]]\non = \"{on}\"\nname = \"{name}\"\ntype = \"{type_name}\"\noptional = true\nlist = false\nevidence = \"a fixture\"\n"
    )
}

fn primitive(name: &str) -> Shape {
    Shape::Primitive(name.to_owned())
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
fn an_omitted_type_with_a_base_that_reaches_metadata_is_a_component() {
    let generated = generated();
    let omitted = named(&generated.generation, "ZzOmitted");
    assert_eq!(omitted.kind, TypeKind::MetadataComponent);
    assert!(generated.implements("ZzOmitted", "MetadataType"));
    assert_eq!(
        generated.field_names("ZzOmitted"),
        ["full_name", "size", "mode", "flag"]
    );
    assert_eq!(generated.shape("ZzOmitted", "size"), primitive("i32"));
    assert_eq!(generated.shape("ZzOmitted", "flag"), opt(primitive("bool")));
}

#[test]
fn an_omitted_type_with_no_base_is_a_nested_value_type() {
    let generated = generated();
    assert_eq!(
        named(&generated.generation, "ZzOmittedPart").kind,
        TypeKind::NestedValue
    );
    assert_eq!(generated.field_names("ZzOmittedPart"), ["note"]);
}

#[test]
fn an_omitted_element_follows_the_members_the_type_has() {
    let generated = generated();
    assert_eq!(
        generated.field_names("ZzWidget"),
        [
            "full_name",
            "count",
            "declared_list",
            "declared_optional",
            "status",
            "flags",
            "partner"
        ]
    );
    assert_eq!(
        generated.shape("ZzWidget", "flags"),
        opt(list(primitive("bool")))
    );
    assert_eq!(
        generated.shape("ZzWidget", "partner"),
        crate::generated::ty(&generated.path_of("ZzOmitted"))
    );
}

#[test]
fn an_omitted_enumeration_is_a_generated_enum_with_its_values_in_order() {
    let generated = generated();
    assert_eq!(
        named(&generated.generation, "ZzOmittedMode").kind,
        TypeKind::Enum
    );
    assert_eq!(
        generated.enum_variants("ZzOmittedMode"),
        [("Fast".to_owned(), None), ("Slow".to_owned(), None)]
    );
    assert_eq!(
        generated.shape("ZzOmitted", "mode"),
        opt(crate::generated::ty(&generated.path_of("ZzOmittedMode")))
    );
}

#[test]
fn an_omitted_enumeration_value_follows_the_declared_ones() {
    assert_eq!(
        generated().enum_variants("ZzStatus"),
        [
            ("Open".to_owned(), None),
            ("Closed".to_owned(), None),
            ("Archived".to_owned(), None)
        ]
    );
}

#[test]
fn omissions_are_merged_after_the_additions_and_see_what_they_declare() {
    let text = format!(
        "{}\n{}",
        element("ZzGadget", "extra", "ZzMode"),
        r#"[[enum_value]]
enum = "ZzMode"
value = "Medium"
evidence = "a fixture"
"#
    );
    let generated = generate_from(
        declared()
            .with_additions(additions())
            .with_omissions(omissions(&text)),
    );
    assert_eq!(
        generated.field_names("ZzGadget").last().map(String::as_str),
        Some("extra")
    );
    assert_eq!(
        generated.enum_variants("ZzMode"),
        [
            ("Fast".to_owned(), None),
            ("Slow".to_owned(), None),
            ("Medium".to_owned(), None)
        ]
    );
}

#[test]
fn additions_and_omissions_that_bind_one_declared_name_for_one_file_bind_it_to_one_declaration() {
    let first_additions = SchemaAdditions {
        elements: BTreeMap::from([(
            "ZzWidget".to_owned(),
            vec![sf_typegen::schema_additions::Element {
                name: "first".to_owned(),
                type_name: "ZzStatus".to_owned(),
                optional: true,
                list: false,
            }],
        )]),
        ..SchemaAdditions::default()
    };
    let generated = generate_from(
        declared()
            .with_additions(first_additions)
            .with_omissions(omissions(&element("ZzWidget", "second", "ZzStatus"))),
    );
    let fields = generated.field_names("ZzWidget");
    assert_eq!(&fields[fields.len() - 2..], ["first", "second"]);
    let descriptor = |name: &str| {
        generated
            .descriptor("ZzWidget")
            .fields
            .iter()
            .find(|field| field.rust_name == name)
            .map(|field| field.target.clone())
    };
    assert!(descriptor("first").is_some());
    assert_eq!(descriptor("first"), descriptor("second"));
}

#[test]
fn with_empty_omissions_the_output_is_byte_identical_to_none() {
    let none = tempfile::tempdir().expect("a temporary output directory");
    let empty = tempfile::tempdir().expect("a temporary output directory");
    declared()
        .generate(&OutputCrate::new(none.path()))
        .expect("generating without omissions");
    declared()
        .with_omissions(Omissions::default())
        .generate(&OutputCrate::new(empty.path()))
        .expect("generating with empty omissions");
    assert_eq!(files(none.path()), files(empty.path()));
}

#[test]
fn a_type_the_declarations_have_is_no_longer_an_omission() {
    let error = refused("[[type]]\nname = \"ZzWidget\"\nevidence = \"a fixture\"\n");
    assert_eq!(
        error,
        OmissionsError::NoLongerAnOmission {
            entry: "type `ZzWidget`".to_owned()
        }
    );
    let message = error.to_string();
    assert!(message.contains("ZzWidget"), "{message}");
    assert!(message.contains("no longer an omission"), "{message}");
    assert!(message.contains("remove"), "{message}");
}

#[test]
fn a_type_the_additions_have_is_no_longer_an_omission() {
    assert_eq!(
        refused_after_additions("[[type]]\nname = \"ZzGadget\"\nevidence = \"a fixture\"\n"),
        OmissionsError::NoLongerAnOmission {
            entry: "type `ZzGadget`".to_owned()
        }
    );
}

#[test]
fn an_element_the_declarations_have_is_no_longer_an_omission() {
    let error = refused(&element("ZzWidget", "count", "int"));
    assert_eq!(
        error,
        OmissionsError::NoLongerAnOmission {
            entry: "element `ZzWidget.count`".to_owned()
        }
    );
    assert!(error.to_string().contains("ZzWidget.count"), "{error}");
}

#[test]
fn an_element_the_additions_have_is_no_longer_an_omission() {
    assert_eq!(
        refused_after_additions(&element("ZzWidget", "tags", "string")),
        OmissionsError::NoLongerAnOmission {
            entry: "element `ZzWidget.tags`".to_owned()
        }
    );
}

#[test]
fn an_element_named_like_an_element_of_another_type_is_not_a_duplicate() {
    let generated =
        generate_from(declared().with_omissions(omissions(&element("ZzNumbers", "count", "int"))));
    assert_eq!(generated.shape("ZzNumbers", "count"), opt(primitive("i32")));
}

#[test]
fn an_enumeration_the_declarations_have_is_no_longer_an_omission() {
    assert_eq!(
        refused("[[enum]]\nname = \"ZzStatus\"\nvalues = [\"A\"]\nevidence = \"a fixture\"\n"),
        OmissionsError::NoLongerAnOmission {
            entry: "enumeration `ZzStatus`".to_owned()
        }
    );
}

#[test]
fn an_enumeration_the_additions_have_is_no_longer_an_omission() {
    assert_eq!(
        refused_after_additions(
            "[[enum]]\nname = \"ZzMode\"\nvalues = [\"A\"]\nevidence = \"a fixture\"\n"
        ),
        OmissionsError::NoLongerAnOmission {
            entry: "enumeration `ZzMode`".to_owned()
        }
    );
}

#[test]
fn a_value_the_declarations_have_is_no_longer_an_omission() {
    let error = refused(
        "[[enum_value]]\nenum = \"ZzStatus\"\nvalue = \"Open\"\nevidence = \"a fixture\"\n",
    );
    assert_eq!(
        error,
        OmissionsError::NoLongerAnOmission {
            entry: "value `ZzStatus.Open`".to_owned()
        }
    );
    assert!(error.to_string().contains("ZzStatus.Open"), "{error}");
}

#[test]
fn a_value_the_additions_have_is_no_longer_an_omission() {
    assert_eq!(
        refused_after_additions(
            "[[enum_value]]\nenum = \"ZzStatus\"\nvalue = \"Pending\"\nevidence = \"a fixture\"\n"
        ),
        OmissionsError::NoLongerAnOmission {
            entry: "value `ZzStatus.Pending`".to_owned()
        }
    );
}

#[test]
fn an_element_on_a_type_nothing_declares_is_an_error() {
    let error = refused(&element("ZzNowhere", "x", "string"));
    assert_eq!(
        error,
        OmissionsError::NotDeclared {
            entry: "element `ZzNowhere.x`".to_owned(),
            name: "ZzNowhere".to_owned()
        }
    );
    assert!(error.to_string().contains("ZzNowhere.x"), "{error}");
}

#[test]
fn a_value_on_an_enumeration_nothing_declares_is_an_error() {
    let error =
        refused("[[enum_value]]\nenum = \"ZzNowhere\"\nvalue = \"a\"\nevidence = \"a fixture\"\n");
    assert_eq!(
        error,
        OmissionsError::NotDeclared {
            entry: "value `ZzNowhere.a`".to_owned(),
            name: "ZzNowhere".to_owned()
        }
    );
}

#[test]
fn a_base_nothing_declares_is_an_error() {
    let error =
        refused("[[type]]\nname = \"ZzNew\"\nbase = \"ZzNoBase\"\nevidence = \"a fixture\"\n");
    assert_eq!(
        error,
        OmissionsError::NotDeclared {
            entry: "type `ZzNew`".to_owned(),
            name: "ZzNoBase".to_owned()
        }
    );
}

#[test]
fn an_element_of_a_type_nothing_declares_is_an_error_that_names_the_entry() {
    let error = refused(&element("ZzWidget", "extra", "ZzNoType"));
    assert_eq!(
        error,
        OmissionsError::UnknownTypeName {
            entry: "element `ZzWidget.extra`".to_owned(),
            element: "extra".to_owned(),
            type_name: "ZzNoType".to_owned()
        }
    );
    assert!(error.to_string().contains("ZzWidget.extra"), "{error}");
}

#[test]
fn an_element_of_an_omitted_type_of_a_type_nothing_declares_is_an_error_that_names_the_entry() {
    let text = "[[type]]\nname = \"ZzNew\"\nevidence = \"a fixture\"\n\n[[type.element]]\nname = \"part\"\ntype = \"ZzNoType\"\noptional = true\nlist = false\n";
    assert_eq!(
        refused(text),
        OmissionsError::UnknownTypeName {
            entry: "type `ZzNew`".to_owned(),
            element: "part".to_owned(),
            type_name: "ZzNoType".to_owned()
        }
    );
}

#[test]
fn a_scalar_with_no_mapping_is_an_error_that_names_the_entry() {
    assert_eq!(
        refused(&element("ZzWidget", "extra", "decimal")),
        OmissionsError::UnsupportedScalar {
            entry: "element `ZzWidget.extra`".to_owned(),
            element: "extra".to_owned(),
            type_name: "decimal".to_owned()
        }
    );
}

#[test]
fn an_element_on_an_enumeration_is_an_error_that_names_the_entry() {
    assert_eq!(
        refused(&element("ZzStatus", "x", "string")),
        OmissionsError::WrongKind {
            entry: "element `ZzStatus.x`".to_owned(),
            name: "ZzStatus".to_owned(),
            expected: "a struct"
        }
    );
}

#[test]
fn a_value_on_a_struct_is_an_error_that_names_the_entry() {
    assert_eq!(
        refused("[[enum_value]]\nenum = \"ZzWidget\"\nvalue = \"a\"\nevidence = \"a fixture\"\n"),
        OmissionsError::WrongKind {
            entry: "value `ZzWidget.a`".to_owned(),
            name: "ZzWidget".to_owned(),
            expected: "an enumeration"
        }
    );
}

#[test]
fn an_enumeration_with_no_values_is_an_error_that_names_the_entry() {
    assert_eq!(
        refused("[[enum]]\nname = \"ZzNew\"\nvalues = []\nevidence = \"a fixture\"\n"),
        OmissionsError::NoValues {
            entry: "enumeration `ZzNew`".to_owned()
        }
    );
}

#[test]
fn an_entry_given_twice_is_an_error_that_names_it() {
    let text = format!(
        "{}\n{}",
        element("ZzWidget", "extra", "string"),
        element("ZzWidget", "extra", "boolean")
    );
    assert_eq!(
        refused(&text),
        OmissionsError::Repeated {
            entry: "element `ZzWidget.extra`".to_owned()
        }
    );
}

#[test]
fn an_entry_without_evidence_is_refused_when_the_file_is_read() {
    let text = "[[element]]\non = \"ZzWidget\"\nname = \"extra\"\ntype = \"string\"\noptional = true\nlist = false\n";
    let error = Omissions::from_toml(text).expect_err("no evidence");
    assert!(
        matches!(&error, OmissionsReadError::NoEvidence { entry } if entry == "element `ZzWidget.extra`"),
        "{error:?}"
    );
    assert!(error.to_string().contains("ZzWidget.extra"), "{error}");
}

#[test]
fn an_entry_with_empty_evidence_is_refused_when_the_file_is_read() {
    for evidence in ["", "   "] {
        let text = format!(
            "[[enum_value]]\nenum = \"ZzStatus\"\nvalue = \"Archived\"\nevidence = \"{evidence}\"\n"
        );
        let error = Omissions::from_toml(&text).expect_err("empty evidence");
        assert!(
            matches!(&error, OmissionsReadError::NoEvidence { entry } if entry == "value `ZzStatus.Archived`"),
            "{error:?}"
        );
    }
}

#[test]
fn an_entry_without_evidence_is_refused_when_the_omissions_are_merged() {
    let mut omissions = omissions(&element("ZzWidget", "extra", "string"));
    omissions.elements[0].evidence.clear();
    let error = generate_error_from(declared().with_omissions(omissions));
    assert!(
        matches!(
            &error,
            GenerationError::Omissions(OmissionsError::NoEvidence { entry })
                if entry == "element `ZzWidget.extra`"
        ),
        "{error:?}"
    );
}

#[test]
fn an_unknown_key_is_refused_when_the_file_is_read() {
    let texts = [
        "[[element]]\non = \"ZzWidget\"\nname = \"extra\"\ntype = \"string\"\noptional = true\nlist = false\nevidence = \"a fixture\"\nnote = \"x\"\n",
        "[[element]]\nstray = \"x\"\n",
        "stray = 1\n",
    ];
    for text in texts {
        let error = Omissions::from_toml(text).expect_err("an unknown key");
        assert!(matches!(error, OmissionsReadError::Toml(_)), "{error:?}");
    }
}

#[test]
fn an_element_with_a_missing_fact_is_refused_when_the_file_is_read() {
    let text = "[[element]]\non = \"ZzWidget\"\nname = \"extra\"\ntype = \"string\"\nlist = false\nevidence = \"a fixture\"\n";
    let error = Omissions::from_toml(text).expect_err("no optional");
    assert!(chain(&error).contains("optional"), "{}", chain(&error));
}

/// A type with two attributes and an element, which is held by `ZzWidget`.
const WITH_ATTRIBUTES: &str = r#"
[[type]]
name = "ZzTagged"
evidence = "a fixture"

[[type.attribute]]
name = "id"
type = "string"
optional = false

[[type.attribute]]
name = "note"
type = "string"
optional = true

[[type.element]]
name = "body"
type = "string"
optional = true
list = false

[[element]]
on = "ZzWidget"
name = "tagged"
type = "ZzTagged"
optional = true
list = true
evidence = "a fixture"
"#;

/// The type text of `type_name`, which is held as an attribute of `ZzTagged`.
fn attribute_of_type(type_name: &str) -> String {
    format!(
        "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = \"id\"\ntype = \"{type_name}\"\noptional = true\n"
    )
}

#[test]
fn an_attribute_member_is_a_field_that_serde_names_with_an_at_sign_and_that_comes_first() {
    let generated = generate_from(declared().with_omissions(omissions(WITH_ATTRIBUTES)));
    assert_eq!(generated.field_names("ZzTagged"), ["id", "note", "body"]);
    assert_eq!(generated.shape("ZzTagged", "id"), primitive("String"));
    assert_eq!(
        generated.shape("ZzTagged", "note"),
        opt(primitive("String"))
    );
    assert_eq!(
        generated.serde_names("ZzTagged"),
        [
            ("id".to_owned(), Some("@id".to_owned())),
            ("note".to_owned(), Some("@note".to_owned())),
            ("body".to_owned(), Some("body".to_owned())),
        ]
    );
    assert_eq!(
        generated.shape("ZzWidget", "tagged"),
        opt(list(crate::generated::ty(&generated.path_of("ZzTagged"))))
    );
}

#[test]
fn the_descriptor_of_an_attribute_member_names_it_with_an_at_sign() {
    let generated = generate_from(declared().with_omissions(omissions(WITH_ATTRIBUTES)));
    let wire_names: Vec<&str> = generated
        .descriptor("ZzTagged")
        .fields
        .iter()
        .map(|field| field.wire_name.as_str())
        .collect();
    assert_eq!(wire_names, ["@id", "@note", "body"]);
}

#[test]
fn a_type_with_attributes_says_so_in_its_documentation() {
    let generated = generate_from(declared().with_omissions(omissions(WITH_ATTRIBUTES)));
    let documentation: String = generated
        .struct_named("ZzTagged")
        .1
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"))
        .map(|attribute| quote::ToTokens::to_token_stream(attribute).to_string())
        .collect();
    assert!(documentation.contains("`@id`"), "{documentation}");
    assert!(documentation.contains("`@note`"), "{documentation}");
    assert!(documentation.contains("JSON"), "{documentation}");
}

/// A type with the attribute `id` and the element `id`, which `ZzWidget` holds.
const ATTRIBUTE_AND_ELEMENT_OF_ONE_NAME: &str = r#"
[[type]]
name = "ZzTagged"
evidence = "a fixture"

[[type.attribute]]
name = "id"
type = "string"
optional = false

[[type.element]]
name = "id"
type = "string"
optional = true
list = false

[[element]]
on = "ZzWidget"
name = "tagged"
type = "ZzTagged"
optional = true
list = false
evidence = "a fixture"
"#;

#[test]
fn an_attribute_and_an_element_of_one_name_are_two_fields_of_the_type() {
    let generated =
        generate_from(declared().with_omissions(omissions(ATTRIBUTE_AND_ELEMENT_OF_ONE_NAME)));
    assert_eq!(
        generated.serde_names("ZzTagged"),
        [
            ("id".to_owned(), Some("@id".to_owned())),
            ("id_2".to_owned(), Some("id".to_owned())),
        ]
    );
    assert_eq!(generated.shape("ZzTagged", "id"), primitive("String"));
    assert_eq!(
        generated.shape("ZzTagged", "id_2"),
        opt(primitive("String"))
    );
    let wire_names: Vec<String> = generated
        .descriptor("ZzTagged")
        .fields
        .iter()
        .map(|field| field.wire_name.clone())
        .collect();
    assert_eq!(wire_names, ["@id", "id"]);
}

#[test]
fn an_attribute_and_an_element_of_one_name_compile_in_the_generated_crate() {
    let krate = super::generated_crate::fixture_crate_with_omissions(
        "buildable_crate/declarations",
        omissions(
            r#"
[[type]]
name = "ZzTagged"
evidence = "a fixture"

[[type.attribute]]
name = "id"
type = "string"
optional = false

[[type.element]]
name = "id"
type = "string"
optional = true
list = false

[[element]]
on = "ApexCycle"
name = "tagged"
type = "ZzTagged"
optional = true
list = false
evidence = "a fixture"
"#,
        ),
    );
    super::generated_crate::cargo_check(&krate, "all-types,api-versions,scratch-org-requirements");
}

#[test]
fn two_names_that_make_one_rust_field_name_are_two_distinct_fields() {
    let text = "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = \"fooBar\"\ntype = \"string\"\noptional = false\n\n[[type.element]]\nname = \"foo_bar\"\ntype = \"string\"\noptional = true\nlist = false\n";
    let generated = generate_from(declared().with_omissions(omissions(text)));
    assert_eq!(generated.field_names("ZzTagged"), ["foo_bar", "foo_bar_2"]);
}

/// A type with an attribute named `attribute` and an element named `element`.
fn names(attribute: &str, element: &str) -> String {
    format!(
        "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = {attribute:?}\ntype = \"string\"\noptional = false\n\n[[type.element]]\nname = {element:?}\ntype = \"string\"\noptional = true\nlist = false\n"
    )
}

/// Names that are not XML NCNames: a colon, a space, a quote, `=`, a leading digit or hyphen,
/// and nothing.
const NOT_XML_NAMES: [&str; 8] = ["a:b", "a b", "a\"b", "a=b", "1a", "-a", "", "a<b"];

#[test]
fn an_attribute_or_element_name_that_is_not_an_xml_name_is_an_error_that_names_the_entry() {
    for name in NOT_XML_NAMES {
        assert_eq!(
            refused(&names(name, "ok")),
            OmissionsError::InvalidXmlName {
                entry: "type `ZzTagged`".to_owned(),
                kind: "attribute",
                name: name.to_owned()
            },
            "attribute {name:?}"
        );
        assert_eq!(
            refused(&names("ok", name)),
            OmissionsError::InvalidXmlName {
                entry: "type `ZzTagged`".to_owned(),
                kind: "element",
                name: name.to_owned()
            },
            "element {name:?}"
        );
        assert_eq!(
            refused(&element("ZzWidget", "ok", "string").replace("\"ok\"", &format!("{name:?}"))),
            OmissionsError::InvalidXmlName {
                entry: format!("element `ZzWidget.{name}`"),
                kind: "element",
                name: name.to_owned()
            },
            "[[element]] {name:?}"
        );
        let text = correction("string", "int")
            .replace("name = \"declaredOptional\"", &format!("name = {name:?}"));
        assert_eq!(
            refused(&text),
            OmissionsError::InvalidXmlName {
                entry: format!("correction `ZzWidget.{name}`"),
                kind: "element",
                name: name.to_owned()
            },
            "[[correction]] {name:?}"
        );
    }
}

/// Names that XML reserves: `xmlns`, and every name that begins with `xml` in any letter case.
const RESERVED_XML_NAMES: [&str; 5] = ["xmlns", "xml", "xmlFoo", "XMLns", "Xml1"];

#[test]
fn a_reserved_name_is_refused_wherever_it_names_an_element_or_an_attribute() {
    for name in RESERVED_XML_NAMES {
        let expected = |entry: String, kind: &'static str| OmissionsError::InvalidXmlName {
            entry,
            kind,
            name: name.to_owned(),
        };
        assert_eq!(
            refused(&names(name, "ok")),
            expected("type `ZzTagged`".to_owned(), "attribute"),
            "attribute {name:?}"
        );
        assert_eq!(
            refused(&names("ok", name)),
            expected("type `ZzTagged`".to_owned(), "element"),
            "element {name:?}"
        );
        assert_eq!(
            refused(&element("ZzWidget", "ok", "string").replace("\"ok\"", &format!("{name:?}"))),
            expected(format!("element `ZzWidget.{name}`"), "element"),
            "[[element]] {name:?}"
        );
        let text = correction("string", "int")
            .replace("name = \"declaredOptional\"", &format!("name = {name:?}"));
        assert_eq!(
            refused(&text),
            expected(format!("correction `ZzWidget.{name}`"), "element"),
            "[[correction]] {name:?}"
        );
    }
}

#[test]
fn a_type_name_that_is_not_an_xml_name_is_refused_because_it_is_a_root_element() {
    for name in NOT_XML_NAMES.into_iter().chain(RESERVED_XML_NAMES) {
        let text = format!("[[type]]\nname = {name:?}\nevidence = \"a fixture\"\n");
        assert_eq!(
            refused(&text),
            OmissionsError::InvalidXmlName {
                entry: format!("type `{name}`"),
                kind: "root element",
                name: name.to_owned()
            },
            "type {name:?}"
        );
    }
}

#[test]
fn names_with_letters_digits_underscore_dot_and_hyphen_are_accepted() {
    let generated =
        generate_from(declared().with_omissions(omissions(&names("_a.b-c9", "Zed_1.x-y"))));
    assert_eq!(generated.field_names("ZzTagged").len(), 2);
}

#[test]
fn an_attribute_given_twice_is_an_error_that_names_it() {
    let text = format!(
        "{}\n[[type.attribute]]\nname = \"id\"\ntype = \"string\"\noptional = true\n",
        attribute_of_type("string")
    );
    assert_eq!(
        refused(&text),
        OmissionsError::Repeated {
            entry: "attribute `ZzTagged.id`".to_owned()
        }
    );
}

#[test]
fn an_attribute_that_is_not_text_is_an_error_that_names_the_entry() {
    for type_name in ["int", "boolean", "ZzStatus", "ZzOmitted", "decimal"] {
        assert_eq!(
            refused(&attribute_of_type(type_name)),
            OmissionsError::AttributeNotText {
                entry: "type `ZzTagged`".to_owned(),
                attribute: "id".to_owned(),
                type_name: type_name.to_owned()
            },
            "{type_name}"
        );
    }
}

#[test]
fn an_attribute_of_each_string_scalar_is_accepted() {
    for type_name in [
        "string",
        "anyURI",
        "base64Binary",
        "date",
        "dateTime",
        "time",
    ] {
        let generated =
            generate_from(declared().with_omissions(omissions(&attribute_of_type(type_name))));
        assert_eq!(
            generated.shape("ZzTagged", "id"),
            opt(primitive("String")),
            "{type_name}"
        );
    }
}

#[test]
fn a_type_with_attributes_and_a_base_is_an_error_that_names_the_entry() {
    let text = "[[type]]\nname = \"ZzTagged\"\nbase = \"Metadata\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = \"id\"\ntype = \"string\"\noptional = true\n";
    assert_eq!(
        refused(text),
        OmissionsError::AttributesWithBase {
            entry: "type `ZzTagged`".to_owned()
        }
    );
}

#[test]
fn an_attribute_with_a_missing_fact_or_an_unknown_key_is_refused_when_the_file_is_read() {
    let missing = "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = \"id\"\ntype = \"string\"\n";
    let error = Omissions::from_toml(missing).expect_err("no optional");
    assert!(chain(&error).contains("optional"), "{}", chain(&error));
    let unknown = "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n\n[[type.attribute]]\nname = \"id\"\ntype = \"string\"\noptional = true\nlist = true\n";
    assert!(matches!(
        Omissions::from_toml(unknown),
        Err(OmissionsReadError::Toml(_))
    ));
}

/// An attribute entry on `on`.
fn declared_attribute(on: &str, name: &str, type_name: &str) -> String {
    format!(
        "[[attribute]]\non = \"{on}\"\nname = \"{name}\"\ntype = \"{type_name}\"\noptional = true\nevidence = \"a fixture\"\n"
    )
}

/// Two attributes of the declared type `ZzWidget`, which extends `Metadata`.
fn attributes_of_a_declared_type() -> String {
    format!(
        "{}\n{}",
        declared_attribute("ZzWidget", "fqn", "string"),
        declared_attribute("ZzWidget", "tag", "string")
    )
}

#[test]
fn an_attribute_of_a_declared_type_comes_before_the_fields_of_its_base() {
    let generated =
        generate_from(declared().with_omissions(omissions(&attributes_of_a_declared_type())));
    assert_eq!(
        generated.field_names("ZzWidget"),
        [
            "fqn",
            "tag",
            "full_name",
            "count",
            "declared_list",
            "declared_optional",
            "status"
        ]
    );
    assert_eq!(generated.shape("ZzWidget", "fqn"), opt(primitive("String")));
    let serde_names = generated.serde_names("ZzWidget");
    assert_eq!(
        serde_names[..3],
        [
            ("fqn".to_owned(), Some("@fqn".to_owned())),
            ("tag".to_owned(), Some("@tag".to_owned())),
            ("full_name".to_owned(), Some("fullName".to_owned())),
        ]
    );
}

#[test]
fn the_descriptor_of_an_attribute_of_a_declared_type_names_it_with_an_at_sign() {
    let generated =
        generate_from(declared().with_omissions(omissions(&attributes_of_a_declared_type())));
    let wire_names: Vec<&str> = generated
        .descriptor("ZzWidget")
        .fields
        .iter()
        .map(|field| field.wire_name.as_str())
        .collect();
    assert_eq!(wire_names[..3], ["@fqn", "@tag", "fullName"]);
}

#[test]
fn an_attribute_of_a_declared_type_leaves_the_other_types_as_they_were() {
    let plain = generate_from(declared());
    let with =
        generate_from(declared().with_omissions(omissions(&attributes_of_a_declared_type())));
    assert_eq!(
        plain.field_names("ZzNumbers"),
        with.field_names("ZzNumbers")
    );
}

#[test]
fn an_attribute_of_a_declared_type_compiles_in_the_generated_crate() {
    let krate = super::generated_crate::fixture_crate_with_omissions(
        "buildable_crate/declarations",
        omissions(&declared_attribute("ApexCycle", "fqn", "string")),
    );
    super::generated_crate::cargo_check(&krate, "all-types,api-versions,scratch-org-requirements");
}

#[test]
fn an_attribute_of_a_type_nothing_declares_is_an_error_that_names_the_entry() {
    assert_eq!(
        refused(&declared_attribute("ZzMissing", "fqn", "string")),
        OmissionsError::NotDeclared {
            entry: "attribute `ZzMissing.fqn`".to_owned(),
            name: "ZzMissing".to_owned()
        }
    );
}

#[test]
fn an_attribute_of_a_declaration_that_is_not_a_struct_is_an_error() {
    assert_eq!(
        refused(&declared_attribute("ZzStatus", "fqn", "string")),
        OmissionsError::WrongKind {
            entry: "attribute `ZzStatus.fqn`".to_owned(),
            name: "ZzStatus".to_owned(),
            expected: "a struct"
        }
    );
}

#[test]
fn an_attribute_of_an_omitted_type_belongs_to_the_type_entry() {
    let text = format!(
        "{}\n{}",
        "[[type]]\nname = \"ZzTagged\"\nevidence = \"a fixture\"\n",
        declared_attribute("ZzTagged", "fqn", "string")
    );
    assert_eq!(
        refused(&text),
        OmissionsError::WrongKind {
            entry: "attribute `ZzTagged.fqn`".to_owned(),
            name: "ZzTagged".to_owned(),
            expected: "a type the sources declare, not an omitted one"
        }
    );
}

#[test]
fn an_attribute_of_a_declared_type_given_twice_is_an_error_that_names_it() {
    let text = format!(
        "{}\n{}",
        declared_attribute("ZzWidget", "fqn", "string"),
        declared_attribute("ZzWidget", "fqn", "string")
    );
    assert_eq!(
        refused(&text),
        OmissionsError::Repeated {
            entry: "attribute `ZzWidget.fqn`".to_owned()
        }
    );
}

#[test]
fn an_attribute_of_a_declared_type_that_is_not_text_is_an_error() {
    assert_eq!(
        refused(&declared_attribute("ZzWidget", "fqn", "int")),
        OmissionsError::AttributeNotText {
            entry: "attribute `ZzWidget.fqn`".to_owned(),
            attribute: "fqn".to_owned(),
            type_name: "int".to_owned()
        }
    );
}

#[test]
fn an_attribute_of_a_declared_type_with_a_name_that_is_not_an_xml_name_is_an_error() {
    assert_eq!(
        refused(&declared_attribute("ZzWidget", "a:b", "string")),
        OmissionsError::InvalidXmlName {
            entry: "attribute `ZzWidget.a:b`".to_owned(),
            kind: "attribute",
            name: "a:b".to_owned()
        }
    );
}

#[test]
fn an_attribute_of_a_declared_type_without_evidence_is_refused_when_the_file_is_read() {
    let text = declared_attribute("ZzWidget", "fqn", "string").replace("a fixture", " ");
    assert!(matches!(
        Omissions::from_toml(&text),
        Err(OmissionsReadError::NoEvidence { entry }) if entry == "attribute `ZzWidget.fqn`"
    ));
}

#[test]
fn an_attribute_of_a_declared_type_with_a_missing_fact_or_an_unknown_key_is_refused() {
    let missing = "[[attribute]]\non = \"ZzWidget\"\nname = \"fqn\"\ntype = \"string\"\nevidence = \"a fixture\"\n";
    let error = Omissions::from_toml(missing).expect_err("no optional");
    assert!(chain(&error).contains("optional"), "{}", chain(&error));
    let unknown = declared_attribute("ZzWidget", "fqn", "string") + "list = true\n";
    assert!(matches!(
        Omissions::from_toml(&unknown),
        Err(OmissionsReadError::Toml(_))
    ));
}

/// A correction of `ZzWidget.declaredOptional`, which the fixture declares as `string`.
fn correction(declared: &str, type_name: &str) -> String {
    format!(
        "[[correction]]\non = \"ZzWidget\"\nname = \"declaredOptional\"\ndeclared = \"{declared}\"\ntype = \"{type_name}\"\noptional = false\nlist = true\nevidence = \"a fixture\"\n"
    )
}

#[test]
fn a_correction_gives_a_declared_element_the_type_optionality_and_list_shape_of_the_entry() {
    let text = format!(
        "{}\n{}",
        correction("string", "ZzOmittedPart"),
        "[[type]]\nname = \"ZzOmittedPart\"\nevidence = \"a fixture\"\n"
    );
    let generated = generate_from(declared().with_omissions(omissions(&text)));
    assert_eq!(
        generated.shape("ZzWidget", "declared_optional"),
        list(crate::generated::ty(&generated.path_of("ZzOmittedPart")))
    );
    assert_eq!(
        generated.field_names("ZzWidget"),
        [
            "full_name",
            "count",
            "declared_list",
            "declared_optional",
            "status"
        ]
    );
}

#[test]
fn a_correction_to_a_scalar_and_to_a_declared_type_is_accepted() {
    let generated =
        generate_from(declared().with_omissions(omissions(&correction("string", "boolean"))));
    assert_eq!(
        generated.shape("ZzWidget", "declared_optional"),
        list(primitive("bool"))
    );
    let generated =
        generate_from(declared().with_omissions(omissions(&correction("string", "ZzStatus"))));
    assert_eq!(
        generated.shape("ZzWidget", "declared_optional"),
        list(crate::generated::ty(&generated.path_of("ZzStatus")))
    );
}

#[test]
fn a_correction_that_is_optional_and_not_a_list_gives_an_optional_field() {
    let text = correction("string", "int")
        .replace("optional = false", "optional = true")
        .replace("list = true", "list = false");
    let generated = generate_from(declared().with_omissions(omissions(&text)));
    assert_eq!(
        generated.shape("ZzWidget", "declared_optional"),
        opt(primitive("i32"))
    );
}

/// A correction that keeps the declared type `string` of `on.name` and makes it optional.
fn made_optional(on: &str, name: &str) -> String {
    format!(
        "[[correction]]\non = \"{on}\"\nname = \"{name}\"\ndeclared = \"string\"\ntype = \"string\"\noptional = true\nlist = false\nevidence = \"a fixture\"\n"
    )
}

#[test]
fn a_correction_that_keeps_the_type_makes_a_required_element_optional() {
    let generated = generate_from(declared());
    assert_eq!(generated.shape("ZzNumbers", "listed"), primitive("String"));
    let text = made_optional("ZzNumbers", "listed");
    assert_eq!(
        only_made_optional(declared(), &text),
        [("ZzNumbers".to_owned(), "listed".to_owned())]
    );
    let generated = generate_from(declared().with_omissions(omissions(&text)));
    assert_eq!(
        generated.shape("ZzNumbers", "listed"),
        opt(primitive("String"))
    );
}

#[test]
fn a_correction_that_only_makes_optional_is_refused_when_the_source_declares_it_optional() {
    let error = refused(&made_optional("ZzWidget", "declaredOptional"));
    assert_eq!(
        error,
        OmissionsError::AlreadyOptional {
            entry: "correction `ZzWidget.declaredOptional`".to_owned()
        }
    );
    assert!(error.to_string().contains("no longer needed"), "{error}");
}

/// The fixture `tests/fixtures/omission_corrections/`, whose `ZzOptions` declares a member in
/// each form a correction is compared with.
fn options() -> DeclarationSources {
    sources([fixture_source("omission_corrections")])
}

/// A correction of `ZzOptions.name` from `declared` to `type_name`, optional and not a list.
fn optional_correction(name: &str, declared: &str, type_name: &str) -> String {
    format!(
        "[[correction]]\non = \"ZzOptions\"\nname = \"{name}\"\ndeclared = \"{declared}\"\ntype = \"{type_name}\"\noptional = true\nlist = false\nevidence = \"a fixture\"\n"
    )
}

/// The corrections of the omissions `toml` that only make an element of `sources` optional.
fn only_made_optional(sources: DeclarationSources, toml: &str) -> Vec<(String, String)> {
    sources
        .with_omissions(omissions(toml))
        .corrections_that_only_make_optional()
        .unwrap_or_else(|error| panic!("the sources are read: {error}"))
        .into_iter()
        .collect()
}

fn of_options(name: &str) -> Vec<(String, String)> {
    vec![("ZzOptions".to_owned(), name.to_owned())]
}

#[test]
fn a_correction_that_keeps_the_declared_type_and_list_shape_only_makes_optional() {
    let enumeration = optional_correction("mode", "ZzMode", "ZzMode");
    assert_eq!(
        only_made_optional(options(), &enumeration),
        of_options("mode")
    );
    let scalar = optional_correction("label", "string", "string");
    assert_eq!(only_made_optional(options(), &scalar), of_options("label"));
    let list =
        optional_correction("labels", "string[]", "string").replace("list = false", "list = true");
    assert_eq!(only_made_optional(options(), &list), of_options("labels"));
}

#[test]
fn a_correction_that_changes_the_type_or_the_list_shape_does_not_only_make_optional() {
    for text in [
        optional_correction("label", "string", "int"),
        optional_correction("label", "string", "string").replace("list = false", "list = true"),
        optional_correction("labels", "string[]", "string"),
        optional_correction("mode", "ZzMode", "string"),
        optional_correction("label", "string", "XsiValue"),
        optional_correction("label", "string", "string")
            .replace("optional = true", "optional = false"),
    ] {
        assert_eq!(only_made_optional(options(), &text), [], "{text}");
    }
}

/// The declared type is compared as the generator resolves it, not as text: an addition
/// makes `intRequired`, written `number`, an `int`.
#[test]
fn a_correction_of_a_number_that_an_addition_types_keeps_the_type_when_it_names_that_type() {
    let numbers = |name: &str, type_name: &str| {
        optional_correction(name, "number", type_name).replace("ZzOptions", "ZzNumbers")
    };
    let typed = || declared().with_additions(additions());
    assert_eq!(
        only_made_optional(typed(), &numbers("intRequired", "int")),
        [("ZzNumbers".to_owned(), "intRequired".to_owned())]
    );
    assert_eq!(
        only_made_optional(typed(), &numbers("intRequired", "double")),
        []
    );
    // Without the addition the element is a `number`, which `int` retypes.
    assert_eq!(
        only_made_optional(declared(), &numbers("intRequired", "int")),
        []
    );
    assert_eq!(
        refused_after_additions(&numbers("intOptional", "int")),
        OmissionsError::AlreadyOptional {
            entry: "correction `ZzNumbers.intOptional`".to_owned()
        }
    );
}

/// A member with a `null` or `undefined` alternative is optional as one written with `?` is.
#[test]
fn a_correction_that_only_makes_optional_is_refused_for_a_null_or_undefined_alternative() {
    for (name, declared, type_name) in [
        ("undefinedMode", "ZzMode | undefined", "ZzMode"),
        ("nullLabel", "string | null", "string"),
        ("optionalMode", "ZzMode", "ZzMode"),
    ] {
        let text = optional_correction(name, declared, type_name);
        assert_eq!(
            refused_by(options(), &text),
            OmissionsError::AlreadyOptional {
                entry: format!("correction `ZzOptions.{name}`")
            },
            "{text}"
        );
    }
}

#[test]
fn a_correction_that_retypes_a_member_with_an_undefined_alternative_is_merged() {
    let text = optional_correction("undefinedMode", "ZzMode | undefined", "string");
    assert_eq!(only_made_optional(options(), &text), []);
    let generated = generate_from(options().with_omissions(omissions(&text)));
    assert_eq!(
        generated.shape("ZzOptions", "undefined_mode"),
        opt(primitive("String"))
    );
}

#[test]
fn a_correction_is_refused_when_the_source_declares_another_type() {
    let error = refused(&correction("number", "boolean"));
    assert_eq!(
        error,
        OmissionsError::DeclaredTypeDiffers {
            entry: "correction `ZzWidget.declaredOptional`".to_owned(),
            stated: "number".to_owned(),
            found: "string".to_owned()
        }
    );
    assert!(error.to_string().contains("no longer"), "{error}");
}

#[test]
fn a_correction_is_refused_when_the_type_no_longer_has_the_element() {
    let text = correction("string", "boolean").replace("declaredOptional", "vanished");
    assert_eq!(
        refused(&text),
        OmissionsError::NothingToCorrect {
            entry: "correction `ZzWidget.vanished`".to_owned(),
            on: "ZzWidget".to_owned()
        }
    );
}

#[test]
fn a_correction_is_refused_when_it_names_a_type_nothing_declares_or_a_non_struct() {
    assert_eq!(
        refused(&correction("string", "boolean").replace("ZzWidget", "ZzNowhere")),
        OmissionsError::NotDeclared {
            entry: "correction `ZzNowhere.declaredOptional`".to_owned(),
            name: "ZzNowhere".to_owned()
        }
    );
    assert_eq!(
        refused(&correction("string", "boolean").replace("ZzWidget", "ZzStatus")),
        OmissionsError::WrongKind {
            entry: "correction `ZzStatus.declaredOptional`".to_owned(),
            name: "ZzStatus".to_owned(),
            expected: "a struct"
        }
    );
}

#[test]
fn a_correction_to_a_type_that_does_not_resolve_is_refused() {
    assert_eq!(
        refused(&correction("string", "ZzNoType")),
        OmissionsError::UnknownTypeName {
            entry: "correction `ZzWidget.declaredOptional`".to_owned(),
            element: "declaredOptional".to_owned(),
            type_name: "ZzNoType".to_owned()
        }
    );
    assert_eq!(
        refused(&correction("string", "decimal")),
        OmissionsError::UnsupportedScalar {
            entry: "correction `ZzWidget.declaredOptional`".to_owned(),
            element: "declaredOptional".to_owned(),
            type_name: "decimal".to_owned()
        }
    );
}

#[test]
fn an_element_is_corrected_at_most_once() {
    let text = format!(
        "{}\n{}",
        correction("string", "boolean"),
        correction("string", "int")
    );
    assert_eq!(
        refused(&text),
        OmissionsError::Repeated {
            entry: "correction `ZzWidget.declaredOptional`".to_owned()
        }
    );
}

#[test]
fn a_correction_of_an_element_the_additions_declare_is_checked_against_the_additions() {
    let error = refused_after_additions(
        &correction("number", "boolean").replace("declaredOptional", "tags"),
    );
    assert!(
        matches!(&error, OmissionsError::DeclaredTypeDiffers { stated, .. } if stated == "number"),
        "{error:?}"
    );
}

/// Generates from the declaration files `files`, written to a temporary directory as one
/// source, with the omissions `toml`.
fn generate_files(files: &[(&str, &str)], toml: &str) -> Generated {
    let dir = tempfile::tempdir().expect("a temporary source directory");
    for (name, text) in files {
        fs::write(dir.path().join(name), text).expect("a declaration file");
    }
    let source = DeclarationSource::all_under_root(package("fixture"), dir.path().to_path_buf());
    generate_from(sources([source]).with_omissions(omissions(toml)))
}

/// A correction of `Base.m`, declared `string`, to a required list of `int`.
const CORRECTION_OF_BASE: &str = "[[correction]]\non = \"Base\"\nname = \"m\"\ndeclared = \"string\"\ntype = \"int\"\noptional = false\nlist = true\nevidence = \"a fixture\"\n";

#[test]
fn a_correction_changes_the_element_in_every_type_that_extends_or_intersects_the_corrected_type() {
    let generated = generate_files(
        &[(
            "types.d.ts",
            "export type Base = { m?: string; k: number };\n\
             export interface Derived extends Base { d: number }\n\
             export type Inter = Base & { i: number };\n",
        )],
        CORRECTION_OF_BASE,
    );
    for owner in ["Base", "Derived", "Inter"] {
        assert_eq!(
            generated.shape(owner, "m"),
            list(primitive("i32")),
            "{owner}"
        );
    }
}

#[test]
fn a_correction_replaces_optionality_and_list_shape_with_the_type_and_compares_only_the_type() {
    let text = "[[correction]]\non = \"ZzWidget\"\nname = \"declaredList\"\ndeclared = \"string[]\"\ntype = \"int\"\noptional = false\nlist = false\nevidence = \"a fixture\"\n";
    let generated = generate_from(declared().with_omissions(omissions(text)));
    assert_eq!(
        generated.shape("ZzWidget", "declared_list"),
        primitive("i32")
    );
    let wrong_shape = text.replace("string[]", "string");
    assert!(matches!(
        refused(&wrong_shape),
        OmissionsError::DeclaredTypeDiffers { found, .. } if found == "string[]"
    ));
}

/// The struct a field of the type with Rust name `owner` holds, by the field's Rust name, as
/// the Rust names of the struct's fields.
fn held_fields(generated: &Generated, owner: &str, field: &str) -> Vec<String> {
    let types = &generated.generation.types;
    let holder = types
        .iter()
        .find(|t| t.rust_name == owner)
        .unwrap_or_else(|| panic!("no type {owner}"));
    let FieldTarget::Type(path) = &holder
        .fields
        .iter()
        .find(|f| f.rust_name == field)
        .unwrap_or_else(|| panic!("{owner} has no field {field}"))
        .target
    else {
        panic!("{owner}.{field} does not hold a type");
    };
    let held = types
        .iter()
        .find(|t| t.module == path.module && t.rust_name == path.rust_name)
        .expect("the held type");
    held.fields.iter().map(|f| f.rust_name.clone()).collect()
}

#[test]
fn a_correction_does_not_change_what_a_namespace_of_the_file_resolves_a_name_to() {
    let generated = generate_files(
        &[
            (
                "a.d.ts",
                "export type Holder = { n?: string };\n\
                 export namespace Outer {\n\
                 \x20   export type N = { inner: string };\n\
                 \x20   export type User = { n: N };\n\
                 }\n",
            ),
            ("g.d.ts", "type N = { global: string };\n"),
        ],
        "[[correction]]\non = \"Holder\"\nname = \"n\"\ndeclared = \"string\"\ntype = \"N\"\noptional = true\nlist = false\nevidence = \"a fixture\"\n",
    );
    assert_eq!(held_fields(&generated, "Holder", "n"), ["global"]);
    assert_eq!(held_fields(&generated, "User", "n"), ["inner"]);
}

#[test]
fn a_correction_to_a_type_the_file_imports_gives_the_imported_type() {
    let generated = generate_files(
        &[
            (
                "a.d.ts",
                "import { M } from './m';\nexport type Holder = { n?: string; w: M };\n",
            ),
            ("m.d.ts", "export type M = { x: string };\n"),
        ],
        "[[correction]]\non = \"Holder\"\nname = \"n\"\ndeclared = \"string\"\ntype = \"M\"\noptional = true\nlist = false\nevidence = \"a fixture\"\n",
    );
    assert_eq!(held_fields(&generated, "Holder", "n"), ["x"]);
    assert_eq!(held_fields(&generated, "Holder", "w"), ["x"]);
}

#[test]
fn a_correction_without_evidence_is_refused_when_the_file_is_read_and_when_it_is_merged() {
    let text = correction("string", "boolean").replace("evidence = \"a fixture\"\n", "");
    let error = Omissions::from_toml(&text).expect_err("no evidence");
    assert!(
        matches!(&error, OmissionsReadError::NoEvidence { entry } if entry == "correction `ZzWidget.declaredOptional`"),
        "{error:?}"
    );
    let mut omissions = omissions(&correction("string", "boolean"));
    omissions.corrections[0].evidence = " ".to_owned();
    let error = generate_error_from(declared().with_omissions(omissions));
    assert!(
        matches!(
            &error,
            GenerationError::Omissions(OmissionsError::NoEvidence { entry })
                if entry == "correction `ZzWidget.declaredOptional`"
        ),
        "{error:?}"
    );
}

#[test]
fn a_correction_with_a_reference_and_no_evidence_is_read_and_merged() {
    let text = made_optional("ZzNumbers", "listed").replace(
        "evidence = \"a fixture\"",
        "reference = \"https://example.com/options.ts#L1\"",
    );
    let omissions = omissions(&text);
    assert_eq!(omissions.corrections[0].evidence, "");
    assert_eq!(
        omissions.corrections[0].reference,
        "https://example.com/options.ts#L1"
    );
    let generated = generate_from(declared().with_omissions(omissions));
    assert_eq!(
        generated.shape("ZzNumbers", "listed"),
        opt(primitive("String"))
    );
}

#[test]
fn a_correction_with_a_blank_reference_and_no_evidence_is_refused() {
    let text = made_optional("ZzNumbers", "listed")
        .replace("evidence = \"a fixture\"", "reference = \" \"");
    let error = Omissions::from_toml(&text).expect_err("no evidence and no reference");
    assert!(
        matches!(&error, OmissionsReadError::NoEvidence { entry } if entry == "correction `ZzNumbers.listed`"),
        "{error:?}"
    );
}

#[test]
fn a_correction_with_a_missing_fact_or_an_unknown_key_is_refused_when_the_file_is_read() {
    let missing = correction("string", "boolean").replace("declared = \"string\"\n", "");
    let error = Omissions::from_toml(&missing).expect_err("no declared type");
    assert!(chain(&error).contains("declared"), "{}", chain(&error));
    let unknown = format!("{}note = \"x\"\n", correction("string", "boolean"));
    assert!(matches!(
        Omissions::from_toml(&unknown),
        Err(OmissionsReadError::Toml(_))
    ));
}

/// The `#[cfg(…)]` attribute of the declaration `pub mod xsi_value;` in the generated
/// `lib.rs`, as text, or `None` for a declaration with no `cfg`.
fn xsi_value_module_cfg(generated: &Generated) -> Option<String> {
    let module = generated
        .lib()
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Mod(module) if module.ident == "xsi_value" => Some(module),
            _ => None,
        })
        .expect("lib.rs declares xsi_value");
    module
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"))
        .filter_map(|attribute| attribute.meta.require_list().ok())
        .map(|list| list.tokens.to_string())
        .next()
}

#[test]
fn an_omitted_element_declared_xsi_value_is_written_as_an_xsi_value() {
    let generated = generate_from(
        declared().with_omissions(omissions(&element("ZzWidget", "payload", "XsiValue"))),
    );
    assert_eq!(generated.shape("ZzWidget", "payload"), opt(Shape::XsiValue));
    assert_eq!(
        generated.reader("ZzWidget", "payload").as_deref(),
        Some("crate::xsi_value_reader::SomeXsiValue")
    );
    assert!(!generated
        .generation
        .unresolved
        .iter()
        .any(|field| field.owner == "ZzWidget" && field.field == "payload"));
}

#[test]
fn an_omitted_type_element_declared_xsi_value_is_written_as_an_xsi_value() {
    let toml = r#"
[[type]]
name = "ZzOmittedPart"
evidence = "a fixture"

[[type.element]]
name = "payload"
type = "XsiValue"
optional = true
list = false
"#;
    let generated = generate_from(declared().with_omissions(omissions(toml)));
    assert_eq!(
        generated.shape("ZzOmittedPart", "payload"),
        opt(Shape::XsiValue)
    );
}

#[test]
fn the_xsi_value_module_is_compiled_with_the_feature_of_each_type_that_holds_one() {
    let without = generate_from(declared());
    assert_eq!(xsi_value_module_cfg(&without), None);

    let toml = element("ZzWidget", "payload", "XsiValue");
    let with = generate_from(declared().with_omissions(omissions(&toml)));
    let feature = with.feature_of("ZzWidget");
    assert_eq!(
        xsi_value_module_cfg(&with),
        Some(format!("any (feature = \"{feature}\")"))
    );
}

#[test]
fn a_type_that_holds_an_omitted_xsi_value_declares_the_namespaces_when_used() {
    let toml = r#"
[[type]]
name = "ZzXsiRecord"
base = "Metadata"
evidence = "a fixture"

[[type.element]]
name = "payload"
type = "XsiValue"
optional = true
list = false

[[type]]
name = "ZzPlainRecord"
base = "Metadata"
evidence = "a fixture"

[[type.element]]
name = "size"
type = "int"
optional = true
list = false
"#;
    let generated = generate_from(declared().with_omissions(omissions(toml)));
    assert_eq!(
        generated.xsi_namespaces("ZzXsiRecord").as_deref(),
        Some("WhenUsed")
    );
    assert_eq!(generated.xsi_namespaces("ZzPlainRecord"), None);
}

#[test]
fn an_xsi_value_element_that_repeats_is_refused() {
    let repeated =
        element("ZzWidget", "payload", "XsiValue").replace("list = false", "list = true");
    assert!(matches!(
        refused(&repeated),
        OmissionsError::XsiValueRepeats { entry, element }
            if entry == "element `ZzWidget.payload`" && element == "payload"
    ));
}
