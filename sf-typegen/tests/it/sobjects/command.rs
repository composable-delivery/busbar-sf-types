//! [`SObjectCommand`] and [`generate_records`]: the documented command lines.

use sf_typegen::sobjects::{
    generate_records, CommandError, SObjectApi, SObjectCommand, SObjectGenerationError,
    SObjectName, SObjectTarget,
};
use std::path::PathBuf;

#[test]
fn filter_parses_its_documented_options_and_defaults_its_output() {
    let command = SObjectCommand::parse([
        "filter",
        "--raw",
        "describes",
        "--api",
        "rest",
        "--objects",
        "Account,Contact",
        "--out",
        "describe",
        "--dependent",
    ])
    .expect("parses");
    assert_eq!(
        command,
        SObjectCommand::Filter {
            raw_dir: PathBuf::from("describes"),
            api: SObjectApi::Rest,
            objects: vec![
                SObjectName::from_static("Account"),
                SObjectName::from_static("Contact")
            ],
            out_dir: PathBuf::from("describe"),
            target: SObjectTarget::DependentCrate,
        }
    );
    let defaulted =
        SObjectCommand::parse(["filter", "--raw", "r", "--api", "tooling", "--objects", "A"])
            .expect("parses");
    assert_eq!(
        defaulted,
        SObjectCommand::Filter {
            raw_dir: PathBuf::from("r"),
            api: SObjectApi::Tooling,
            objects: vec![SObjectName::from_static("A")],
            out_dir: PathBuf::from("sf-typegen/describe"),
            target: SObjectTarget::BusbarSfTypes,
        }
    );
}

#[test]
fn generate_parses_its_documented_options_and_defaults() {
    let command = SObjectCommand::parse([
        "generate",
        "--describe",
        "describe",
        "--objects",
        "rest:Account,tooling:Contact",
        "--module-dir",
        "src/sobjects",
        "--dependent",
    ])
    .expect("parses");
    let SObjectCommand::Generate {
        describe_dir,
        objects,
        output,
        target,
    } = command
    else {
        panic!("not a generate command");
    };
    assert_eq!(describe_dir, PathBuf::from("describe"));
    assert_eq!(
        objects,
        [
            (SObjectApi::Rest, SObjectName::from_static("Account")),
            (SObjectApi::Tooling, SObjectName::from_static("Contact"))
        ]
    );
    assert_eq!(output.module_dir, PathBuf::from("src/sobjects"));
    assert_eq!(target, SObjectTarget::DependentCrate);

    let SObjectCommand::Generate {
        describe_dir,
        objects,
        output,
        target,
    } = SObjectCommand::parse(["generate"]).expect("parses")
    else {
        panic!("not a generate command");
    };
    assert_eq!(describe_dir, PathBuf::from("sf-typegen/describe"));
    let listed: Vec<(SObjectApi, SObjectName)> = sf_typegen::categories::SOBJECTS
        .iter()
        .map(|l| (l.api, SObjectName::from_static(l.api_name)))
        .collect();
    assert_eq!(objects, listed, "the default is every listed object");
    assert_eq!(
        output.module_dir,
        PathBuf::from("crates/sf-types/src/sobjects")
    );
    assert_eq!(
        output.manifest,
        Some(PathBuf::from("crates/sf-types/Cargo.toml"))
    );
    assert_eq!(target, SObjectTarget::BusbarSfTypes);
}

#[test]
fn changes_parses_its_options() {
    assert_eq!(
        SObjectCommand::parse(["changes", "--old", "a", "--new", "b"]).expect("parses"),
        SObjectCommand::Changes {
            old_dir: PathBuf::from("a"),
            new_dir: PathBuf::from("b"),
            out: None
        }
    );
    assert_eq!(
        SObjectCommand::parse(["changes", "--old", "a", "--new", "b", "--out", "c.md"])
            .expect("parses"),
        SObjectCommand::Changes {
            old_dir: PathBuf::from("a"),
            new_dir: PathBuf::from("b"),
            out: Some(PathBuf::from("c.md"))
        }
    );
}

#[test]
fn an_unknown_command_or_option_a_missing_value_or_a_bad_api_is_a_usage_error() {
    let refused: [&[&str]; 6] = [
        &["publish"],
        &[],
        &["generate", "--colour"],
        &["filter", "--raw"],
        &["filter", "--raw", "r", "--api", "soap", "--objects", "A"],
        &["changes", "--old", "a"],
    ];
    for args in refused {
        assert!(
            matches!(
                SObjectCommand::parse(args.iter().copied()),
                Err(CommandError::Usage { .. })
            ),
            "{args:?}"
        );
    }
}

#[test]
fn generate_records_without_out_dir_is_an_io_error() {
    if std::env::var_os("OUT_DIR").is_some() {
        eprintln!("SKIPPED generate_records_without_out_dir_is_an_io_error: OUT_DIR is set");
        return;
    }
    let describe = tempfile::tempdir().expect("a directory");
    assert!(matches!(
        generate_records(
            describe.path(),
            &[(SObjectApi::Rest, SObjectName::from_static("User"))]
        ),
        Err(SObjectGenerationError::Io { .. })
    ));
}
