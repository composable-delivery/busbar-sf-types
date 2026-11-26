//! [`FieldType`]: the 26 describe types of API version 68.0, each read and written as the
//! describe names it.

use busbar_sf_types::open_enum::OpenEnum;
use busbar_sf_types::sobjects::FieldType;
use serde_json::json;

/// Every declared variant with the describe's name for it, as the documentation lists them.
pub(crate) const WIRE_NAMES: [(FieldType, &str); 26] = [
    (FieldType::Id, "id"),
    (FieldType::Reference, "reference"),
    (FieldType::Boolean, "boolean"),
    (FieldType::String, "string"),
    (FieldType::TextArea, "textarea"),
    (FieldType::Picklist, "picklist"),
    (FieldType::MultiPicklist, "multipicklist"),
    (FieldType::Combobox, "combobox"),
    (FieldType::Int, "int"),
    (FieldType::Long, "long"),
    (FieldType::Double, "double"),
    (FieldType::Currency, "currency"),
    (FieldType::Percent, "percent"),
    (FieldType::Date, "date"),
    (FieldType::DateTime, "datetime"),
    (FieldType::Time, "time"),
    (FieldType::Url, "url"),
    (FieldType::Email, "email"),
    (FieldType::Phone, "phone"),
    (FieldType::EncryptedString, "encryptedstring"),
    (FieldType::Base64, "base64"),
    (FieldType::Address, "address"),
    (FieldType::Location, "location"),
    (FieldType::AnyType, "anyType"),
    (FieldType::ComplexValue, "complexvalue"),
    (FieldType::Json, "json"),
];

#[test]
fn each_type_reads_and_writes_its_describe_name() {
    for (field_type, name) in WIRE_NAMES {
        assert_eq!(
            serde_json::to_value(&field_type).expect("writes"),
            json!(name)
        );
        let read: FieldType = serde_json::from_value(json!(name)).expect("reads");
        assert_eq!(read, field_type);
    }
}

#[test]
fn the_declared_names_are_the_wire_names_in_order() {
    let declared: Vec<&str> = WIRE_NAMES.iter().map(|(_, name)| *name).collect();
    assert_eq!(<FieldType as OpenEnum>::DECLARED, declared.as_slice());
    for (field_type, name) in WIRE_NAMES {
        assert_eq!(field_type.as_str(), name);
        assert_eq!(FieldType::from_wire(name), field_type);
    }
}

#[test]
fn an_unlisted_type_reads_into_the_catch_all_and_writes_back_unchanged() {
    // A declared name is matched exactly, so a different case or padding is not declared.
    for unlisted in [
        "vector", "DateTime", "ID", "text", "anytype", " id", "id ", "\u{a0}id",
    ] {
        let read: FieldType = serde_json::from_value(json!(unlisted)).expect(unlisted);
        assert_eq!(read, FieldType::Other(unlisted.to_owned()), "{unlisted:?}");
        assert_eq!(
            serde_json::to_value(&read).expect("writes"),
            json!(unlisted)
        );
    }
}

#[test]
fn blank_text_and_a_value_that_is_not_text_are_refused() {
    for blank in ["", " ", "\t\n", "\u{3000}"] {
        assert!(
            serde_json::from_value::<FieldType>(json!(blank)).is_err(),
            "{blank:?}"
        );
    }
    for not_text in [json!(1), json!(null), json!(["id"]), json!({"type": "id"})] {
        assert!(serde_json::from_value::<FieldType>(not_text).is_err());
    }
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_lists_the_declared_names_and_accepts_any_other_non_blank_string() {
    let schema = serde_json::to_value(schemars::schema_for!(FieldType)).expect("serializes");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");
    for (_, name) in WIRE_NAMES {
        assert!(validator.is_valid(&json!(name)), "{name}");
    }
    assert!(validator.is_valid(&json!("vector")));
    for refused in [json!(""), json!(" "), json!(1), json!(null)] {
        assert!(!validator.is_valid(&refused), "{refused}");
    }
    let listed = &schema["anyOf"][0]["enum"];
    assert_eq!(listed, &json!(<FieldType as OpenEnum>::DECLARED));
}
