//! `busbar_sf_types::record_id`: [`RecordId`] and [`KeyPrefix`] behave as documented.
//!
//! Every ID here is synthetic: a key prefix and zeros, never an ID of an org.

use busbar_sf_types::record_id::{
    KeyPrefix, ParseKeyPrefixError, ParseRecordIdError, RecordId, RECORD_ID_PATTERN,
};
use proptest::prelude::*;
use serde_json::{json, Value};

/// The checksum of the 15 `characters` of a case-sensitive ID, as [`RecordId`]'s
/// documentation states it, written again here as the reference.
fn reference_checksum(characters: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";
    characters
        .as_bytes()
        .chunks(5)
        .map(|group| {
            let index = group
                .iter()
                .enumerate()
                .filter(|(_, byte)| byte.is_ascii_uppercase())
                .map(|(position, _)| 1usize << position)
                .sum::<usize>();
            char::from(ALPHABET[index])
        })
        .collect()
}

/// Whether `text` matches the JSON Schema pattern `pattern`, as a validator reads it.
pub(crate) fn matches_pattern(pattern: &str, text: &str) -> bool {
    let validator = jsonschema::validator_for(&json!({"type": "string", "pattern": pattern}))
        .expect("the pattern is a valid JSON Schema regular expression");
    validator.is_valid(&Value::String(text.to_owned()))
}

fn parse(text: &str) -> Result<RecordId, ParseRecordIdError> {
    text.parse()
}

#[test]
fn the_documented_ids_normalise_to_their_documented_18_characters() {
    for (given, normalised) in [
        ("001000000000001", "001000000000001AAA"),
        ("0Pa000000000001", "0Pa000000000001CAA"),
        ("0PS000000000001", "0PS000000000001GAA"),
        ("005000000000001", "005000000000001AAA"),
    ] {
        let id = parse(given).expect("a 15-character ID");
        assert_eq!(id.as_str(), normalised);
        assert_eq!(id.to_string(), normalised);
        assert_eq!(id.as_case_sensitive_str(), given);
        assert_eq!(parse(normalised), Ok(id));
        assert_eq!(format!("{id:?}"), format!("RecordId({normalised:?})"));
    }
}

#[test]
fn a_wrong_or_lower_case_checksum_is_refused() {
    assert_eq!(
        parse("001000000000001AAB"),
        Err(ParseRecordIdError::Checksum)
    );
    assert_eq!(
        parse("001000000000001aaa"),
        Err(ParseRecordIdError::Checksum)
    );
}

#[test]
fn the_length_is_checked_before_the_characters() {
    for length in [0, 1, 3, 14, 16, 17, 19, 36] {
        let text = "-".repeat(length);
        assert_eq!(parse(&text), Err(ParseRecordIdError::Length { length }));
    }
    // A length in bytes: one two-byte character makes 15 characters 16 bytes.
    assert_eq!(
        parse("00100000000000é"),
        Err(ParseRecordIdError::Length { length: 16 })
    );
    assert_eq!(
        parse("0010000-0000001"),
        Err(ParseRecordIdError::Character { position: 7 })
    );
    assert_eq!(
        parse("001000000000001AA-"),
        Err(ParseRecordIdError::Character { position: 17 })
    );
}

#[test]
fn the_key_prefix_is_the_first_three_characters() {
    let id = parse("0Pa000000000001").expect("an ID");
    assert_eq!(id.key_prefix(), KeyPrefix::from_static("0Pa"));
    assert_eq!(id.key_prefix().as_str(), "0Pa");
}

#[test]
fn a_record_id_serializes_as_its_18_characters_and_reads_either_form() {
    let id = parse("001000000000001").expect("an ID");
    assert_eq!(
        serde_json::to_value(id).expect("serializes"),
        json!("001000000000001AAA")
    );
    for text in ["001000000000001", "001000000000001AAA"] {
        let read: RecordId = serde_json::from_value(json!(text)).expect("reads");
        assert_eq!(read, id);
    }
    for refused in [
        json!("001000000000001AAB"),
        json!("0010"),
        json!(1),
        json!(null),
    ] {
        assert!(
            serde_json::from_value::<RecordId>(refused.clone()).is_err(),
            "{refused} read as a record ID"
        );
    }
}

#[test]
fn a_parse_error_does_not_hold_the_text() {
    let text = "00X000000000001ZZZ";
    let error = parse(text).expect_err("a wrong checksum");
    assert!(!error.to_string().contains(text));
    assert!(!format!("{error:?}").contains(text));
}

