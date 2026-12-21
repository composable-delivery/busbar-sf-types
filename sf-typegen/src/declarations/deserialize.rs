//! The `Deserialize` implementation of a generated struct.
//!
//! The implementation is written and not derived so that the items of a list field may be
//! separated in a document by other elements and still be read in one pass, without holding
//! the events between them. serde's derived implementation refuses a field that comes up
//! twice. Here a list field appends the items of each occurrence of its key, and quick-xml,
//! built without its `overlapped-lists` feature, reads the adjacent elements of one name as the
//! value of one key and gives the key again for a later run of them.
//!
//! Each struct gets two items. `impl Deserialize` asks `struct_reader::deserialize` for a
//! struct, and `impl FromMap` reads the entries of the map the deserializer gives: one slot for
//! each field, a `match` from the field's serde name to the slot, and the construction of the
//! struct from the slots. What each field does is the behaviour serde's derived implementation
//! has:
//!
//! | Field | Slot | Read | The key comes up twice | The key does not come up |
//! |---|---|---|---|---|
//! | one value, with `default` | `Single` | the type's `Deserialize`, or a `ReadAs` | refused | `Default` |
//! | one value, without `default` | `Single` | the same | refused | refused as missing |
//! | list | `List` | the same, then appended | appended | `Default`: empty, or `None` |
//!
//! A key that no field names is read and dropped. The struct is read from a map only: serde's
//! derived implementation also reads a struct from a sequence, and no self-describing format
//! writes these structs as one.

use proc_macro2::{Ident, TokenStream};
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
    if fields.is_empty() {
        return quote! {
            impl<'de> serde::Deserialize<'de> for #name {
                fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    crate::struct_reader::deserialize(deserializer)
                }
            }

            impl<'de> crate::struct_reader::FromMap<'de> for #name {
                const NAME: &'static str = #type_name;
                const FIELDS: &'static [&'static str] = &[];

                fn from_map<A: serde::de::MapAccess<'de>>(map: A) -> Result<Self, A::Error> {
                    crate::struct_reader::ignore_entries(map)?;
                    Ok(Self {})
                }
            }
        };
    }
    let keys = fields.iter().map(|f| &f.key);
    let slots = fields.iter().map(|f| {
        let slot = slot(f);
        match f.occurrence {
            Occurrence::Once { .. } => {
                let key = &f.key;
                quote! { let mut #slot = crate::struct_reader::Single::new(#key); }
            }
            Occurrence::Appended => quote! { let mut #slot = crate::struct_reader::List::new(); },
        }
    });
    let arms = fields.iter().map(|f| {
        let (slot, key) = (slot(f), &f.key);
        let read = match &f.reader {
            Some(reader) => quote! { #slot.read_as::<#reader, _>(&mut map)? },
            None => quote! { #slot.read(&mut map)? },
        };
        quote! { Key::Declared(#key) => #read, }
    });
    let values = fields.iter().map(|f| {
        let (field, slot) = (&f.field, slot(f));
        let value = match f.occurrence {
            Occurrence::Once { default: true } => quote! { #slot.or_default() },
            Occurrence::Once { default: false } => quote! { #slot.required(&map)? },
            Occurrence::Appended => quote! { #slot.finish() },
        };
        quote! { #field: #value }
    });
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
                use crate::struct_reader::{ignore, Key, Keys};
                #(#slots)*
                while let Some(key) = map.next_key_seed(Keys(Self::FIELDS))? {
                    match key {
                        #(#arms)*
                        _ => ignore(&mut map)?,
                    }
                }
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
