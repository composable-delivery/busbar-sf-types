//! The Rust a generation writes for each field, as `RustType` and `ListedValue` state it: a
//! restricted picklist's two forms, the derives by [`RustType::equality`], and
//! `RecordField::Record`, on the committed describes.

use super::committed_generation::{derives, Committed};
use super::real_inputs::count_items;
use sf_typegen::sobjects::{
    DescribeField, DescribeFieldType, DescribeSObject, Equality, RustType, ORG_VALUED_PICKLISTS,
    SECRET_FIELDS,
};
use std::collections::BTreeSet;

/// The table of [`RustType::equality`]'s doc, one arm per variant so a new variant is a
/// compile error here.
fn documented_equality(rust_type: RustType) -> Equality {
    match rust_type {
        RustType::RecordId
        | RustType::Bool
        | RustType::String
        | RustType::Picklist
        | RustType::MultiPicklist
        | RustType::I32
        | RustType::I64
        | RustType::Decimal
        | RustType::Date
        | RustType::DateTime
        | RustType::Time => Equality::EqAndHash,
        RustType::F64 | RustType::Address | RustType::Location => Equality::PartialEqOnly,
        RustType::Json | RustType::ComplexValue => Equality::EqOnly,
        RustType::Secret => Equality::None,
    }
}

const EVERY_RUST_TYPE: [RustType; 17] = [
    RustType::RecordId,
    RustType::Bool,
    RustType::String,
    RustType::Picklist,
    RustType::MultiPicklist,
    RustType::I32,
    RustType::I64,
    RustType::F64,
    RustType::Decimal,
    RustType::Date,
    RustType::DateTime,
    RustType::Time,
    RustType::Secret,
    RustType::Address,
    RustType::Location,
    RustType::Json,
    RustType::ComplexValue,
];

#[test]
fn rust_type_equality_is_the_documented_table() {
    for rust_type in EVERY_RUST_TYPE {
        assert_eq!(
            rust_type.equality(),
            documented_equality(rust_type),
            "{rust_type:?}"
        );
    }
    // Weakest to strongest, so a type's derive is the minimum over its fields.
    assert!(Equality::None < Equality::PartialEqOnly);
    assert!(Equality::PartialEqOnly < Equality::EqOnly);
    assert!(Equality::EqOnly < Equality::EqAndHash);
    for field_type in DescribeFieldType::ALL {
        let rust_type = field_type.rust_type();
        assert_eq!(rust_type.equality(), documented_equality(rust_type));
    }
}

fn is_secret(object: &str, field: &DescribeField) -> bool {
    field.field_type == DescribeFieldType::EncryptedString
        || SECRET_FIELDS
            .iter()
            .any(|s| s.object == object && s.field == field.name)
}

/// The equality of a field as the generation writes it: a secret is a `SecretString`
/// whatever its describe type, and a `values` type or value enum is `EqAndHash`.
fn field_equality(object: &str, field: &DescribeField) -> Equality {
    if is_secret(object, field) {
        Equality::None
    } else {
        documented_equality(field.field_type.rust_type())
    }
}

/// Whether `derived` is exactly the comparison traits of `equality`.
fn derives_exactly(derived: &BTreeSet<String>, equality: Equality) -> bool {
    let has = |name: &str| derived.contains(name);
    match equality {
        Equality::EqAndHash => has("PartialEq") && has("Eq") && has("Hash"),
        Equality::EqOnly => has("PartialEq") && has("Eq") && !has("Hash"),
        Equality::PartialEqOnly => has("PartialEq") && !has("Eq") && !has("Hash"),
        Equality::None => !has("PartialEq") && !has("Eq") && !has("Hash"),
    }
}

