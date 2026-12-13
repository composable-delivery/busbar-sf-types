//! [`OrgName`]: 1 to 80 ASCII characters, by [`ORG_NAME_PATTERN`].

use super::schema_accepts;
use busbar_sf_types::values::{OrgName, ParseOrgNameError, ORG_NAME_PATTERN};
use proptest::prelude::*;
use serde_json::json;

#[test]
fn the_documented_names_are_accepted_and_held_as_given() {
    let longest = "A".repeat(80);
    for text in [
        "Example Corp",
        "A",
        "9",
        "ci_org-1.dev",
        "A b",
        "Ends.",
        longest.as_str(),
    ] {
        let name: OrgName = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
        assert_eq!(String::from(name.clone()), text);
        assert_eq!(OrgName::try_from(text.to_owned()), Ok(name.clone()));
        assert_eq!(serde_json::to_value(&name).expect("writes"), json!(text));
        assert_eq!(
            serde_json::from_value::<OrgName>(json!(text)).ok(),
            Some(name)
        );
    }
}

#[test]
fn each_documented_refusal_has_its_error() {
    use ParseOrgNameError::{Blank, Control, Disallowed, TooLong};
    assert_eq!(OrgName::MAX_CHARS, 80);
    for (text, error) in [
        ("A".repeat(81), TooLong),
        (" ".repeat(81), TooLong),
        (String::new(), Blank),
        ("   ".to_owned(), Blank),
        ("\u{3000}".to_owned(), Blank),
        ("CI\u{80}".to_owned(), Control),
        ("CI\torg".to_owned(), Control),
        ("\t".to_owned(), Control),
        ("CI\u{FEFF}".to_owned(), Control),
        ("CI!".to_owned(), Disallowed),
        ("Caf\u{e9}".to_owned(), Disallowed),
        (" Example".to_owned(), Disallowed),
        ("Example ".to_owned(), Disallowed),
        ("_Example".to_owned(), Disallowed),
        ("CI\u{a0}org".to_owned(), Disallowed),
    ] {
        assert_eq!(text.parse::<OrgName>(), Err(error), "{text:?}");
        assert!(serde_json::from_value::<OrgName>(json!(text)).is_err());
    }
}

#[cfg(feature = "schemars")]
#[test]
fn its_schema_is_a_string_of_1_to_80_characters_with_the_pattern() {
    let schema = serde_json::to_value(schemars::schema_for!(OrgName)).expect("serializes");
    assert_eq!(schema["type"], "string", "{schema}");
    assert_eq!(schema["pattern"], ORG_NAME_PATTERN);
    assert_eq!(schema["minLength"], 1);
    assert_eq!(schema["maxLength"], 80);
}

proptest! {
    #[test]
    fn from_str_accepts_exactly_what_the_schema_accepts(
        text in "[A-Za-z0-9 _.\\-!\u{e9}\u{a0}\t\u{80}]{0,12}"
    ) {
        prop_assert_eq!(
            text.parse::<OrgName>().is_ok(),
            schema_accepts(ORG_NAME_PATTERN, Some(OrgName::MAX_CHARS), &text),
            "{:?}", text
        );
    }

    #[test]
    fn near_the_limit_from_str_and_the_schema_agree(chars in 78_usize..83) {
        let text = "a".repeat(chars);
        prop_assert_eq!(
            text.parse::<OrgName>().is_ok(),
            schema_accepts(ORG_NAME_PATTERN, Some(OrgName::MAX_CHARS), &text)
        );
    }
}
