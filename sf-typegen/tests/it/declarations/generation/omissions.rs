//! `DeclarationSources::with_omissions`: what the generator writes for the entries of an
//! omissions file, and the checks that refuse an entry, on the fixture
//! `tests/fixtures/additions/` (`metadata.d.ts` and `additions.json`).

use crate::generated::{
    fixture, fixture_source, generate_error_from, generate_from, list, named, opt, sources,
    Generated, Shape,
};
use sf_typegen::declarations::{
    DeclarationSources, GenerationError, OmissionsError, OutputCrate, TypeKind,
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
    assert!(error.to_string().contains("optional"), "{error}");
}