#[test]
fn each_record_without_secrets_and_new_type_derives_the_weakest_equality_of_its_fields() {
    let committed = Committed::generate();
    let mut checked = 0;
    for describe in committed.generated_objects() {
        let name = &describe.name;
        let weakest = |fields: &mut dyn Iterator<Item = &DescribeField>| {
            fields
                .map(|f| field_equality(name, f))
                .min()
                .unwrap_or(Equality::EqAndHash)
        };
        let record = weakest(&mut describe.fields.iter());
        let without = weakest(&mut describe.fields.iter().filter(|f| !is_secret(name, f)));
        let new = weakest(
            &mut describe
                .fields
                .iter()
                .filter(|f| f.createable && !is_secret(name, f)),
        );
        let mut types = vec![(name.clone(), record)];
        if describe.fields.iter().any(|f| is_secret(name, f)) {
            types.push((format!("{name}WithoutSecrets"), without));
        }
        if describe.createable {
            types.push((format!("New{name}"), new));
        }
        for (type_name, equality) in types {
            let item = committed
                .item(name, &type_name)
                .unwrap_or_else(|| panic!("{type_name} is not in {name}'s module"));
            let derived = derives(item);
            assert!(
                derives_exactly(&derived, equality),
                "{type_name} derives {derived:?}; its fields allow {equality:?}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 8, "only {checked} types checked");
}

/// The serde name of each variant of `item`, or `None` for an item that is not an enum of
/// unit variants.
fn unit_variant_names(item: &syn::Item) -> Option<BTreeSet<String>> {
    let syn::Item::Enum(e) = item else {
        return None;
    };
    let mut names = BTreeSet::new();
    for variant in &e.variants {
        if !matches!(variant.fields, syn::Fields::Unit) {
            return None;
        }
        let mut name = variant.ident.to_string();
        for attr in variant.attrs.iter().filter(|a| a.path().is_ident("serde")) {
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") {
                    let value: syn::LitStr = meta.value()?.parse()?;
                    name = value.value();
                }
                Ok(())
            });
        }
        names.insert(name);
    }
    Some(names)
}

fn restricted_listed(describe: &DescribeSObject) -> impl Iterator<Item = &DescribeField> {
    describe.fields.iter().filter(|f| {
        f.field_type == DescribeFieldType::Picklist
            && f.restricted_picklist
            && !is_secret(&describe.name, f)
            && !ORG_VALUED_PICKLISTS
                .iter()
                .any(|p| p.object == describe.name && p.field == f.name)
    })
}

#[test]
fn a_restricted_picklist_is_the_closed_enum_in_new_and_a_picklist_on_the_record() {
    let committed = Committed::generate();
    let mut checked = 0;
    for describe in committed.generated_objects() {
        let name = &describe.name;
        let record = committed.fields(name, name).expect("the record");
        let new = committed.fields(name, &format!("New{name}"));
        for field in restricted_listed(describe) {
            let path = format!("{name}.{}", field.name);
            let value = format!("{name}{}Value", field.name);
            assert_eq!(
                record.get(&field.name).map(String::as_str),
                Some(format!("Option<Picklist<{value}>>").as_str()),
                "{path}: the record holds Picklist<{value}>"
            );
            if let (Some(new), true) = (&new, field.createable) {
                let shape = new.get(&field.name).map(String::as_str);
                assert!(
                    shape == Some(value.as_str()) || shape == Some(&format!("Option<{value}>")),
                    "{path}: New{name} holds {shape:?}, not the closed {value}"
                );
            }
            let item = committed
                .item(name, &value)
                .unwrap_or_else(|| panic!("{path}: no enum {value}"));
            let variants = unit_variant_names(item)
                .unwrap_or_else(|| panic!("{path}: {value} is not an enum of unit variants"));
            let listed: BTreeSet<String> = field
                .picklist_values
                .iter()
                .map(|v| v.value.clone())
                .collect();
            assert_eq!(
                variants, listed,
                "{path}: {value} lists the describe's values"
            );
            assert_eq!(
                count_items(&committed.modules, |item| matches!(item,
                    syn::Item::Impl(i) if i.trait_.as_ref().is_some_and(|(p, _)|
                        p.segments.last().is_some_and(|s| s.ident == "ListedValue"))
                    && matches!(&*i.self_ty, syn::Type::Path(t)
                        if t.path.segments.last().is_some_and(|s| s.ident == value)))),
                1,
                "{path}: one impl ListedValue for {value}"
            );
            checked += 1;
        }
        // A picklist that is not restricted, or is org-valued, is text on both sides.
        for field in describe.fields.iter().filter(|f| {
            f.field_type == DescribeFieldType::Picklist
                && !is_secret(name, f)
                && !restricted_listed(describe).any(|r| r.name == f.name)
        }) {
            assert_eq!(
                record.get(&field.name).map(String::as_str),
                Some("Option<String>"),
                "{name}.{}",
                field.name
            );
        }
    }
    assert!(
        checked > 0,
        "no restricted picklist in the committed describes"
    );
}

