//! `DocumentationPages` and the `documentation_pages` command, against small guides.

use sf_typegen::documentation_pages::{
    DocumentationPages, DocumentationPagesCommand, DocumentationPagesCommandError,
    DocumentationPagesError, UsageProblem,
};
use std::fs;
use std::path::PathBuf;

/// A guide whose table of contents is `toc`.
fn guide(toc: &str) -> String {
    format!(
        r#"{{"deliverable": "api_meta", "doc_title": "Metadata API Developer Guide",
            "version": {{"release_version": "68.0", "version_url": "atlas.en-us.api_meta.meta"}},
            "content": "<p>text that is not kept</p>",
            "toc": {toc}}}"#
    )
}

const TOC: &str = r#"[
    {"text": "Introduction", "children": [
        {"text": "Quota", "a_attr": {"href": "outside_the_section.htm"}}]},
    {"text": "Reference", "children": [{"text": "Metadata Types", "a_attr": {"href": "list.htm"}, "children": [
        {"text": "Metadata Coverage Report", "a_attr": {"href": "coverage.htm"}},
        {"text": "CustomObject", "a_attr": {"href": "customobject.htm"}, "children": [
            {"text": "CustomField", "a_attr": {"href": "customfield.htm"}}]},
        {"text": "Unlinked"},
        {"text": "ApexClass", "a_attr": {"href": "meta_classes.htm"}}]}]}
]"#;

#[test]
fn the_pages_are_the_type_named_entries_below_the_types_section_at_any_depth() {
    let pages = DocumentationPages::from_guide(&guide(TOC)).expect("a guide");
    assert_eq!(
        pages.type_names().collect::<Vec<_>>(),
        ["ApexClass", "CustomField", "CustomObject"]
    );
    assert_eq!(pages.len(), 3);
    assert!(!pages.is_empty());
    assert_eq!(pages.guide(), "Metadata API Developer Guide");
    assert_eq!(pages.api_version(), "68.0");
    assert_eq!(
        pages.url("CustomField").as_deref(),
        Some("https://developer.salesforce.com/docs/atlas.en-us.api_meta.meta/api_meta/customfield.htm")
    );
    assert_eq!(pages.url("Quota"), None);
}

#[test]
fn the_file_holds_no_text_of_the_guide_and_reads_back_equal() {
    let pages = DocumentationPages::from_guide(&guide(TOC)).expect("a guide");
    let json = pages.to_json();
    assert!(json.ends_with("}\n"));
    assert!(!json.contains("not kept"), "{json}");
    assert_eq!(
        DocumentationPages::from_json(&json).expect("the file"),
        pages
    );
}

#[test]
fn a_guide_without_the_types_section_is_refused() {
    let error = DocumentationPages::from_guide(&guide(r#"[{"text": "Reference"}]"#))
        .expect_err("no section");
    assert!(
        matches!(error, DocumentationPagesError::NoTypesSection),
        "{error}"
    );
}

#[test]
fn one_name_with_two_pages_is_refused_and_with_one_page_twice_is_not() {
    let twice = r#"[{"text": "Metadata Types", "children": [
        {"text": "Flow", "a_attr": {"href": "a.htm"}}, {"text": "Flow", "a_attr": {"href": "HREF"}}]}]"#;
    let same = DocumentationPages::from_guide(&guide(&twice.replace("HREF", "a.htm")));
    assert_eq!(same.expect("one page").len(), 1);
    let error = DocumentationPages::from_guide(&guide(&twice.replace("HREF", "b.htm")))
        .expect_err("two pages");
    assert_eq!(
        error.to_string(),
        "the guide lists `Flow` with the pages `a.htm` and `b.htm`"
    );
}

#[test]
fn text_that_is_no_guide_and_a_file_with_an_unknown_key_are_refused() {
    assert!(matches!(
        DocumentationPages::from_guide("{}"),
        Err(DocumentationPagesError::Guide(_))
    ));
    let json = DocumentationPages::from_guide(&guide(TOC))
        .expect("a guide")
        .to_json()
        .replacen('{', "{\"other\": 1,", 1);
    assert!(matches!(
        DocumentationPages::from_json(&json),
        Err(DocumentationPagesError::File(_))
    ));
}

#[test]
fn the_command_writes_the_file_and_reports_it() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let (input, out) = (
        directory.path().join("guide.json"),
        directory.path().join("made/pages.json"),
    );
    fs::write(&input, guide(TOC)).expect("a guide file");
    let command = DocumentationPagesCommand::parse([
        "--guide".to_owned(),
        input.display().to_string(),
        "--out".to_owned(),
        out.display().to_string(),
    ])
    .expect("the arguments");
    let summary = command.run().expect("the run");
    assert_eq!(
        summary.to_string(),
        format!(
            "wrote {}: 3 pages of the Metadata API Developer Guide for API version 68.0\n",
            out.display()
        )
    );
    assert_eq!(
        fs::read_to_string(&out).expect("the file"),
        summary.pages.to_json()
    );
}

#[test]
fn the_default_output_is_the_committed_file_and_bad_arguments_are_usage_errors() {
    let command = DocumentationPagesCommand::parse(["--guide", "g.json"]).expect("the arguments");
    assert_eq!(
        command.out,
        PathBuf::from("sf-typegen/schema/documentation-pages.json")
    );
    let problem =
        |arguments: &[&str]| match DocumentationPagesCommand::parse(arguments.iter().copied()) {
            Err(DocumentationPagesCommandError::Usage(problem)) => problem,
            other => panic!("{arguments:?} gave {other:?}"),
        };
    assert_eq!(problem(&[]), UsageProblem::NoGuide);
    assert_eq!(
        problem(&["--guide"]),
        UsageProblem::MissingValue {
            option: "--guide".to_owned()
        }
    );
    assert_eq!(
        problem(&["--guide", "a", "--guide", "b"]),
        UsageProblem::RepeatedOption {
            option: "--guide".to_owned()
        }
    );
    assert_eq!(
        problem(&["--in", "a"]),
        UsageProblem::UnknownOption {
            option: "--in".to_owned()
        }
    );
}

#[test]
fn a_missing_guide_file_is_an_error_that_names_it() {
    let command =
        DocumentationPagesCommand::parse(["--guide", "no/such/guide.json"]).expect("the arguments");
    let error = command.run().expect_err("no file");
    assert!(
        error.to_string().starts_with("no/such/guide.json: "),
        "{error}"
    );
}
