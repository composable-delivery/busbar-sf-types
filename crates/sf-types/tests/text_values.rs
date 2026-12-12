//! The texts [`ObjectName`] and [`FieldPath`] accept and refuse, the reason of each refusal,
//! and how the three types of `text` read and write as JSON.

use busbar_sf_types::text::{
    ApiNameError, FieldPath, Formula, ObjectName, ParseFieldPathError, API_NAME_PATTERN,
    FIELD_PATH_PATTERN,
};

/// API names, each of which is an [`ObjectName`].
const API_NAMES: &[&str] = &[
    "A",
    "Account",
    "Invoice__c",
    "ns__Invoice__c",
    "a1_b2",
    "X_",
];

/// Texts that are not API names, each with why.
const NOT_API_NAMES: &[(&str, ApiNameError)] = &[
    ("", ApiNameError::Empty),
    ("1Account", ApiNameError::InvalidStart { character: '1' }),
    ("_Account", ApiNameError::InvalidStart { character: '_' }),
    (" Account", ApiNameError::InvalidStart { character: ' ' }),
    ("Éclair", ApiNameError::InvalidStart { character: 'É' }),
    (
        "Account ",
        ApiNameError::InvalidCharacter { character: ' ' },
    ),
    (
        "Account\n",
        ApiNameError::InvalidCharacter { character: '\n' },
    ),
    (
        "Account.Name",
        ApiNameError::InvalidCharacter { character: '.' },
    ),
    (
        "Invoice-c",
        ApiNameError::InvalidCharacter { character: '-' },
    ),
    ("Café", ApiNameError::InvalidCharacter { character: 'é' }),
];

#[test]
fn an_object_name_is_an_api_name() {
    for text in API_NAMES {
        let name: ObjectName = text.parse().unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(name.as_str(), *text);
        assert_eq!(name.to_string(), *text);
        assert_eq!(ObjectName::try_from((*text).to_owned()), Ok(name));
    }
    for (text, reason) in NOT_API_NAMES {
        let error = text.parse::<ObjectName>().expect_err(text);
        assert_eq!(error.reason(), *reason, "{text:?}");
        assert_eq!(error.text(), *text);
        assert_eq!(error.into_text(), *text);
    }
}

#[test]
fn a_field_path_is_two_api_names_joined_by_one_separator() {
    for object in API_NAMES {
        for field in API_NAMES {
            let text = format!("{object}.{field}");
            let path: FieldPath = text.parse().unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(path.object(), *object);
            assert_eq!(path.field(), *field);
            assert_eq!(path.as_str(), text);
        }
    }
    for (part, reason) in NOT_API_NAMES {
        // A part that holds a `.` moves the separator, so it is not the part under test.
        if part.contains('.') {
            continue;
        }
        let as_object = format!("{part}.Name");
        assert_eq!(
            as_object.parse::<FieldPath>(),
            Err(ParseFieldPathError::Object {
                text: as_object.clone(),
                reason: *reason
            })
        );
        let as_field = format!("Account.{part}");
        assert_eq!(
            as_field.parse::<FieldPath>(),
            Err(ParseFieldPathError::Field {
                text: as_field.clone(),
                reason: *reason
            })
        );
    }
    for text in ["", "Account", "Invoice__c"] {
        let error = text.parse::<FieldPath>().expect_err(text);
        assert_eq!(
            error,
            ParseFieldPathError::NoSeparator {
                text: text.to_owned()
            }
        );
        assert_eq!(error.text(), text);
        assert_eq!(error.into_text(), text);
    }
    assert_eq!(
        "Account.Owner.Name".parse::<FieldPath>(),
        Err(ParseFieldPathError::Field {
            text: "Account.Owner.Name".to_owned(),
            reason: ApiNameError::InvalidCharacter { character: '.' }
        })
    );
}