#[test]
fn no_generated_value_enum_has_an_unrecognized_variant() {
    let committed = Committed::generate();
    let found = count_items(&committed.modules, |item| {
        matches!(item, syn::Item::Enum(e)
            if e.ident.to_string().ends_with("Value")
            && e.variants.iter().any(|v| v.ident == "Unrecognized"))
    });
    assert_eq!(found, 0, "value enums with an Unrecognized variant");
}

/// A module appended to the generated crate's `lib.rs`: each field enum's record and object,
/// and the signup body's checked types, run by `cargo test`.
fn record_checks(committed: &Committed) -> String {
    let mut out = String::from(
        "#[cfg(test)]\nmod record_field_checks {\n    \
         use crate::sobjects::{Record, RecordField};\n\n    \
         fn check<F: RecordField>(api_name: &str) {\n        \
         assert_eq!(F::object().api_name, api_name);\n        \
         assert!(std::ptr::eq(F::object(), <F::Record as Record>::DESCRIPTOR));\n        \
         assert!(<F::Record as Record>::FIELDS == F::ALL);\n    }\n\n",
    );
    let mut calls = String::new();
    for describe in committed.generated_objects() {
        let name = &describe.name;
        let module = &committed.krate.object(name).module;
        let snake = committed.krate.object(name).feature.replace('-', "_");
        out.push_str(&format!(
            "    #[allow(dead_code)]\n    fn same_{snake}(record: <crate::{module}::{name}Field as RecordField>::Record) -> crate::{module}::{name} {{ record }}\n"
        ));
        calls.push_str(&format!(
            "        check::<crate::{module}::{name}Field>(\"{name}\");\n"
        ));
    }
    out.push_str(&format!(
        "\n    #[test]\n    fn each_field_enum_names_its_record_and_object() {{\n{calls}    }}\n"
    ));
    out.push_str(SIGNUP_CHECKS);
    out.push_str("}\n");
    out
}

/// A checked field's rule refuses a body on read: the only member given is the bad value, so
/// the error is its rule's, before any missing field is reported.
const SIGNUP_CHECKS: &str = r#"
    fn refused<T: serde::de::DeserializeOwned + std::fmt::Debug>(member: &str, value: serde_json::Value, rule: String) {
        let body = serde_json::json!({ member: value });
        let error = serde_json::from_value::<T>(body).expect_err(member).to_string();
        assert!(error.contains(&rule), "{member}: {error} is not the rule {rule}");
    }

    #[test]
    fn a_signup_body_cannot_hold_an_org_name_or_username_that_fails_its_rule() {
        use crate::sobjects::scratch_org_info::{NewScratchOrgInfo, ScratchOrgInfo};
        use crate::values::{DurationDays, OrgName, Origin, Username};
        let org_name = "!".parse::<OrgName>().expect_err("refused").to_string();
        let username = "admin".parse::<Username>().expect_err("refused").to_string();
        let days = DurationDays::new(31).expect_err("refused").to_string();
        let origin = "http://example.com".parse::<Origin>().expect_err("refused").to_string();
        refused::<NewScratchOrgInfo>("OrgName", "!".into(), org_name.clone());
        refused::<NewScratchOrgInfo>("Username", "admin".into(), username.clone());
        refused::<NewScratchOrgInfo>("DurationDays", 31.into(), days.clone());
        refused::<ScratchOrgInfo>("DurationDays", 31.into(), days);
        refused::<ScratchOrgInfo>("LoginUrl", "http://example.com".into(), origin);
        // `NewOnly`: the record reads what the platform returned.
        let record: ScratchOrgInfo = serde_json::from_value(serde_json::json!({
            "OrgName": "!", "Username": "admin", "SignupUsername": "admin"
        })).expect("the record keeps the describe's text");
        assert!(format!("{record:?}").contains("admin"));
        #[cfg(feature = "sobject-user")]
        {
            refused::<crate::sobjects::user::NewUser>("Username", "admin".into(), username);
            let _: crate::sobjects::user::User =
                serde_json::from_value(serde_json::json!({"Username": "admin"})).expect("text");
        }
    }
"#;

#[test]
fn the_generated_field_enums_and_checked_types_hold_at_run_time() {
    let committed = Committed::generate();
    committed.krate.append_to_lib(&record_checks(&committed));
    let features: Vec<&str> = committed
        .krate
        .written
        .iter()
        .filter(|o| committed.generated_objects().any(|d| d.name == o.api_name))
        .map(|o| o.feature.as_str())
        .collect();
    // Only the objects' features: each must turn on the `values` features it needs.
    committed.krate.cargo(&["test", "--lib"], &features);
}
