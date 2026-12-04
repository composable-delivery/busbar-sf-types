//! [`SObjectName`] and [`DescribeTypeName`]: the rules, their order, and the signatures that
//! take a checked name.

use sf_typegen::sobjects::{
    generate_records, CommandError, DescribeTypeName, ParseDescribeTypeNameError,
    ParseSObjectNameError, SObjectApi, SObjectCommand, SObjectGenerationError, SObjectName,
    DESCRIBE_TYPE_NAME_MAX_LEN, SOBJECT_NAME_MAX_LEN,
};
use std::path::{Path, PathBuf};

const USER: SObjectName = SObjectName::from_static("User");

#[test]
fn a_valid_name_reads_writes_and_compares_as_its_text() {
    let longest = format!("A{}", "b".repeat(SOBJECT_NAME_MAX_LEN - 1));
    for valid in [
        "User",
        "ScratchOrgInfo",
        "Thing__c",
        "ns__Invoice__c",
        "A",
        "A1_b2",
        "x__y__z",
        longest.as_str(),
    ] {
        assert_eq!(SObjectName::check(valid), Ok(()), "{valid}");
        let name: SObjectName = valid.parse().expect("valid");
        assert_eq!(name.as_str(), valid);
        assert_eq!(name.to_string(), valid);
        assert_eq!(name, valid);
        assert!(name == *valid);
        assert_eq!(String::from(name.clone()), valid);
        assert_eq!(SObjectName::try_from(valid.to_owned()), Ok(name.clone()));
        assert_eq!(
            serde_json::to_value(&name).expect("writes"),
            serde_json::json!(valid)
        );
        let read: SObjectName = serde_json::from_value(serde_json::json!(valid)).expect("reads");
        assert_eq!(read, name);
    }
    assert_eq!(USER, "User");
    assert_eq!(USER, "User".parse::<SObjectName>().expect("valid"));
}

#[test]
fn each_rule_has_its_refusal() {
    use ParseSObjectNameError::{Character, Empty, Segment, TooLong};
    let too_long = format!("A{}", "b".repeat(SOBJECT_NAME_MAX_LEN));
    for (refused, error) in [
        ("", Empty),
        (too_long.as_str(), TooLong),
        ("../User", Character),
        ("User.json", Character),
        ("Us er", Character),
        ("Us\u{e9}r", Character),
        ("User-Name", Character),
        ("User_", Segment),
        ("_User", Segment),
        ("1User", Segment),
        ("__c", Segment),
        ("Thing__", Segment),
        ("Thing___c", Segment),
        ("ns__Thing_x__c_", Segment),
        ("a__b__c__d", Segment),
        ("ns__1x__c", Segment),
    ] {
        assert_eq!(SObjectName::check(refused), Err(error), "{refused:?}");
        assert_eq!(refused.parse::<SObjectName>(), Err(error), "{refused:?}");
        assert_eq!(SObjectName::try_from(refused.to_owned()), Err(error));
        assert!(serde_json::from_value::<SObjectName>(serde_json::json!(refused)).is_err());
    }
}

#[test]
fn the_first_broken_rule_in_the_table_order_is_returned() {
    use ParseSObjectNameError::{Character, Segment, TooLong};
    // Too long and of bad characters: `TooLong` (2) before `Character` (3).
    let long_path = "../".repeat(30);
    assert!(long_path.len() > SOBJECT_NAME_MAX_LEN);
    assert_eq!(SObjectName::check(&long_path), Err(TooLong));
    // Too long and of bad segments: `TooLong` before `Segment` (4).
    let long_segment = format!("_{}", "a".repeat(SOBJECT_NAME_MAX_LEN));
    assert_eq!(SObjectName::check(&long_segment), Err(TooLong));
    // A bad character and a bad segment: `Character` before `Segment`.
    assert_eq!(SObjectName::check("_User."), Err(Character));
    assert_eq!(SObjectName::check("__-"), Err(Character));
    // Exactly at the limit, the next rule decides.
    let at_limit = format!("_{}", "a".repeat(SOBJECT_NAME_MAX_LEN - 1));
    assert_eq!(SObjectName::check(&at_limit), Err(Segment));
}

#[test]
fn the_length_limit_counts_bytes() {
    assert_eq!(SOBJECT_NAME_MAX_LEN, 80);
    let at = "a".repeat(SOBJECT_NAME_MAX_LEN);
    assert_eq!(SObjectName::check(&at), Ok(()));
    let over = "a".repeat(SOBJECT_NAME_MAX_LEN + 1);
    assert_eq!(
        SObjectName::check(&over),
        Err(ParseSObjectNameError::TooLong)
    );
}

