//! `sf_typegen::type_requirements::BaselineTypes` and the `baseline_types` command, on the
//! fixtures under `tests/fixtures/baseline_types/`: a describe result of four entries and a
//! list of three settings components that also hold ids, user names and dates.

use sf_typegen::type_requirements::{
    BaselineReadError, BaselineTypes, BaselineTypesCommand, BaselineTypesError, NameListError,
    Source, UsageProblem,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn fixture(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/baseline_types")
        .join(file)
}

fn read(file: &str) -> String {
    std::fs::read_to_string(fixture(file)).expect("a fixture")
}

fn source() -> Source {
    Source {
        api_version: "68.0".to_owned(),
        label: "a plain org".to_owned(),
    }
}

fn built() -> BaselineTypes {
    BaselineTypes::from_inputs(source(), &read("describe.json"), &read("settings.json"))
        .expect("the fixtures are inputs")
}

fn names(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn every_xml_name_and_child_name_is_a_type_name_once() {
    assert_eq!(
        built().types,
        names(&[
            "ApexClass",
            "CustomLabel",
            "CustomLabels",
            "InstalledPackage",
            "Workflow",
            "WorkflowAlert",
            "WorkflowFieldUpdate",
        ])
    );
}

#[test]
fn each_listed_settings_component_is_a_settings_type_name_once() {
    assert_eq!(
        built().settings,
        names(&["AccountSettings", "ActivitiesSettings"])
    );
}

#[test]
fn the_source_is_recorded_and_the_format_is_current() {
    let baseline = built();
    assert_eq!(baseline.format, BaselineTypes::FORMAT);
    assert_eq!(baseline.sources, [source()]);
}

#[test]
fn ids_user_names_dates_and_other_keys_of_the_settings_input_do_not_reach_the_output() {
    let json = built().to_json().expect("serializes");
    for leaked in [
        "005cf00000P2bL5AAJ",
        "09Hcf0000000ABCDEF",
        "Jane Placeholder",
        "2031-04-05",
        "settings/Account.settings",
        "namespacePrefix",
        "ns",
    ] {
        if leaked == "ns" {
            assert!(!json.contains("\"ns\""), "{json}");
        } else {
            assert!(!json.contains(leaked), "{leaked} is in {json}");
        }
    }
}

#[test]
fn the_baseline_lists_a_type_or_a_settings_type() {
    let baseline = built();
    assert!(baseline.lists("Workflow"));
    assert!(baseline.lists("AccountSettings"));
    assert!(!baseline.lists("Account"));
    assert!(!baseline.lists("ActivitiesSettin"));
}

#[test]
fn the_json_is_sorted_deterministic_and_reads_back_equal() {
    let baseline = built();
    let json = baseline.to_json().expect("serializes");
    assert!(json.ends_with("}\n"));
    assert_eq!(built().to_json().expect("serializes"), json);
    assert_eq!(BaselineTypes::from_json(&json).expect("reads"), baseline);
    let first = json.find("\"ApexClass\"").expect("a type");
    let second = json.find("\"CustomLabel\"").expect("a type");
    assert!(first < second);
}

#[test]
fn reading_refuses_a_key_that_is_not_a_field_and_a_format_it_does_not_read() {
    let json = built().to_json().expect("serializes");
    let extra = json.replacen("\"format\": 1,", "\"format\": 1,\n  \"extra\": true,", 1);
    assert!(matches!(
        BaselineTypes::from_json(&extra),
        Err(BaselineReadError::Json(_))
    ));
    let version = json.replacen("\"format\": 1,", "\"format\": 2,", 1);
    assert!(matches!(
        BaselineTypes::from_json(&version),
        Err(BaselineReadError::UnsupportedFormat {
            found: 2,
            supported: 1
        })
    ));
    assert!(matches!(
        BaselineTypes::from_json("[]"),
        Err(BaselineReadError::Json(_))
    ));
}

#[test]
fn an_input_of_another_shape_or_with_an_empty_name_is_refused() {
    let describe = read("describe.json");
    let settings = read("settings.json");
    for (describe, settings, input) in [
        ("{\"result\": []}", settings.as_str(), "describe result"),
        (describe.as_str(), "{\"result\": {}}", "list of settings"),
        (describe.as_str(), "[]", "list of settings"),
    ] {
        match BaselineTypes::from_inputs(source(), describe, settings) {
            Err(BaselineReadError::Input { input: named, .. }) => assert_eq!(named, input),
            other => panic!("{input}: {other:?}"),
        }
    }
    let empty_type = "{\"result\": {\"metadataObjects\": [{\"xmlName\": \"\"}]}}";
    assert!(matches!(
        BaselineTypes::from_inputs(source(), empty_type, &settings),
        Err(BaselineReadError::EmptyName { .. })
    ));
    let empty_setting = "{\"result\": [{\"fullName\": \"\"}]}";
    assert!(matches!(
        BaselineTypes::from_inputs(source(), &describe, empty_setting),
        Err(BaselineReadError::EmptyName { .. })
    ));
}

fn args(out: &Path) -> Vec<String> {
    vec![
        "--describe".to_owned(),
        fixture("describe.json").display().to_string(),
        "--settings".to_owned(),
        fixture("settings.json").display().to_string(),
        "--api-version".to_owned(),
        "68.0".to_owned(),
        "--label".to_owned(),
        "a plain org".to_owned(),
        "--out".to_owned(),
        out.display().to_string(),
    ]
}

#[test]
fn the_command_writes_the_file_and_reports_the_counts() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let out = dir.path().join("schema").join("baseline-types.json");
    let command = BaselineTypesCommand::parse(args(&out)).expect("parses");
    let summary = command.run().expect("runs");
    let written = std::fs::read_to_string(&out).expect("the file is written");
    assert_eq!(BaselineTypes::from_json(&written).expect("reads"), built());
    assert_eq!(summary.baseline, built());
    let text = summary.to_string();
    assert!(text.contains("types: 7"), "{text}");
    assert!(text.contains("settings: 2"), "{text}");
    command.run().expect("runs again");
    assert_eq!(std::fs::read_to_string(&out).expect("the file"), written);
}

#[test]
fn the_commands_default_output_is_the_committed_file() {
    let mut without_out = args(Path::new("unused"));
    without_out.truncate(8);
    let command = BaselineTypesCommand::parse(without_out).expect("parses");
    assert_eq!(
        command.out,
        PathBuf::from("sf-typegen/schema/baseline-types.json")
    );
}

#[test]
fn the_command_refuses_a_missing_repeated_unknown_or_valueless_option() {
    let out = Path::new("out.json");
    let mut missing = args(out);
    missing.drain(0..2);
    let mut repeated = args(out);
    repeated.extend(["--label".to_owned(), "again".to_owned()]);
    let mut unknown = args(out);
    unknown.push("--nope".to_owned());
    let mut valueless = args(out);
    valueless.pop();
    let mut option_as_value = args(out);
    option_as_value[7] = "--out".to_owned();
    for bad in [missing, repeated, unknown, valueless, option_as_value] {
        assert!(
            matches!(
                BaselineTypesCommand::parse(bad.clone()),
                Err(BaselineTypesError::Usage { .. })
            ),
            "{bad:?}"
        );
    }
}

#[test]
fn a_usage_error_of_the_command_is_a_typed_problem_naming_the_option() {
    let out = Path::new("out.json");
    let mut missing = args(out);
    missing.drain(0..2);
    assert!(
        matches!(
            BaselineTypesCommand::parse(missing),
            Err(BaselineTypesError::Usage(UsageProblem::OptionNotGiven { option }))
                if option == "--describe"
        ),
        "an option that is not given"
    );
    let mut unknown = args(out);
    unknown.push("--nope".to_owned());
    assert!(matches!(
        BaselineTypesCommand::parse(unknown),
        Err(BaselineTypesError::Usage(UsageProblem::UnknownOption { option })) if option == "--nope"
    ));
    let mut repeated = args(out);
    repeated.extend(["--label".to_owned(), "again".to_owned()]);
    assert!(matches!(
        BaselineTypesCommand::parse(repeated),
        Err(BaselineTypesError::Usage(UsageProblem::RepeatedOption { option })) if option == "--label"
    ));
    let mut valueless = args(out);
    valueless.pop();
    assert!(matches!(
        BaselineTypesCommand::parse(valueless),
        Err(BaselineTypesError::Usage(UsageProblem::MissingValue { option })) if option == "--out"
    ));
}

#[test]
fn a_list_of_names_that_is_not_ascending_or_repeats_or_has_an_empty_name_is_refused_naming_it() {
    let json = |types: &str, settings: &str| {
        format!(r#"{{"format":1,"sources":[],"types":{types},"settings":{settings}}}"#)
    };
    let cases = [
        (
            json(r#"["B","A"]"#, "[]"),
            NameListError::Unsorted {
                list: "types".to_owned(),
                name: "A".to_owned(),
            },
        ),
        (
            json("[]", r#"["XSettings","XSettings"]"#),
            NameListError::Duplicate {
                list: "settings".to_owned(),
                name: "XSettings".to_owned(),
            },
        ),
        (
            json(r#"[""]"#, "[]"),
            NameListError::Empty {
                list: "types".to_owned(),
            },
        ),
    ];
    for (text, expected) in cases {
        match BaselineTypes::from_json(&text) {
            Err(BaselineReadError::Names(found)) => assert_eq!(found, expected, "{text}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}

#[test]
fn the_committed_file_loads_and_is_in_the_form_the_writer_gives() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/baseline-types.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    let committed = BaselineTypes::from_json(&text)
        .unwrap_or_else(|error| panic!("{} is a baseline file: {error}", path.display()));
    assert_eq!(committed.to_json().expect("serializes"), text);
    assert_eq!(committed.sources.len(), 1);
    assert!(!committed.types.is_empty());
    assert!(!committed.settings.is_empty());
    assert!(committed
        .settings
        .iter()
        .all(|name| name.ends_with("Settings")));
    assert!(committed.lists("CustomObject"));
}
