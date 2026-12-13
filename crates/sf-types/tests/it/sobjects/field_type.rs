//! [`FieldType`]: the 26 describe types of API version 68.0, each read and written as the
//! describe names it.

use busbar_sf_types::declared_enum::DeclaredEnum;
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
            serde_json::to_value(field_type).expect("writes"),
            json!(name)
        );
        let read: FieldType = serde_json::from_value(json!(name)).expect("reads");
        assert_eq!(read, field_type);
    }
}

#[test]
fn the_declared_names_are_the_wire_names_in_order() {
    let declared: Vec<&str> = WIRE_NAMES.iter().map(|(_, name)| *name).collect();
    assert_eq!(FieldType::DECLARED, declared.as_slice());
    for (field_type, name) in WIRE_NAMES {
        assert_eq!(field_type.as_str(), name);
        assert_eq!(FieldType::declared(name), Some(field_type));
    }
}

/// A `match` with an arm for each of the 26 types and no wildcard: it compiles only while
/// the enum has no other variant.
#[test]
fn a_match_on_the_declared_types_is_exhaustive() {
    for (field_type, name) in WIRE_NAMES {
        let matched = match field_type {
            FieldType::Id => "id",
            FieldType::Reference => "reference",
            FieldType::Boolean => "boolean",
            FieldType::String => "string",
            FieldType::TextArea => "textarea",
            FieldType::Picklist => "picklist",
            FieldType::MultiPicklist => "multipicklist",
            FieldType::Combobox => "combobox",
            FieldType::Int => "int",
            FieldType::Long => "long",
            FieldType::Double => "double",
            FieldType::Currency => "currency",
            FieldType::Percent => "percent",
            FieldType::Date => "date",
            FieldType::DateTime => "datetime",
            FieldType::Time => "time",
            FieldType::Url => "url",
            FieldType::Email => "email",
            FieldType::Phone => "phone",
            FieldType::EncryptedString => "encryptedstring",
            FieldType::Base64 => "base64",
            FieldType::Address => "address",
            FieldType::Location => "location",
            FieldType::AnyType => "anyType",
            FieldType::ComplexValue => "complexvalue",
            FieldType::Json => "json",
        };
        assert_eq!(matched, name);
    }
}

#[test]
fn an_unlisted_type_is_an_error_that_holds_it_and_lists_the_declared_names() {
    // A declared name is matched exactly, so a different case or padding is not declared,
    // and blank text is not declared either.
    for unlisted in [
        "vector", "DateTime", "ID", "text", "anytype", " id", "id ", "\u{a0}id", "", " ", "\t\n",
        "\u{3000}",
    ] {
        assert_eq!(FieldType::declared(unlisted), None, "{unlisted:?}");
        let error = serde_json::from_value::<FieldType>(json!(unlisted))
            .expect_err(unlisted)
            .to_string();
        assert!(
            error.starts_with(&format!("unknown variant `{unlisted}`, expected one of ")),
            "{unlisted:?}: {error}"
        );
        for (_, name) in WIRE_NAMES {
            assert!(
                error.contains(&format!("`{name}`")),
                "{unlisted:?}: {error}"
            );
        }
    }
}

#[test]
fn a_value_that_is_not_text_is_refused() {
    for not_text in [json!(1), json!(null), json!(["id"]), json!({"type": "id"})] {
        assert!(serde_json::from_value::<FieldType>(not_text).is_err());
    }
}

#[cfg(feature = "schemars")]
#[test]
fn the_schema_lists_the_declared_names_and_accepts_nothing_else() {
    let schema = serde_json::to_value(schemars::schema_for!(FieldType)).expect("serializes");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");
    for (_, name) in WIRE_NAMES {
        assert!(validator.is_valid(&json!(name)), "{name}");
    }
    for refused in [
        json!("vector"),
        json!("ID"),
        json!(""),
        json!(" "),
        json!(1),
        json!(null),
    ] {
        assert!(!validator.is_valid(&refused), "{refused}");
    }
    assert_eq!(schema["type"], json!("string"));
    assert_eq!(schema["enum"], json!(FieldType::DECLARED));
}