#[test]
fn key_prefix_parses_three_letters_or_digits_and_checks_the_length_first() {
    let prefix: KeyPrefix = "0Pa".parse().expect("a key prefix");
    assert_eq!(prefix, KeyPrefix::from_static("0Pa"));
    assert_eq!(prefix.to_string(), "0Pa");
    assert_eq!(format!("{prefix:?}"), "KeyPrefix(\"0Pa\")");
    assert_eq!(
        "0P".parse::<KeyPrefix>(),
        Err(ParseKeyPrefixError::Length { length: 2 })
    );
    assert_eq!(
        "--".parse::<KeyPrefix>(),
        Err(ParseKeyPrefixError::Length { length: 2 })
    );
    assert_eq!(
        "0-a".parse::<KeyPrefix>(),
        Err(ParseKeyPrefixError::Character { position: 1 })
    );
    assert_eq!(
        ParseKeyPrefixError::Length { length: 2 }.to_string(),
        "a key prefix has 3 characters, not 2"
    );
    assert_eq!(
        serde_json::to_value(prefix).expect("serializes"),
        json!("0Pa")
    );
    let read: KeyPrefix = serde_json::from_value(json!("0Pa")).expect("reads");
    assert_eq!(read, prefix);
    assert!(serde_json::from_value::<KeyPrefix>(json!("0Pa0")).is_err());
}

#[test]
#[should_panic(expected = "a key prefix has three characters")]
fn key_prefix_from_static_panics_on_a_wrong_length() {
    let _ = KeyPrefix::from_static("0P");
}

#[test]
#[should_panic(expected = "a key prefix is ASCII letters and digits")]
fn key_prefix_from_static_panics_on_a_wrong_character() {
    let _ = KeyPrefix::from_static("0-a");
}

#[cfg(feature = "schemars")]
#[test]
fn the_schemas_are_strings_and_the_record_id_schema_has_the_pattern() {
    let id = serde_json::to_value(schemars::schema_for!(RecordId)).expect("serializes");
    assert_eq!(id["type"], "string");
    assert_eq!(id["pattern"], RECORD_ID_PATTERN);
    let prefix = serde_json::to_value(schemars::schema_for!(KeyPrefix)).expect("serializes");
    assert_eq!(prefix["type"], "string", "{prefix}");
}

/// Text of 0 to 20 characters, mostly ASCII letters and digits.
fn id_like() -> impl Strategy<Value = String> {
    prop_oneof![
        "[A-Za-z0-9]{15}",
        "[A-Za-z0-9]{18}",
        "[A-Za-z0-9]{0,20}",
        "[A-Za-z0-9 _.-]{15,18}",
    ]
}

proptest! {
    #[test]
    fn a_15_character_id_gains_the_documented_checksum(text in "[A-Za-z0-9]{15}") {
        let id = parse(&text).map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(id.as_case_sensitive_str(), text.as_str());
        prop_assert_eq!(id.as_str().to_owned(), format!("{text}{}", reference_checksum(&text)));
        prop_assert_eq!(parse(id.as_str()), Ok(id));
        let json = serde_json::to_value(id).map_err(|e| TestCaseError::fail(format!("{e}")))?;
        prop_assert_eq!(json, Value::String(id.as_str().to_owned()));
    }

    #[test]
    fn an_18_character_id_is_accepted_exactly_when_its_checksum_matches(text in "[A-Za-z0-9]{18}") {
        let expected = reference_checksum(&text[..15]);
        let result = parse(&text);
        if text[15..] == expected {
            prop_assert_eq!(result.map(|id| id.as_str().to_owned()), Ok(text.clone()));
        } else {
            prop_assert_eq!(result, Err(ParseRecordIdError::Checksum));
        }
    }

    #[test]
    fn every_accepted_text_matches_the_pattern_and_a_matching_15_character_text_is_accepted(
        text in id_like()
    ) {
        let matches = matches_pattern(RECORD_ID_PATTERN, &text);
        match parse(&text) {
            Ok(_) => prop_assert!(matches, "{text:?} parsed but does not match the pattern"),
            Err(ParseRecordIdError::Checksum) => prop_assert!(matches, "{text:?}"),
            Err(_) => prop_assert!(!matches, "{text:?} matches the pattern but is refused"),
        }
    }
}
