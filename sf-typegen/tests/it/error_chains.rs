//! The errors of `type_requirements`, `baseline_types` and the categorizer: a message does not
//! repeat the message of its source, and the two commands print every cause once.

use sf_typegen::categorizer::IgnoredFeatures;
use sf_typegen::schema_additions::{Omissions, SchemaAdditions};
use sf_typegen::type_requirements::{
    BaselineTypes, BaselineTypesCommand, Page, TypeRequirements, TypeRequirementsCommand,
};
use std::error::Error;
use std::path::Path;
use std::process::Command;

/// Checks that `error` has a source, and that no message in its chain repeats the message of
/// the next.
fn assert_each_cause_is_printed_once(error: &dyn Error) {
    assert!(error.source().is_some(), "{error} has no source");
    let mut current = error;
    while let Some(cause) = current.source() {
        let (outer, inner) = (current.to_string(), cause.to_string());
        assert!(
            !outer.contains(&inner),
            "{outer:?} repeats its source {inner:?}"
        );
        current = cause;
    }
}

#[test]
fn a_message_does_not_repeat_the_message_of_its_source() {
    let absent = Path::new("absent.html");
    let page = Page::read(absent).expect_err("the file is absent");
    assert_each_cause_is_printed_once(&page);
    let not_json = Page::parse(
        "<doc-heading header=\"T\" hash=\"x\" aria-level=\"2\"></doc-heading>\
         <doc-heading header=\"Enterprise\" hash=\"x\" aria-level=\"3\"></doc-heading>\
         <dx-code-block code-block=\"{&quot;features&quot;: [\"></dx-code-block>",
    )
    .expect_err("the definition is not JSON");
    assert_each_cause_is_printed_once(&not_json);
    assert_each_cause_is_printed_once(
        &TypeRequirements::from_json("{").expect_err("not a requirements file"),
    );
    assert_each_cause_is_printed_once(&BaselineTypes::from_json("{").expect_err("not a baseline"));
    let source = sf_typegen::type_requirements::Source {
        api_version: "68.0".to_owned(),
        label: "l".to_owned(),
    };
    assert_each_cause_is_printed_once(
        &BaselineTypes::from_inputs(source, "[]", "[]").expect_err("not a describe result"),
    );
    assert_each_cause_is_printed_once(
        &IgnoredFeatures::from_toml("ignored = 1").expect_err("not a categories file"),
    );
    let directory = tempfile::tempdir().expect("a temporary directory");
    let page =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/type_requirements/first.html");
    let write_to_a_directory = TypeRequirementsCommand::parse([
        "--page".to_owned(),
        page.display().to_string(),
        "67.0".to_owned(),
        "l".to_owned(),
        "--out".to_owned(),
        directory.path().display().to_string(),
    ])
    .expect("parses")
    .run()
    .expect_err("the output is a directory");
    assert_each_cause_is_printed_once(&write_to_a_directory);
    let baseline_read = BaselineTypesCommand::parse([
        "--describe".to_owned(),
        "absent-describe.json".to_owned(),
        "--settings".to_owned(),
        "absent-settings.json".to_owned(),
        "--api-version".to_owned(),
        "68.0".to_owned(),
        "--label".to_owned(),
        "l".to_owned(),
    ])
    .expect("parses")
    .run()
    .expect_err("the describe file is absent");
    assert_each_cause_is_printed_once(&baseline_read);
}

/// The messages of `error` and of each of its sources, outermost first, one to a line: where a
/// test looks for the text of a cause.
pub fn chain(error: &dyn Error) -> String {
    let mut lines = vec![error.to_string()];
    let mut current = error;
    while let Some(cause) = current.source() {
        lines.push(cause.to_string());
        current = cause;
    }
    lines.join("\n")
}

#[test]
fn the_errors_of_reading_additions_and_omissions_do_not_repeat_their_source() {
    let additions = SchemaAdditions::from_json("{ \"format\": 1, \"surprise\": 1 }")
        .expect_err("an unknown key");
    assert_each_cause_is_printed_once(&additions);
    assert!(!additions.to_string().contains("surprise"), "{additions}");
    assert!(
        chain(&additions).contains("surprise"),
        "{}",
        chain(&additions)
    );
    let omissions = Omissions::from_toml("surprise = 1").expect_err("an unknown key");
    assert_each_cause_is_printed_once(&omissions);
    assert!(!omissions.to_string().contains("surprise"), "{omissions}");
    assert!(
        chain(&omissions).contains("surprise"),
        "{}",
        chain(&omissions)
    );
}

