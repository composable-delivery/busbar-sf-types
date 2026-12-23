//! An empty element on an optional field parses as absent for an enum, a number and a boolean,
//! in each spelling Salesforce writes it.

use busbar_sf_types::declared_enum::DeclaredEnum;
use busbar_sf_types::descriptor::UndeclaredValue;
use busbar_sf_types::dyn_component::parse_component;
use busbar_sf_types::metadata::identity::Certificate;
use busbar_sf_types::metadata::objects::{CustomObjectTranslation, Gender};
use busbar_sf_types::settings::org_settings::AccountSettings;
use busbar_sf_types::traits::{XmlError, XmlSerializable};

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// The three spellings of an empty element named `name`.
fn spellings(name: &str) -> [String; 3] {
    [
        format!("<{name}></{name}>"),
        format!("<{name}/>"),
        format!("<{name}>  \n </{name}>"),
    ]
}

fn document(root: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<{root} xmlns="{NAMESPACE}">
    {body}
</{root}>"#
    )
}

/// The spellings of the empty element `name` on `root` for which `absent` does not hold of the
/// parsed value, with the error or value found.
fn failing_spellings<T: XmlSerializable>(
    root: &str,
    name: &str,
    absent: impl Fn(&T) -> bool,
) -> Vec<String> {
    spellings(name)
        .into_iter()
        .filter_map(|body| match T::from_metadata_xml(&document(root, &body)) {
            Ok(value) if absent(&value) => None,
            Ok(_) => Some(format!("{body:?}: parsed as present")),
            Err(error) => Some(format!("{body:?}: {error}")),
        })
        .collect()
}

