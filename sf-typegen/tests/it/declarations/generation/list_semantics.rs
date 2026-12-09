//! `DeclarationSources::with_list_semantics`: the semantics the generator writes for the
//! entries of a list semantics file, and the entries it refuses, on the fixture
//! `tests/fixtures/list_semantics/`.

use crate::generated::{fixture_source, generate_error_from, generate_from, sources};
use sf_typegen::declarations::{
    GenerationError, ListSemantics, ListSemanticsError, ListSemanticsFile, ListSemanticsReadError,
    Multiplicity, OutputCrate,
};

/// An entry of the shape `ListSemanticsFile::from_toml` reads, for the list `field` of `owner`.
fn entry(owner: &str, field: &str, semantics: &str, keys: &str) -> String {
    format!(
        r#"
[[list]]
type = "{owner}"
field = "{field}"
semantics = "{semantics}"
{keys}
source = "a fixture"
entry = "types.zzparent"
stage = "released"
"#
    )
}

fn read(text: &str) -> ListSemanticsFile {
    ListSemanticsFile::from_toml(text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

fn refused(text: &str) -> ListSemanticsError {
    let error = generate_error_from(
        sources([fixture_source("list_semantics")]).with_list_semantics(read(text)),
    );
    match error {
        GenerationError::ListSemantics(error) => error,
        other => panic!("expected a list semantics error, got {other}"),
    }
}

#[test]
fn each_list_has_the_semantics_its_entry_states_and_every_other_list_is_unclassified() {
    let text = entry("ZzParent", "items", "set", r#"keys = ["name"]"#)
        + &entry("ZzParent", "steps", "ordered", "");
    let generated =
        generate_from(sources([fixture_source("list_semantics")]).with_list_semantics(read(&text)));
    let semantics = |owner: &str, field: &str| {
        generated
            .generation
            .types
            .iter()
            .find(|t| t.salesforce_name.as_deref() == Some(owner))
            .and_then(|t| t.fields.iter().find(|f| f.wire_name == field))
            .unwrap_or_else(|| panic!("{owner}.{field} is generated"))
            .list_semantics
            .clone()
    };
    assert_eq!(
        semantics("ZzParent", "items"),
        Some(ListSemantics::Set {
            keys: vec!["name".into()]
        })
    );
    assert_eq!(semantics("ZzParent", "steps"), Some(ListSemantics::Ordered));
    assert_eq!(
        semantics("ZzParent", "others"),
        Some(ListSemantics::Unclassified)
    );
    assert_eq!(
        semantics("ZzItem", "tags"),
        Some(ListSemantics::Unclassified)
    );
    assert_eq!(semantics("ZzParent", "single"), None);
    assert_eq!(semantics("ZzItem", "name"), None);
}

#[test]
fn the_written_descriptor_states_the_semantics() {
    let text = entry("ZzParent", "items", "set", r#"keys = ["name"]"#);
    let output = tempfile::tempdir().expect("a temporary output directory");
    sources([fixture_source("list_semantics")])
        .with_list_semantics(read(&text))
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let mut written = String::new();
    let mut directories = vec![output.path().to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).expect("a written directory") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                written.push_str(&std::fs::read_to_string(&path).expect("a written file"));
            }
        }
    }
    let squeezed: String = written.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        squeezed.contains(
            r#"list_semantics: Some(crate::descriptor::ListSemantics::Set { keys: &["name"]"#
        ),
        "the set is not written"
    );
    assert!(
        squeezed.contains("list_semantics: Some(crate::descriptor::ListSemantics::Unclassified)")
    );
    assert!(squeezed.contains("list_semantics: None"));
}

#[test]
fn without_a_file_every_list_is_unclassified() {
    let generated = generate_from(sources([fixture_source("list_semantics")]));
    for t in &generated.generation.types {
        for f in &t.fields {
            let expected =
                (f.multiplicity == Multiplicity::List).then_some(ListSemantics::Unclassified);
            assert_eq!(
                f.list_semantics, expected,
                "{}.{}",
                t.rust_name, f.wire_name
            );
        }
    }
}

