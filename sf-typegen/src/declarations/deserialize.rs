//! The `Deserialize` implementation of a generated struct.
//!
//! The implementation is written and not derived for two reasons.
//!
//! - A key that no field names is refused, so no read drops a value, while the XML namespace
//!   declarations and `xsi` attributes of an element are read past. serde's
//!   `deny_unknown_fields` refuses those attributes too.
//! - The items of a list field may be separated in a document by other elements and still be
//!   read in one pass, without holding the events between them. serde's derived
//!   implementation refuses a field that comes up twice. Here a list or map field appends the
//!   items of each occurrence of its key, and quick-xml, built without its `overlapped-lists`
//!   feature, reads the adjacent elements of one name as the value of one key and gives the
//!   key again for a later run of them.
//!
//! Each struct gets two items. `impl Deserialize` asks `struct_reader::deserialize` for a
//! struct, and `impl FromMap` reads the entries of the map the deserializer gives: one local
//! slot for each field, an integer `match` on the field index returned by `Keys`, extraction of
//! required fields before constructing `Self`, and the construction of the struct. What each
//! field does is the behaviour serde's derived implementation has:
//!
//! | Field | Slot | Read | The key comes up twice | The key does not come up |
//! |---|---|---|---|---|
//! | one value, with `default` | `Option<F>` | `read_single` / `read_single_as` | refused | `Default` |
//! | one value, without `default` | `Option<F>` | the same | refused | refused as missing |
//! | list or map | `F` | `append` / `append_as` | appended | `Default`: empty, or `None` |
//!
//! `Keys` refuses a key that no field names and gives `None` for an XML markup attribute,
//! whose value is read and dropped. The struct is read from a map only: serde's derived
//! implementation also reads a struct from a sequence, and no self-describing format writes
//! these structs as one.

use proc_macro2::{Ident, Literal, TokenStream};
use quote::quote;

/// How the entries of one key are read into a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Occurrence {
    /// One entry gives the field, and a second is refused.
    Once {
        /// Whether a field no entry gave is its `Default`, rather than refused as missing.
        default: bool,
    },
    /// Every entry of the key gives items that follow those before it.
    Appended,
}

/// What the implementation of a struct needs to know of one field.
#[derive(Debug, Clone)]
pub(super) struct FieldRead {
    /// The name of the field in the struct.
    pub field: Ident,
    /// The name serde gives the key: the wire name, with `@` before an attribute's.
    pub key: String,
    /// How the entries of the key are read into the field.
    pub occurrence: Occurrence,
    /// The path of the type that reads the value in place of the value's own `Deserialize`.
    pub reader: Option<TokenStream>,
}

/// The `impl Deserialize` and `impl FromMap` of the struct `name`.
pub(super) fn impls(name: &Ident, fields: &[FieldRead]) -> TokenStream {
    let type_name = name.to_string();
    let mut imports = vec![quote! { skip_xml_markup_attribute }, quote! { Keys }];
    if fields
        .iter()
        .any(|f| matches!(f.occurrence, Occurrence::Once { .. }) && f.reader.is_none())
    {
        imports.push(quote! { read_single });
    }
    if fields
        .iter()
        .any(|f| matches!(f.occurrence, Occurrence::Once { .. }) && f.reader.is_some())
    {
        imports.push(quote! { read_single_as });
    }
    if fields
        .iter()
        .any(|f| f.occurrence == Occurrence::Appended && f.reader.is_none())
    {
        imports.push(quote! { append });
    }
    if fields
        .iter()
        .any(|f| f.occurrence == Occurrence::Appended && f.reader.is_some())
    {
        imports.push(quote! { append_as });
    }
    if fields
        .iter()
        .any(|f| f.occurrence == Occurrence::Once { default: false })
    {
        imports.push(quote! { required });
    }

    let keys = fields.iter().map(|f| &f.key);
    let slots = fields.iter().map(|f| {
        let slot = slot(f);
        match f.occurrence {
            Occurrence::Once { .. } => quote! { let mut #slot = None; },
            Occurrence::Appended => quote! { let mut #slot = Default::default(); },
        }
    });
    let arms = fields.iter().enumerate().map(|(index, f)| {
        let index = Literal::usize_unsuffixed(index);
        let (slot, key) = (slot(f), &f.key);
        let read = match (f.occurrence, &f.reader) {
            (Occurrence::Once { .. }, None) => quote! { read_single(&mut #slot, #key, &mut map)? },
            (Occurrence::Once { .. }, Some(reader)) => {
                quote! { read_single_as::<#reader, _, _>(&mut #slot, #key, &mut map)? }
            }
            (Occurrence::Appended, None) => quote! { append(&mut #slot, &mut map)? },
            (Occurrence::Appended, Some(reader)) => {
                quote! { append_as::<#reader, _, _>(&mut #slot, &mut map)? }
            }
        };
        quote! { Some(#index) => #read, }
    });
    let required_checks = fields
        .iter()
        .filter(|f| f.occurrence == Occurrence::Once { default: false })
        .map(|f| {
            let (slot, key) = (slot(f), &f.key);
            quote! { let #slot = required(#slot, #key, &map)?; }
        });
    let values = fields.iter().map(|f| {
        let (field, slot) = (&f.field, slot(f));
        let value = match f.occurrence {
            Occurrence::Once { default: true } => quote! { #slot.unwrap_or_default() },
            Occurrence::Once { default: false } | Occurrence::Appended => quote! { #slot },
        };
        quote! { #field: #value }
    });
    // A struct without fields has no index to match on: every key `Keys` accepts is markup.
    let entries = if fields.is_empty() {
        quote! {
            while map.next_key_seed(Keys(Self::FIELDS))?.is_some() {
                skip_xml_markup_attribute(&mut map)?;
            }
        }
    } else {
        quote! {
            while let Some(key) = map.next_key_seed(Keys(Self::FIELDS))? {
                match key {
                    #(#arms)*
                    _ => skip_xml_markup_attribute(&mut map)?,
                }
            }
        }
    };
    quote! {
        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                crate::struct_reader::deserialize(deserializer)
            }
        }

        impl<'de> crate::struct_reader::FromMap<'de> for #name {
            const NAME: &'static str = #type_name;
            const FIELDS: &'static [&'static str] = &[#(#keys),*];

            fn from_map<A: serde::de::MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
                use crate::struct_reader::{#(#imports),*};
                #(#slots)*
                #entries
                #(#required_checks)*
                Ok(Self { #(#values),* })
            }
        }
    }
}

/// The local variable that holds the entries of `field`.
fn slot(field: &FieldRead) -> Ident {
    let name = field.field.to_string();
    quote::format_ident!("slot_{}", name.trim_start_matches("r#"))
}
