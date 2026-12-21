//! `DocumentationPages` and the `documentation_pages` command, against small indexes.

use sf_typegen::documentation_pages::{
    DocumentationPages, DocumentationPagesCommand, DocumentationPagesCommandError,
    DocumentationPagesError, UsageProblem,
};
use std::fs;
use std::path::PathBuf;

const INDEX: &str = "\
# Platform

## Tooling API Developer Guide

- [Quota](https://example.test/docs/tooling/quota.md)

## Metadata API Developer Guide

Text that is not kept.

- [Quick Start](https://example.test/docs/meta/guide/quickstart.md)
- [CustomObject](https://example.test/docs/meta/types/metadata-customobject.md)
- [CustomObject Additional Reference](https://example.test/docs/meta/types/customobject.md)
- [ApexClass](https://example.test/docs/meta/types/metadata-apexclass.md)
- [DeployResult](https://example.test/docs/meta/results/deployresult.md)

## Object Reference for the Salesforce Platform

- [Account](https://example.test/docs/objects/account.md)
";

#[test]
fn the_pages_are_the_type_named_items_of_the_metadata_guide_with_the_browser_url() {
    let pages = DocumentationPages::from_index(INDEX).expect("an index");
    assert_eq!(
        pages.type_names().collect::<Vec<_>>(),
        ["ApexClass", "CustomObject", "DeployResult"]
    );
    assert_eq!(pages.len(), 3);
    assert!(!pages.is_empty());
    assert_eq!(pages.guide(), "Metadata API Developer Guide");
    assert_eq!(
        pages.url("CustomObject"),
        Some("https://example.test/docs/meta/types/metadata-customobject.html")
    );
    assert_eq!(pages.url("Quota"), None);
    assert_eq!(pages.url("Account"), None);
}

#[test]
fn the_file_holds_no_text_of_the_index_and_reads_back_equal() {
    let pages = DocumentationPages::from_index(INDEX).expect("an index");
    let json = pages.to_json();
    assert!(json.ends_with("}\n"));
    assert!(!json.contains("not kept"), "{json}");
    assert_eq!(
        DocumentationPages::from_json(&json).expect("the file"),
        pages
    );
}

#[test]
fn an_index_without_the_guide_or_with_no_type_in_it_is_refused() {
    for index in [
        "## Tooling API Developer Guide\n\n- [ApexClass](https://example.test/a.md)\n",
        "## Metadata API Developer Guide\n\n- [Quick Start](https://example.test/a.md)\n",
        "",
    ] {
        let error = DocumentationPages::from_index(index).expect_err("no page");
        assert!(
            matches!(error, DocumentationPagesError::NoGuide),
            "{index:?} gave {error}"
        );
    }
}

#[test]
fn one_name_with_two_pages_is_refused_and_with_one_page_twice_is_not() {
    let twice = "## Metadata API Developer Guide\n- [Flow](https://example.test/a.md)\n- [Flow](https://example.test/OTHER.md)\n";
    let same = DocumentationPages::from_index(&twice.replace("OTHER", "a"));
    assert_eq!(same.expect("one page").len(), 1);
    let error =
        DocumentationPages::from_index(&twice.replace("OTHER", "b")).expect_err("two pages");
    assert_eq!(
        error.to_string(),
        "the index lists `Flow` with the pages `https://example.test/a.html` and `https://example.test/b.html`"
    );
}

#[test]
fn the_page_of_one_release_is_not_kept() {
    let index = "\
## Metadata API Developer Guide
- [Flow](https://example.test/docs/meta/v68.0/flow.md)
- [Flow](https://example.test/docs/meta/flow.md)
- [Flow](https://example.test/docs/meta/v67.0/flow.md)
- [Bot](https://example.test/docs/meta/v68.0/bot.md)
- [Vote](https://example.test/docs/meta/v2/video.overview/vote.md)
";
    let pages = DocumentationPages::from_index(index).expect("an index");
    assert_eq!(pages.type_names().collect::<Vec<_>>(), ["Flow", "Vote"]);
    assert_eq!(
        pages.url("Flow"),
        Some("https://example.test/docs/meta/flow.html")
    );
    // Only `v`, digits, `.` and digits is a release: `v2` and `video.overview` are not.
    assert_eq!(
        pages.url("Vote"),
        Some("https://example.test/docs/meta/v2/video.overview/vote.html")
    );
}

#[test]
fn a_type_whose_url_is_not_markdown_is_refused() {
    let index = "## Metadata API Developer Guide\n- [Flow](https://example.test/flow.htm)\n";
    let error = DocumentationPages::from_index(index).expect_err("not Markdown");
    assert_eq!(
        error.to_string(),
        "the index lists `Flow` with the URL `https://example.test/flow.htm`, which does not end in `.md`"
    );
}

#[test]
fn a_file_with_an_unknown_key_is_refused() {
    let json = DocumentationPages::from_index(INDEX)
        .expect("an index")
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
        directory.path().join("index.txt"),
        directory.path().join("made/pages.json"),
    );
    fs::write(&input, INDEX).expect("an index file");
    let command = DocumentationPagesCommand::parse([
        "--index".to_owned(),
        input.display().to_string(),
        "--out".to_owned(),
        out.display().to_string(),
    ])
    .expect("the arguments");
    let summary = command.run().expect("the run");
    assert_eq!(
        summary.to_string(),
        format!(
            "wrote {}: 3 pages of the Metadata API Developer Guide\n",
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
    let command = DocumentationPagesCommand::parse(["--index", "i.txt"]).expect("the arguments");
    assert_eq!(
        command.out,
        PathBuf::from("sf-typegen/schema/documentation-pages.json")
    );
    let problem =
        |arguments: &[&str]| match DocumentationPagesCommand::parse(arguments.iter().copied()) {
            Err(DocumentationPagesCommandError::Usage(problem)) => problem,
            other => panic!("{arguments:?} gave {other:?}"),
        };
    let option = |name: &str| name.to_owned();
    assert_eq!(problem(&[]), UsageProblem::NoIndex);
    assert_eq!(
        problem(&["--index"]),
        UsageProblem::MissingValue {
            option: option("--index")
        }
    );
    assert_eq!(
        problem(&["--index", "a", "--index", "b"]),
        UsageProblem::RepeatedOption {
            option: option("--index")
        }
    );
    assert_eq!(
        problem(&["--guide", "a"]),
        UsageProblem::UnknownOption {
            option: option("--guide")
        }
    );
}

#[test]
fn a_missing_index_file_is_an_error_that_names_it() {
    let command =
        DocumentationPagesCommand::parse(["--index", "no/such/index.txt"]).expect("the arguments");
    let error = command.run().expect_err("no file");
    assert!(
        error.to_string().starts_with("no/such/index.txt: "),
        "{error}"
    );
}