#[test]
fn an_entry_naming_no_generated_struct_is_refused() {
    let error = refused(&entry("ZzMissing", "items", "set", r#"keys = ["name"]"#));
    assert!(
        matches!(error, ListSemanticsError::NoType { .. }),
        "{error}"
    );
}

#[test]
fn an_entry_naming_no_field_is_refused() {
    let error = refused(&entry("ZzParent", "nothing", "ordered", ""));
    assert!(
        matches!(error, ListSemanticsError::NoField { .. }),
        "{error}"
    );
}

#[test]
fn an_entry_naming_a_field_that_is_not_a_list_is_refused() {
    let error = refused(&entry("ZzParent", "single", "set", r#"keys = ["name"]"#));
    assert!(
        matches!(error, ListSemanticsError::NotAList { .. }),
        "{error}"
    );
}

#[test]
fn a_set_of_items_that_are_not_structs_is_refused() {
    let error = refused(&entry("ZzParent", "steps", "set", r#"keys = ["name"]"#));
    assert!(
        matches!(error, ListSemanticsError::ItemNotAStruct { .. }),
        "{error}"
    );
}

/// `ZzItem` has no `fullName`, so the file of a decomposed child of that type is named by its
/// `name`.
#[test]
fn the_key_of_a_decomposed_child_is_the_field_its_file_is_named_by() {
    let decomposed = |key: &str| {
        entry(
            "ZzParent",
            "items",
            "set",
            &format!("keys = [\"{key}\"]\nkey_statement = \"decomposed_child\""),
        )
    };
    let generated = generate_from(
        sources([fixture_source("list_semantics")]).with_list_semantics(read(&decomposed("name"))),
    );
    let items = generated
        .generation
        .types
        .iter()
        .find(|t| t.salesforce_name.as_deref() == Some("ZzParent"))
        .and_then(|t| t.fields.iter().find(|f| f.wire_name == "items"))
        .expect("ZzParent.items is generated");
    assert_eq!(
        items.list_semantics,
        Some(ListSemantics::Set {
            keys: vec!["name".into()]
        })
    );
    let other = refused(&decomposed("fullName"));
    assert!(
        matches!(other, ListSemanticsError::NotTheFileName { ref key, .. } if key == "name"),
        "{other}"
    );
}

#[test]
fn a_key_that_is_not_a_field_of_one_value_of_the_item_is_refused() {
    let missing = refused(&entry("ZzParent", "items", "set", r#"keys = ["label"]"#));
    assert!(
        matches!(missing, ListSemanticsError::NoKeyField { ref key, .. } if key == "label"),
        "{missing}"
    );
    let listed = refused(&entry("ZzParent", "items", "set", r#"keys = ["tags"]"#));
    assert!(
        matches!(listed, ListSemanticsError::NoKeyField { ref key, .. } if key == "tags"),
        "{listed}"
    );
}

#[test]
fn a_file_whose_entries_do_not_hold_together_is_not_read() {
    let no_source = entry("ZzParent", "steps", "ordered", "").replace("a fixture", " ");
    assert!(matches!(
        ListSemanticsFile::from_toml(&no_source),
        Err(ListSemanticsReadError::NoSource { .. })
    ));
    let no_keys = entry("ZzParent", "items", "set", "");
    assert!(matches!(
        ListSemanticsFile::from_toml(&no_keys),
        Err(ListSemanticsReadError::SetKeys { .. })
    ));
    let twice = entry("ZzParent", "items", "set", r#"keys = ["name", "name"]"#);
    assert!(matches!(
        ListSemanticsFile::from_toml(&twice),
        Err(ListSemanticsReadError::SetKeys { .. })
    ));
    let ordered_keys = entry("ZzParent", "steps", "ordered", r#"keys = ["name"]"#);
    assert!(matches!(
        ListSemanticsFile::from_toml(&ordered_keys),
        Err(ListSemanticsReadError::OrderedWithKeys { .. })
    ));
    let duplicate =
        entry("ZzParent", "steps", "ordered", "") + &entry("ZzParent", "steps", "ordered", "");
    assert!(matches!(
        ListSemanticsFile::from_toml(&duplicate),
        Err(ListSemanticsReadError::Duplicate { .. })
    ));
    let unknown = entry("ZzParent", "steps", "ordered", "") + "colour = \"red\"\n";
    assert!(matches!(
        ListSemanticsFile::from_toml(&unknown),
        Err(ListSemanticsReadError::Toml(_))
    ));
}
