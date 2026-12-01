//! [`DescribeFieldType`] and [`RustType`]: each of the 26 describe types maps to its one
//! documented Rust type, no other type reads, and the list mirrors `busbar-sf-types`.

use sf_typegen::sobjects::{DescribeFieldType, RustType, SObjectApi};
use std::path::Path;

/// Each describe type, its wire name, and the Rust type its variant's documentation names.
const MAPPING: [(DescribeFieldType, &str, RustType); 26] = [
    (DescribeFieldType::Id, "id", RustType::RecordId),
    (
        DescribeFieldType::Reference,
        "reference",
        RustType::RecordId,
    ),
    (DescribeFieldType::Boolean, "boolean", RustType::Bool),
    (DescribeFieldType::String, "string", RustType::String),
    (DescribeFieldType::TextArea, "textarea", RustType::String),
    (DescribeFieldType::Picklist, "picklist", RustType::Picklist),
    (
        DescribeFieldType::MultiPicklist,
        "multipicklist",
        RustType::MultiPicklist,
    ),
    (DescribeFieldType::Combobox, "combobox", RustType::String),
    (DescribeFieldType::Int, "int", RustType::I32),
    (DescribeFieldType::Long, "long", RustType::I64),
    (DescribeFieldType::Double, "double", RustType::F64),
    (DescribeFieldType::Currency, "currency", RustType::Decimal),
    (DescribeFieldType::Percent, "percent", RustType::F64),
    (DescribeFieldType::Date, "date", RustType::Date),
    (DescribeFieldType::DateTime, "datetime", RustType::DateTime),
    (DescribeFieldType::Time, "time", RustType::Time),
    (DescribeFieldType::Url, "url", RustType::String),
    (DescribeFieldType::Email, "email", RustType::String),
    (DescribeFieldType::Phone, "phone", RustType::String),
    (
        DescribeFieldType::EncryptedString,
        "encryptedstring",
        RustType::Secret,
    ),
    (DescribeFieldType::Base64, "base64", RustType::String),
    (DescribeFieldType::Address, "address", RustType::Address),
    (DescribeFieldType::Location, "location", RustType::Location),
    (DescribeFieldType::AnyType, "anyType", RustType::Json),
    (
        DescribeFieldType::ComplexValue,
        "complexvalue",
        RustType::ComplexValue,
    ),
    (DescribeFieldType::Json, "json", RustType::Json),
];

#[test]
fn all_lists_the_26_types_in_declaration_order_and_each_reads_its_wire_name() {
    let listed: Vec<DescribeFieldType> = MAPPING.iter().map(|(t, _, _)| *t).collect();
    assert_eq!(DescribeFieldType::ALL.to_vec(), listed);
    for (field_type, wire, _) in MAPPING {
        assert_eq!(
            serde_json::to_value(field_type).expect("serializes"),
            serde_json::json!(wire)
        );
        let read: DescribeFieldType =
            serde_json::from_value(serde_json::json!(wire)).expect("reads");
        assert_eq!(read, field_type);
    }
}

#[test]
fn each_type_maps_to_its_one_documented_rust_type() {
    for (field_type, wire, rust) in MAPPING {
        assert_eq!(field_type.rust_type(), rust, "{wire}");
    }
}

#[test]
fn a_type_outside_the_26_does_not_read_and_its_error_names_it() {
    for unknown in ["fancytext", "DateTime", "ID", "anytype", "text", ""] {
        let error = serde_json::from_value::<DescribeFieldType>(serde_json::json!(unknown))
            .expect_err("an unknown type");
        assert!(
            error.to_string().contains(&format!("`{unknown}`")),
            "{error}"
        );
    }
}

/// The serde names of the variants of the enum `name` in the file `path` of `busbar-sf-types`.
fn sf_types_wire_names(path: &str, name: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/src")
        .join(path);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let file = syn::parse_file(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let item = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Enum(e) if e.ident == name => Some(e),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no enum {name} in {path:?}"));
    item.variants
        .iter()
        .map(|variant| {
            let mut wire = variant.ident.to_string();
            for attr in variant.attrs.iter().filter(|a| a.path().is_ident("serde")) {
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        let value: syn::LitStr = meta.value()?.parse()?;
                        wire = value.value();
                    }
                    Ok(())
                });
            }
            wire
        })
        .collect()
}

/// The strings of the `DECLARED` constant of the `DeclaredEnum` implementation for the type `name`
/// in the file `path` of `busbar-sf-types`.
fn sf_types_declared_names(path: &str, name: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/src")
        .join(path);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let file = syn::parse_file(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let declared = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(item)
                if matches!(&*item.self_ty, syn::Type::Path(p) if p.path.is_ident(name)) =>
            {
                item.items.iter().find_map(|member| match member {
                    syn::ImplItem::Const(c) if c.ident == "DECLARED" => Some(&c.expr),
                    _ => None,
                })
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no DECLARED constant for {name} in {path:?}"));
    let syn::Expr::Reference(reference) = declared else {
        panic!("DECLARED of {name} is not a reference to an array");
    };
    let syn::Expr::Array(array) = &*reference.expr else {
        panic!("DECLARED of {name} is not an array");
    };
    array
        .elems
        .iter()
        .map(|element| match element {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => text.value(),
            other => panic!("an element of DECLARED of {name} is not a string: {other:?}"),
        })
        .collect()
}

#[test]
fn describe_field_type_mirrors_the_field_type_of_busbar_sf_types_by_wire_name() {
    let ours: Vec<String> = DescribeFieldType::ALL
        .iter()
        .map(|t| {
            serde_json::to_value(t)
                .expect("serializes")
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        ours,
        sf_types_declared_names("sobjects/field_type.rs", "FieldType")
    );
}

#[test]
fn sobject_api_mirrors_the_sobject_api_of_busbar_sf_types() {
    let ours: Vec<String> = [SObjectApi::Rest, SObjectApi::Tooling]
        .iter()
        .map(|a| {
            serde_json::to_value(a)
                .expect("serializes")
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        ours,
        sf_types_wire_names("sobjects/sobject_descriptor.rs", "SObjectApi")
    );
}
