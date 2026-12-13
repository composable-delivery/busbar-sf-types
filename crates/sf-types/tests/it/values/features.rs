//! [`Features`]: `;`-separated names, as one text value.

use busbar_sf_types::values::Features;
use proptest::prelude::*;
use serde_json::json;

#[test]
fn the_text_splits_at_semicolons_leaving_out_empty_names() {
    for (text, names, written) in [
        (
            "API;AuthorApex",
            &["API", "AuthorApex"][..],
            "API;AuthorApex",
        ),
        (
            "PersonAccounts:1;MultiCurrency",
            &["PersonAccounts:1", "MultiCurrency"],
            "PersonAccounts:1;MultiCurrency",
        ),
        (";;API;;", &["API"], "API"),
        ("", &[], ""),
        (";", &[], ""),
    ] {
        let Ok(features) = text.parse::<Features>();
        assert_eq!(features.names(), names, "{text:?}");
        assert_eq!(features.to_string(), written);
        assert_eq!(Features::from(text.to_owned()), features);
        assert_eq!(String::from(features.clone()), written);
    }
    assert!(Features::default().names().is_empty());
}

#[test]
fn its_json_form_is_the_joined_text_and_every_text_reads() {
    let features: Features = serde_json::from_value(json!("API;AuthorApex")).expect("reads");
    assert_eq!(features.names(), ["API", "AuthorApex"]);
    assert_eq!(
        serde_json::to_value(&features).expect("writes"),
        json!("API;AuthorApex")
    );
    assert!(serde_json::from_value::<Features>(json!(["API"])).is_err());
}

proptest! {
    #[test]
    fn any_text_reads_and_its_names_round_trip(text in "[A-Za-z0-9:;]{0,40}") {
        let Ok(features) = text.parse::<Features>();
        let expected: Vec<&str> = text.split(';').filter(|n| !n.is_empty()).collect();
        prop_assert_eq!(features.names(), expected.as_slice());
        let Ok(again) = features.to_string().parse::<Features>();
        prop_assert_eq!(again, features);
    }
}