#[test]
fn a_refusal_states_the_text_and_the_reason() {
    assert_eq!(
        "2024 Invoices"
            .parse::<ObjectName>()
            .expect_err("a digit first")
            .to_string(),
        "\"2024 Invoices\" is not the name of an object: the name starts with '2', which is \
         not an ASCII letter"
    );
    assert_eq!(
        "Account."
            .parse::<FieldPath>()
            .expect_err("no field")
            .to_string(),
        "\"Account.\" is not the path of a field: its field name: the name is empty"
    );
    assert_eq!(
        "Industry"
            .parse::<FieldPath>()
            .expect_err("no separator")
            .to_string(),
        "\"Industry\" is not the path of a field: it has no `.` between an object and a field"
    );
}

#[test]
fn each_type_is_a_json_string_and_a_checked_one_refuses_another_form() {
    let name: ObjectName = "Invoice__c".parse().expect("an object name");
    let path: FieldPath = "Invoice__c.Amount__c".parse().expect("a field path");
    let formula = Formula::from("Amount__c > 0");
    assert_eq!(
        serde_json::to_string(&name).expect("JSON"),
        "\"Invoice__c\""
    );
    assert_eq!(
        serde_json::to_string(&path).expect("JSON"),
        "\"Invoice__c.Amount__c\""
    );
    assert_eq!(
        serde_json::to_string(&formula).expect("JSON"),
        "\"Amount__c > 0\""
    );
    assert_eq!(
        serde_json::from_str::<ObjectName>("\"Invoice__c\"").expect("an object name"),
        name
    );
    assert_eq!(
        serde_json::from_str::<FieldPath>("\"Invoice__c.Amount__c\"").expect("a field path"),
        path
    );
    assert_eq!(
        serde_json::from_str::<Formula>("\"\"").expect("a formula"),
        Formula::default()
    );

    let refused = serde_json::from_str::<ObjectName>("\"\"").expect_err("the empty text");
    assert!(
        refused.to_string().contains("the name is empty"),
        "{refused}"
    );
    let refused = serde_json::from_str::<FieldPath>("\"Amount__c\"").expect_err("no separator");
    assert!(refused.to_string().contains("\"Amount__c\""), "{refused}");
}

#[test]
fn a_formula_accepts_every_text() {
    for text in ["", " ", "Amount > 1000", "\"New\"", "a.b.c", "é"] {
        let Ok(formula) = text.parse::<Formula>();
        assert_eq!(formula.as_str(), text);
        assert_eq!(Formula::from(text.to_owned()), formula);
    }
}

#[test]
fn the_pattern_of_a_field_path_is_two_api_name_patterns() {
    let body = API_NAME_PATTERN
        .strip_prefix('^')
        .and_then(|pattern| pattern.strip_suffix('$'))
        .expect("the pattern is anchored at both ends");
    assert_eq!(FIELD_PATH_PATTERN, format!(r"^{body}\.{body}$"));
}

#[cfg(feature = "text-pattern")]
#[test]
fn each_pattern_matches_exactly_the_texts_its_type_accepts() {
    use busbar_sf_types::values::TextPattern;

    let api_name = TextPattern::new(API_NAME_PATTERN);
    let field_path = TextPattern::new(FIELD_PATH_PATTERN);
    let texts = API_NAMES
        .iter()
        .copied()
        .chain(NOT_API_NAMES.iter().map(|(text, _)| *text));
    for text in texts {
        assert_eq!(
            api_name.is_match(text),
            text.parse::<ObjectName>().is_ok(),
            "{text:?}"
        );
        for path in [format!("{text}.Name"), format!("Account.{text}")] {
            assert_eq!(
                field_path.is_match(&path),
                path.parse::<FieldPath>().is_ok(),
                "{path:?}"
            );
        }
    }
}

#[cfg(feature = "schemars")]
#[test]
fn the_json_schema_of_a_checked_type_is_a_string_with_its_pattern() {
    for (schema, pattern) in [
        (schemars::schema_for!(ObjectName), API_NAME_PATTERN),
        (schemars::schema_for!(FieldPath), FIELD_PATH_PATTERN),
    ] {
        let schema = serde_json::to_value(&schema).expect("a schema is JSON");
        assert_eq!(schema["type"], "string", "{schema}");
        assert_eq!(schema["pattern"], pattern, "{schema}");
    }
}