#[test]
fn an_empty_optional_enum_is_none() {
    let failures = failing_spellings::<CustomObjectTranslation>(
        "CustomObjectTranslation",
        "gender",
        |value| value.gender.is_none(),
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

/// An empty element consumes exactly its own element: the fields before and after it parse.
#[test]
fn the_fields_around_an_empty_element_still_parse() {
    for empty in spellings("keySize") {
        for bool_empty in spellings("privateKeyExportable") {
            let body = format!(
                "<caSigned>true</caSigned>{empty}<masterLabel>after</masterLabel>\
                 {bool_empty}<fullName>last</fullName>"
            );
            let parsed = Certificate::from_metadata_xml(&document("Certificate", &body))
                .unwrap_or_else(|error| panic!("{body:?}: {error}"));
            assert!(parsed.ca_signed, "{body:?}");
            assert_eq!(parsed.key_size, None, "{body:?}");
            assert_eq!(parsed.master_label, "after", "{body:?}");
            assert_eq!(parsed.private_key_exportable, None, "{body:?}");
            assert_eq!(parsed.full_name.as_deref(), Some("last"), "{body:?}");
        }
    }
    for empty in spellings("gender") {
        let body = format!("{empty}<nameFieldLabel>after</nameFieldLabel>");
        let parsed =
            CustomObjectTranslation::from_metadata_xml(&document("CustomObjectTranslation", &body))
                .unwrap_or_else(|error| panic!("{body:?}: {error}"));
        assert_eq!(parsed.gender, None, "{body:?}");
        assert_eq!(
            parsed.name_field_label.as_deref(),
            Some("after"),
            "{body:?}"
        );
    }
}

#[test]
fn an_empty_optional_number_is_none() {
    let failures = failing_spellings::<Certificate>("Certificate", "keySize", |value| {
        value.key_size.is_none()
    });
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn an_empty_optional_bool_is_none() {
    let failures =
        failing_spellings::<Certificate>("Certificate", "privateKeyExportable", |value| {
            value.private_key_exportable.is_none()
        });
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn an_empty_optional_string_stays_an_empty_string() {
    let present = |value: &Certificate| value.full_name.as_deref().is_some_and(str::is_empty);
    // The whitespace-only spelling keeps its whitespace; the other two are the empty string.
    let failures =
        failing_spellings::<Certificate>("Certificate", "fullName", |value| !present(value));
    assert_eq!(failures.len(), 2, "{failures:#?}");
    let padded = document("Certificate", "<fullName>  \n </fullName>");
    let parsed = Certificate::from_metadata_xml(&padded).expect("a valid document");
    assert_eq!(parsed.full_name.as_deref(), Some("  \n "));
}

/// A number or a boolean that does not parse is an error. For an enum, see
/// `an_optional_enum_refuses_an_undeclared_value_and_an_empty_one_is_none`.
#[test]
fn a_non_empty_invalid_value_is_still_an_error() {
    let cases = [
        ("Certificate", "<keySize>big</keySize>"),
        (
            "Certificate",
            "<privateKeyExportable>maybe</privateKeyExportable>",
        ),
    ];
    for (root, body) in cases {
        let xml = document(root, body);
        assert!(parse_component(root, &xml).is_err(), "{body}");
    }
}

#[test]
fn present_values_still_parse() {
    let xml = document(
        "Certificate",
        "<keySize>2048</keySize><privateKeyExportable>true</privateKeyExportable>",
    );
    let parsed = Certificate::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(parsed.key_size, Some(2048));
    assert_eq!(parsed.private_key_exportable, Some(true));
    let xml = document("CustomObjectTranslation", "<gender>Feminine</gender>");
    let parsed = CustomObjectTranslation::from_metadata_xml(&xml).expect("a valid document");
    assert!(parsed.gender.is_some());
}

#[test]
fn padded_values_parse_as_they_did_before() {
    let xml = document(
        "Certificate",
        "<keySize> 2048 </keySize><privateKeyExportable> true </privateKeyExportable>",
    );
    let parsed = Certificate::from_metadata_xml(&xml).expect("padded numbers and booleans parse");
    assert_eq!(parsed.key_size, Some(2048));
    assert_eq!(parsed.private_key_exportable, Some(true));
    // An enum value is not trimmed, so padded text is not the declared value it pads.
    assert_names_undeclared_gender(&gender_refusal("<gender> Feminine </gender>"), " Feminine ");
}

/// The one undeclared value a `CustomObjectTranslation` whose body is `body` is refused for.
fn gender_refusal(body: &str) -> UndeclaredValue {
    match CustomObjectTranslation::from_metadata_xml(&document("CustomObjectTranslation", body)) {
        Err(XmlError::UndeclaredValues(mut values)) if values.len() == 1 => values.remove(0),
        other => panic!("{body:?}: not refused for one undeclared value: {other:?}"),
    }
}

/// Asserts that `value` says `text` is not a value of `Gender`: it holds the path of the
/// element, the text, and the enum, whose declared values are every value `Gender` declares.
fn assert_names_undeclared_gender(value: &UndeclaredValue, text: &str) {
    assert_eq!(value.path(), "CustomObjectTranslation/gender", "{text:?}");
    assert_eq!(value.text(), text);
    assert_eq!(
        value.enum_type().declared_values(),
        Gender::DECLARED,
        "{text:?}"
    );
}

/// An optional enum refuses a value it does not declare, with an error that holds the path of
/// the element, the text and the enum that declares the values, and reads a declared value as
/// its variant; an empty element stays `None`.
#[test]
fn an_optional_enum_refuses_an_undeclared_value_and_an_empty_one_is_none() {
    let read = |body: &str| {
        CustomObjectTranslation::from_metadata_xml(&document("CustomObjectTranslation", body))
            .unwrap_or_else(|error| panic!("{body:?}: {error}"))
            .gender
    };
    assert_eq!(read("<gender>Feminine</gender>"), Some(Gender::Feminine));
    assert_names_undeclared_gender(&gender_refusal("<gender>Plural</gender>"), "Plural");
    assert_names_undeclared_gender(
        &gender_refusal("<fullName>t</fullName><gender>Plural</gender>"),
        "Plural",
    );
    for empty in spellings("gender") {
        assert_eq!(read(&empty), None, "{empty:?}");
    }
    let parsed = CustomObjectTranslation::from_metadata_xml(&document(
        "CustomObjectTranslation",
        "<fullName>t</fullName><gender>Feminine</gender>",
    ))
    .expect("a valid document");
    let written = parsed.to_metadata_xml().expect("serializes");
    assert!(written.contains("<gender>Feminine</gender>"), "{written}");
}

/// Parses `body` as `root` and writes it back.
fn round_trip(root: &str, body: &str) -> String {
    let component = parse_component(root, &document(root, body)).expect("a valid document");
    component.erased_to_metadata_xml().expect("serializes")
}

#[test]
fn serialization_after_a_parse_is_unchanged() {
    // Captured from this code before the empty-element handling was added.
    let certificate = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<Certificate xmlns=\"http://soap.sforce.com/2006/04/metadata\"><fullName>c</fullName>",
        "<caSigned>false</caSigned><keySize>2048</keySize><masterLabel>m</masterLabel>",
        "<privateKeyExportable>false</privateKeyExportable></Certificate>"
    );
    let translation = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<CustomObjectTranslation xmlns=\"http://soap.sforce.com/2006/04/metadata\">",
        "<fullName>t</fullName><gender>Feminine</gender></CustomObjectTranslation>"
    );
    let account = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<AccountSettings xmlns=\"http://soap.sforce.com/2006/04/metadata\">",
        "<enableAccountDiscovery>true</enableAccountDiscovery></AccountSettings>"
    );
    assert_eq!(
        round_trip(
            "Certificate",
            "<fullName>c</fullName><keySize>2048</keySize><masterLabel>m</masterLabel>\
             <privateKeyExportable>false</privateKeyExportable>"
        ),
        certificate
    );
    assert_eq!(
        round_trip(
            "CustomObjectTranslation",
            "<fullName>t</fullName><gender>Feminine</gender>"
        ),
        translation
    );
    assert_eq!(
        round_trip(
            "AccountSettings",
            "<enableAccountDiscovery>true</enableAccountDiscovery>"
        ),
        account
    );
    // A parsed value of the typed struct writes the same bytes.
    let parsed = AccountSettings::from_metadata_xml(&document(
        "AccountSettings",
        "<enableAccountDiscovery>true</enableAccountDiscovery>",
    ))
    .expect("a valid document");
    assert_eq!(parsed.to_metadata_xml().expect("serializes"), account);
}

/// JSON null on a field read through the empty-element function is `None`, like a plain
/// optional field; an absent field is `None` and a valid value is `Some`.
#[test]
fn json_null_on_an_optional_field_is_none() {
    let parsed: Certificate = serde_json::from_str(
        r#"{"caSigned": true, "masterLabel": "m", "keySize": null, "privateKeyExportable": null}"#,
    )
    .expect("null reads as None");
    assert_eq!(parsed.key_size, None);
    assert_eq!(parsed.private_key_exportable, None);
    let parsed: CustomObjectTranslation =
        serde_json::from_str(r#"{"gender": null}"#).expect("null reads as None");
    assert_eq!(parsed.gender, None);
}

#[test]
fn a_json_field_that_is_absent_is_none() {
    let parsed: Certificate = serde_json::from_str(r#"{"caSigned": true, "masterLabel": "m"}"#)
        .expect("absent fields are None");
    assert_eq!(parsed.key_size, None);
    assert_eq!(parsed.private_key_exportable, None);
}

#[test]
fn a_json_value_on_an_optional_field_is_some() {
    let parsed: Certificate = serde_json::from_str(
        r#"{"caSigned": true, "masterLabel": "m", "keySize": 2048, "privateKeyExportable": true}"#,
    )
    .expect("valid values");
    assert_eq!(parsed.key_size, Some(2048));
    assert_eq!(parsed.private_key_exportable, Some(true));
    let parsed: CustomObjectTranslation =
        serde_json::from_str(r#"{"gender": "Feminine"}"#).expect("a declared value");
    assert_eq!(parsed.gender, Some(Gender::Feminine));
}

#[test]
fn a_json_value_of_the_wrong_type_is_still_an_error() {
    for json in [
        r#"{"caSigned": true, "masterLabel": "m", "keySize": "big"}"#,
        r#"{"caSigned": true, "masterLabel": "m", "privateKeyExportable": "maybe"}"#,
        r#"{"caSigned": true, "masterLabel": "m", "keySize": true}"#,
    ] {
        assert!(serde_json::from_str::<Certificate>(json).is_err(), "{json}");
    }
}
