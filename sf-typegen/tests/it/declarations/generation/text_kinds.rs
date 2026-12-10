//! `DeclarationSources::with_text_kinds`: the type and the descriptor the generator writes for
//! the entries of a text kinds file, and the entries it refuses, on the fixture
//! `tests/fixtures/list_semantics/`.

use crate::generated::{fixture_source, generate_error_from, generate_from, sources};
use sf_typegen::declarations::{
    GenerationError, OutputCrate, TextKind, TextKindsError, TextKindsFile, TextKindsReadError,
};
use sf_typegen::documentation_pages::DocumentationPages;

/// An entry of the shape `TextKindsFile::from_toml` reads, for the field `field` of `owner`.
fn entry(owner: &str, field: &str, kind: &str) -> String {
    format!(
        r#"
[[field]]
type = "{owner}"
field = "{field}"
kind = "{kind}"
page = "ZzParent"
"#
    )
}

fn read(text: &str) -> TextKindsFile {
    TextKindsFile::from_toml(text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

fn refused(text: &str) -> TextKindsError {
    let error = generate_error_from(
        sources([fixture_source("list_semantics")]).with_text_kinds(read(text)),
    );
    match error {
        GenerationError::TextKinds(error) => error,
        other => panic!("expected a text kinds error, got {other}"),
    }
}

#[test]
fn each_field_has_the_kind_its_entry_states_and_every_other_field_has_none() {
    let text = entry("ZzItem", "name", "object_name") + &entry("ZzParent", "steps", "formula");
    let generated =
        generate_from(sources([fixture_source("list_semantics")]).with_text_kinds(read(&text)));
    let kind = |owner: &str, field: &str| {
        generated
            .generation
            .types
            .iter()
            .find(|t| t.salesforce_name.as_deref() == Some(owner))
            .and_then(|t| t.fields.iter().find(|f| f.wire_name == field))
            .unwrap_or_else(|| panic!("{owner}.{field} is generated"))
            .text_kind
    };
    assert_eq!(kind("ZzItem", "name"), Some(TextKind::ObjectName));
    assert_eq!(kind("ZzParent", "steps"), Some(TextKind::Formula));
    assert_eq!(kind("ZzItem", "tags"), None);
    assert_eq!(kind("ZzParent", "items"), None);
    assert_eq!(kind("ZzParent", "fullName"), None);
}

#[test]
fn the_written_field_is_of_the_type_of_its_kind() {
    let text = entry("ZzItem", "name", "field_path") + &entry("ZzParent", "steps", "formula");
    let output = tempfile::tempdir().expect("a temporary output directory");
    sources([fixture_source("list_semantics")])
        .with_text_kinds(read(&text))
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
        squeezed.contains("pub name: crate::text::FieldPath"),
        "the field path is not written"
    );
    assert!(
        squeezed.contains("pub steps: Option<Vec<crate::text::Formula>>"),
        "the list of formulas is not written"
    );
    assert!(squeezed.contains("text_kind: Some(crate::descriptor::TextKind::FieldPath)"));
    assert!(squeezed.contains("text_kind: Some(crate::descriptor::TextKind::Formula)"));
    assert!(squeezed.contains("text_kind: None"));
    assert!(squeezed.contains("pub tags: Option<Vec<String>>"));
}

#[test]
fn without_a_file_no_field_has_a_kind() {
    let generated = generate_from(sources([fixture_source("list_semantics")]));
    for t in &generated.generation.types {
        for f in &t.fields {
            assert_eq!(f.text_kind, None, "{}.{}", t.rust_name, f.wire_name);
        }
    }
}

#[test]
fn an_entry_naming_no_generated_struct_is_refused() {
    let error = refused(&entry("ZzMissing", "name", "object_name"));
    assert!(matches!(error, TextKindsError::NoType { .. }), "{error}");
}

#[test]
fn an_entry_naming_no_field_is_refused() {
    let error = refused(&entry("ZzItem", "nothing", "object_name"));
    assert!(matches!(error, TextKindsError::NoField { .. }), "{error}");
}

#[test]
fn an_entry_naming_a_field_that_is_not_text_is_refused() {
    let one = refused(&entry("ZzParent", "single", "object_name"));
    assert!(matches!(one, TextKindsError::NotText { .. }), "{one}");
    let list = refused(&entry("ZzParent", "items", "object_name"));
    assert!(matches!(list, TextKindsError::NotText { .. }), "{list}");
}

#[test]
fn a_page_of_a_type_without_a_reference_page_is_refused() {
    let pages = |name: &str| {
        DocumentationPages::from_json(&format!(
            r#"{{"guide": "A guide", "pages": {{"{name}": "https://example.com/page.html"}}}}"#
        ))
        .unwrap_or_else(|error| panic!("{error}"))
    };
    let kinds = read(&entry("ZzItem", "name", "object_name"));
    let generated = generate_from(
        sources([fixture_source("list_semantics")])
            .with_documentation_pages(pages("ZzParent"))
            .with_text_kinds(kinds.clone()),
    );
    assert!(generated
        .generation
        .types
        .iter()
        .any(|t| t.fields.iter().any(|f| f.text_kind.is_some())));
    let error = generate_error_from(
        sources([fixture_source("list_semantics")])
            .with_documentation_pages(pages("ZzOther"))
            .with_text_kinds(kinds),
    );
    assert!(
        matches!(
            error,
            GenerationError::TextKinds(TextKindsError::NoPage { ref page, .. }) if page == "ZzParent"
        ),
        "{error}"
    );
}

#[test]
fn a_file_whose_entries_do_not_hold_together_is_not_read() {
    let no_page = entry("ZzItem", "name", "object_name").replace("ZzParent", " ");
    assert!(matches!(
        TextKindsFile::from_toml(&no_page),
        Err(TextKindsReadError::NoPage { .. })
    ));
    let twice = entry("ZzItem", "name", "object_name") + &entry("ZzItem", "name", "formula");
    assert!(matches!(
        TextKindsFile::from_toml(&twice),
        Err(TextKindsReadError::Duplicate { .. })
    ));
    let unknown_kind = entry("ZzItem", "name", "colour");
    assert!(matches!(
        TextKindsFile::from_toml(&unknown_kind),
        Err(TextKindsReadError::Toml(_))
    ));
    let unknown_key = entry("ZzItem", "name", "object_name") + "colour = \"red\"\n";
    assert!(matches!(
        TextKindsFile::from_toml(&unknown_key),
        Err(TextKindsReadError::Toml(_))
    ));
}
