//! The records generated from the committed describes under `sf-typegen/describe`, read as
//! Rust: the shared inputs of [`record_shapes`](super::record_shapes),
//! [`relationships`](super::relationships) and [`value_type_fields`](super::value_type_fields).

use super::describes::committed_inputs;
use super::real_inputs::struct_fields;
use super::record_crate::RecordCrate;
use crate::generated::parse_modules;
use sf_typegen::sobjects::{DescribeSObject, SObjectApi};
use std::collections::{BTreeMap, BTreeSet};

/// The committed inputs, their generation and its modules parsed.
pub(crate) struct Committed {
    /// The committed filtered describes.
    pub inputs: Vec<(SObjectApi, DescribeSObject)>,
    /// The crate generated from them.
    pub krate: RecordCrate,
    /// Its modules, by path from `crate`.
    pub modules: BTreeMap<String, syn::File>,
}

impl Committed {
    /// Generates the records of every committed describe.
    pub(crate) fn generate() -> Self {
        let inputs = committed_inputs();
        assert!(!inputs.is_empty(), "no committed describe");
        let refs: Vec<(SObjectApi, &DescribeSObject)> =
            inputs.iter().map(|(a, d)| (*a, d)).collect();
        let krate = RecordCrate::generate(&refs);
        let modules = parse_modules(&krate.src);
        Self {
            inputs,
            krate,
            modules,
        }
    }

    /// The describes of the objects with no `declared_type`, whose structs the sObject
    /// generator writes.
    pub(crate) fn generated_objects(&self) -> impl Iterator<Item = &DescribeSObject> {
        self.inputs.iter().map(|(_, d)| d).filter(|d| {
            sf_typegen::categories::SOBJECTS
                .iter()
                .any(|l| l.api_name == d.name && l.declared_type.is_none())
        })
    }

    /// The path from `crate` of `object`'s record module.
    pub(crate) fn module(&self, object: &str) -> String {
        format!("crate::{}", self.krate.object(object).module)
    }

    /// The serde name and shape of each field of the struct `name` in `object`'s module.
    pub(crate) fn fields(&self, object: &str, name: &str) -> Option<BTreeMap<String, String>> {
        struct_fields(&self.modules, &self.module(object), name)
    }

    /// The item named `name` in `object`'s module, at its top level.
    pub(crate) fn item(&self, object: &str, name: &str) -> Option<&syn::Item> {
        self.modules[&self.module(object)]
            .items
            .iter()
            .find(|item| item_name(item).is_some_and(|n| n == name))
    }

    /// The items of the inline module `inner` (such as `references`) of `object`'s module,
    /// or an empty list when it has none.
    pub(crate) fn inline_items(&self, object: &str, inner: &str) -> Vec<&syn::Item> {
        self.modules[&self.module(object)]
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Mod(m) if m.ident == inner => m.content.as_ref(),
                _ => None,
            })
            .flat_map(|(_, items)| items)
            .collect()
    }
}

/// The name of a struct, enum, type alias or module item.
pub(crate) fn item_name(item: &syn::Item) -> Option<String> {
    match item {
        syn::Item::Struct(s) => Some(s.ident.to_string()),
        syn::Item::Enum(e) => Some(e.ident.to_string()),
        syn::Item::Type(t) => Some(t.ident.to_string()),
        syn::Item::Mod(m) => Some(m.ident.to_string()),
        _ => None,
    }
}

/// The attributes of a struct or enum item.
pub(crate) fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Struct(s) => &s.attrs,
        syn::Item::Enum(e) => &e.attrs,
        syn::Item::Type(t) => &t.attrs,
        syn::Item::Mod(m) => &m.attrs,
        _ => &[],
    }
}

/// The last path segment of each trait in the item's `#[derive(…)]` attributes.
pub(crate) fn derives(item: &syn::Item) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for attr in item_attrs(item)
        .iter()
        .filter(|a| a.path().is_ident("derive"))
    {
        let _ = attr.parse_nested_meta(|meta| {
            if let Some(last) = meta.path.segments.last() {
                found.insert(last.ident.to_string());
            }
            Ok(())
        });
    }
    found
}

/// The features named by the item's `#[cfg(feature = "…")]` attributes, `all(…)` included.
pub(crate) fn cfg_features(attrs: &[syn::Attribute]) -> BTreeSet<String> {
    use quote::ToTokens;
    let mut found = BTreeSet::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("cfg")) {
        let text = attr.to_token_stream().to_string();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("feature = \"") {
            rest = &rest[at + "feature = \"".len()..];
            if let Some(end) = rest.find('"') {
                found.insert(rest[..end].to_owned());
                rest = &rest[end..];
            }
        }
    }
    found
}