/// What `program` prints to its standard error when run with `args`.
fn stderr_of(program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .output()
        .expect("the binary runs");
    assert!(!output.status.success());
    String::from_utf8(output.stderr).expect("UTF-8 on standard error")
}

/// The text the operating system gives for a file that does not exist.
const NOT_FOUND: &str = "No such file or directory";

#[test]
fn the_type_requirements_binary_prints_the_whole_chain_once() {
    let text = stderr_of(
        env!("CARGO_BIN_EXE_type_requirements"),
        &["--page", "absent.html", "67.0", "l"],
    );
    assert!(text.contains("cannot read absent.html"), "{text}");
    assert_eq!(text.matches(NOT_FOUND).count(), 1, "{text}");
}

#[test]
fn the_generator_binary_prints_the_whole_chain_of_a_bad_omissions_file_once() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let omissions = directory.path().join("omissions.toml");
    std::fs::write(&omissions, "surprise = 1\n").expect("the file is written");
    let declarations =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/additions/metadata.d.ts");
    let text = stderr_of(
        env!("CARGO_BIN_EXE_generate_from_typescript"),
        &[
            "--input-file",
            &declarations.display().to_string(),
            "--omissions",
            &omissions.display().to_string(),
        ],
    );
    assert!(text.contains("parsing "), "{text}");
    assert!(text.contains("not an omissions file"), "{text}");
    assert_eq!(text.matches("TOML parse error").count(), 1, "{text}");
}

#[test]
fn the_generator_binary_refuses_a_stated_input_that_does_not_exist() {
    let declarations =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/additions/metadata.d.ts");
    for option in [
        "--declarations",
        "--overlays",
        "--documentation-pages",
        "--registry",
        "--additions",
        "--omissions",
        "--text-kinds",
        "--api-versions",
    ] {
        let text = stderr_of(
            env!("CARGO_BIN_EXE_generate_from_typescript"),
            &[
                "--input-file",
                &declarations.display().to_string(),
                option,
                "absent-input",
            ],
        );
        assert!(
            text.contains(&format!("{option}: absent-input does not exist")),
            "{option}: {text}"
        );
    }
}

#[test]
fn the_generator_binary_refuses_to_name_an_input_outside_the_repository_root() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let omissions = directory.path().join("omissions.toml");
    std::fs::write(
        &omissions,
        "[[type]]\nname = \"ZzOmitted\"\nevidence = \"retrieve\"\n",
    )
    .expect("the file is written");
    let declarations =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/additions/metadata.d.ts");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let text = stderr_of(
        env!("CARGO_BIN_EXE_generate_from_typescript"),
        &[
            "--input-file",
            &declarations.display().to_string(),
            "--repository-root",
            &workspace.display().to_string(),
            "--omissions",
            &omissions.display().to_string(),
        ],
    );
    assert!(text.contains("--omissions: "), "{text}");
    assert!(text.contains("is not under the root"), "{text}");
    // The directory of the file holds it, and is the root of no repository.
    let text = stderr_of(
        env!("CARGO_BIN_EXE_generate_from_typescript"),
        &[
            "--input-file",
            &declarations.display().to_string(),
            "--repository-root",
            &directory.path().display().to_string(),
            "--omissions",
            &omissions.display().to_string(),
        ],
    );
    assert!(text.contains("--repository-root: "), "{text}");
    assert!(text.contains("has no `.git`"), "{text}");
}

#[test]
fn the_baseline_types_binary_prints_the_whole_chain_once() {
    let text = stderr_of(
        env!("CARGO_BIN_EXE_baseline_types"),
        &[
            "--describe",
            "absent.json",
            "--settings",
            "absent-settings.json",
            "--api-version",
            "68.0",
            "--label",
            "l",
        ],
    );
    assert!(text.contains("cannot access absent.json"), "{text}");
    assert_eq!(text.matches(NOT_FOUND).count(), 1, "{text}");
}