#[test]
fn from_static_is_const_and_check_is_const() {
    const CHECKED: Result<(), ParseSObjectNameError> = SObjectName::check("ns__Invoice__c");
    const REFUSED: Result<(), ParseSObjectNameError> = SObjectName::check("../User");
    const INVOICE: SObjectName = SObjectName::from_static("ns__Invoice__c");
    assert_eq!(CHECKED, Ok(()));
    assert_eq!(REFUSED, Err(ParseSObjectNameError::Character));
    assert_eq!(INVOICE.as_str(), "ns__Invoice__c");
}

#[test]
#[should_panic(expected = "not an sObject API name")]
fn from_static_panics_on_a_name_that_breaks_a_rule_outside_a_const() {
    let literal: &'static str = std::hint::black_box("../User");
    let _ = SObjectName::from_static(literal);
}

#[test]
fn no_refusal_holds_the_refused_text() {
    let marker = "MARKER.acme.my.salesforce.com";
    let error = marker.parse::<SObjectName>().expect_err("refused");
    assert!(!format!("{error} {error:?}").contains("MARKER"));
    let error = marker.parse::<DescribeTypeName>().expect_err("refused");
    assert!(!format!("{error} {error:?}").contains("MARKER"));
}

#[test]
fn a_describe_type_name_is_1_to_32_ascii_letters() {
    assert_eq!(DESCRIBE_TYPE_NAME_MAX_LEN, 32);
    let longest = "a".repeat(DESCRIBE_TYPE_NAME_MAX_LEN);
    for valid in ["fancytext", "anyType", "X", longest.as_str()] {
        let name: DescribeTypeName = valid.parse().expect("valid");
        assert_eq!(name.as_str(), valid);
        assert_eq!(name.to_string(), valid);
        assert_eq!(String::from(name.clone()), valid);
        assert_eq!(
            DescribeTypeName::try_from(valid.to_owned()),
            Ok(name.clone())
        );
        assert_eq!(
            serde_json::to_value(&name).expect("writes"),
            serde_json::json!(valid)
        );
    }
    let too_long = "a".repeat(DESCRIBE_TYPE_NAME_MAX_LEN + 1);
    for refused in [
        "",
        too_long.as_str(),
        "acme.my.salesforce.com",
        "fancy_text",
        "text2",
        "fancy text",
        "t\u{e9}xt",
    ] {
        assert_eq!(
            refused.parse::<DescribeTypeName>(),
            Err(ParseDescribeTypeNameError),
            "{refused:?}"
        );
        assert!(serde_json::from_value::<DescribeTypeName>(serde_json::json!(refused)).is_err());
    }
}

/// The signature of [`generate_records`].
type GenerateRecords =
    fn(&Path, &[(SObjectApi, SObjectName)]) -> Result<PathBuf, SObjectGenerationError>;

/// The signatures that take a checked name: a `&str` does not compile in their place.
#[test]
fn generation_and_the_command_take_checked_names() {
    let _: GenerateRecords = generate_records;
    fn takes_names<I: IntoIterator<Item = (SObjectApi, SObjectName)>>(objects: I) -> I {
        objects
    }
    let _ = takes_names([(SObjectApi::Rest, USER)]);
    let filter = SObjectCommand::Filter {
        raw_dir: PathBuf::from("raw"),
        api: SObjectApi::Rest,
        objects: vec![USER],
        out_dir: PathBuf::from("describe"),
        target: sf_typegen::sobjects::SObjectTarget::BusbarSfTypes,
    };
    assert!(matches!(filter, SObjectCommand::Filter { objects, .. } if objects == [USER]));
}

#[test]
fn an_objects_entry_that_is_not_a_name_is_a_usage_error_naming_its_position_not_its_text() {
    for args in [
        vec![
            "filter",
            "--raw",
            "raw",
            "--api",
            "rest",
            "--objects",
            "User,../MARKER",
        ],
        vec!["generate", "--objects", "rest:User,tooling:../MARKER"],
        vec!["generate", "--objects", "rest:User,rest:"],
    ] {
        match SObjectCommand::parse(args.clone()) {
            Err(CommandError::Usage { message }) => {
                assert!(!message.contains("MARKER"), "{args:?}: {message}");
                assert!(message.contains('2'), "{args:?}: the position: {message}");
            }
            other => panic!("{args:?}: {other:?}"),
        }
    }
}
