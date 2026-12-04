//! [`Username`]: an email address form of at most 80 characters, by [`USERNAME_PATTERN`].

use super::schema_accepts;
use busbar_sf_types::values::{ParseUsernameError, Username, USERNAME_PATTERN};
use proptest::prelude::*;
use serde_json::json;

/// `local@` and a domain, padded with `a`s to `chars` characters.
fn of_length(chars: usize) -> String {
    let tail = "@example.com";
    format!("{}{tail}", "a".repeat(chars - tail.len()))
}

#[test]
fn the_documented_names_are_accepted_and_held_as_given() {
    for text in [
        "admin@example.com",
        "Admin.User+ci@example.co.uk",
        "a_b-c@sub-domain_1.example.org",
        "ci@x.y",
        of_length(80).as_str(),
    ] {
        let name: Username = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
        assert_eq!(String::from(name.clone()), text);
        assert_eq!(Username::try_from(text.to_owned()), Ok(name.clone()));
        assert_eq!(serde_json::to_value(&name).expect("writes"), json!(text));
        assert_eq!(
            serde_json::from_value::<Username>(json!(text)).ok(),
            Some(name)
        );
    }
    // Compared exactly, not without regard to case.
    let lower: Username = "admin@example.com".parse().expect("valid");
    let upper: Username = "ADMIN@example.com".parse().expect("valid");
    assert_ne!(lower, upper);
}

#[test]
fn each_documented_refusal_has_its_error() {
    use ParseUsernameError::{Control, NotAnEmailAddress, TooLong};
    assert_eq!(Username::MAX_CHARS, 80);
    for (text, error) in [
        (of_length(81), TooLong),
        ("admin".to_owned(), NotAnEmailAddress),
        ("admin@example".to_owned(), NotAnEmailAddress),
        ("a@b".to_owned(), NotAnEmailAddress),
        ("a@@example.com".to_owned(), NotAnEmailAddress),
        ("a@b@example.com".to_owned(), NotAnEmailAddress),
        ("a b@example.com".to_owned(), NotAnEmailAddress),
        ("adm\u{ed}n@example.com".to_owned(), NotAnEmailAddress),
        ("admin@.example.com".to_owned(), NotAnEmailAddress),
        ("admin@example.com.".to_owned(), NotAnEmailAddress),
        ("\"a\"@example.com".to_owned(), NotAnEmailAddress),
        ("admin@exa\u{a0}mple.com".to_owned(), NotAnEmailAddress),
        (String::new(), NotAnEmailAddress),
        ("admin\t@example.com".to_owned(), Control),
        ("admin\u{80}@example.com".to_owned(), Control),
        ("admin\u{FEFF}@example.com".to_owned(), Control),
        ("admin\u{200B}@example.com".to_owned(), Control),
    ] {
        assert_eq!(text.parse::<Username>(), Err(error), "{text:?}");
        assert!(serde_json::from_value::<Username>(json!(text)).is_err());
    }
    // Length is checked first, then control characters, then the form.
    let long_control = format!("\u{FEFF}{}", of_length(80));
    assert_eq!(long_control.parse::<Username>(), Err(TooLong));
    assert_eq!("\u{FEFF}admin".parse::<Username>(), Err(Control));
    // Characters, not bytes: 80 two-byte characters are not too long, only refused by form.
    let wide = "\u{e9}".repeat(80);
    assert_eq!(wide.parse::<Username>(), Err(NotAnEmailAddress));
}

#[cfg(feature = "schemars")]
#[test]
fn its_schema_is_a_string_with_the_pattern_and_at_most_80_characters() {
    let schema = serde_json::to_value(schemars::schema_for!(Username)).expect("serializes");
    assert_eq!(schema["type"], "string", "{schema}");
    assert_eq!(schema["pattern"], USERNAME_PATTERN);
    assert_eq!(schema["maxLength"], 80);
}

proptest! {
    #[test]
    fn from_str_accepts_exactly_what_the_schema_accepts(
        text in "[A-Za-z0-9_.+@\\- \u{e9}\u{FEFF}\t\"]{0,20}(@[a-z.\\-]{0,8})?[a-z.]{0,4}"
    ) {
        prop_assert_eq!(
            text.parse::<Username>().is_ok(),
            schema_accepts(USERNAME_PATTERN, Some(Username::MAX_CHARS), &text),
            "{:?}", text
        );
    }

    #[test]
    fn near_the_limit_from_str_and_the_schema_agree(local in 60_usize..75) {
        let text = format!("{}@example.com", "a".repeat(local));
        prop_assert_eq!(
            text.parse::<Username>().is_ok(),
            schema_accepts(USERNAME_PATTERN, Some(Username::MAX_CHARS), &text)
        );
    }
}
