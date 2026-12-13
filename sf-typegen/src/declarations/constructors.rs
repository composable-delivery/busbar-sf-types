//! The constructor and the chained setters of a generated struct, behind the Cargo feature
//! `builders` of the generated crate.
//!
//! A field is required when its Rust type is neither an `Option` nor a collection, a `Vec` or a
//! map: the same [`Presence`] and [`Multiplicity`] that decide the type decide this. `new` takes
//! the required fields that are not `bool`. A required list or map starts empty and an optional
//! field starts absent; the setter of a list or a map adds to it.

use super::model::{Field, Target};
use super::{Multiplicity, Presence, ScalarKind};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use std::collections::BTreeSet;

/// The most arguments `new` takes: the required fields other than `bool` ones.
///
/// A longer positional list is unreadable at the call, where each argument is told apart only
/// by its place, so a struct with more is built as a struct literal. A required `bool` is no
/// argument, because `new(.., false, true)` does not say what each value means.
const MAX_ARGUMENTS: usize = 7;

/// The name of the Cargo feature of the generated crate that compiles the constructors.
const FEATURE: &str = "builders";

/// The `impl` block of the struct `name` with `fields`: `new`, where the struct has one, and
/// `with_<field>` for each field. `has_default` is whether the struct derives `Default`, which
/// it does when every required field's type has one. `element` gives the type of one value of a
/// field: its type without the `Box`, the `Vec` or map and the `Option` around it.
///
/// The block is empty for a struct with no method to write.
///
/// # Panics
///
/// Panics when two fields give the same setter name.
pub(super) fn impl_block(
    name: &Ident,
    has_default: bool,
    fields: &[Field],
    element: impl Fn(&Field) -> TokenStream,
) -> TokenStream {
    let mut setter_names = BTreeSet::new();
    for field in fields {
        let setter = setter_name(field);
        assert!(
            setter_names.insert(setter.to_string()),
            "the setter `{setter}` of `{name}` is generated twice"
        );
    }
    let constructor = constructor(name, has_default, fields, &element);
    let setters = fields.iter().map(|field| setter(field, &element));
    if constructor.is_empty() && fields.is_empty() {
        return TokenStream::new();
    }
    quote! {
        #[cfg(feature = #FEATURE)]
        impl #name {
            #constructor
            #(#setters)*
        }
    }
}

/// Whether `field` is one value that is not optional. A list and a map are not, since each is
/// empty until a setter adds to it.
fn is_required(field: &Field) -> bool {
    field.presence == Presence::Required && field.multiplicity == Multiplicity::One
}

/// Whether `field` is a required `bool`, which a document that omits its element reads as
/// `false`.
fn is_required_bool(field: &Field) -> bool {
    is_required(field) && !field.boxed && field.target == Target::Scalar(ScalarKind::Boolean)
}

/// Whether `field` is an argument of `new`: a required field that is not a `bool`.
fn is_argument(field: &Field) -> bool {
    is_required(field) && !is_required_bool(field)
}

/// Whether `field` is a list or a map that is not optional, so is empty rather than absent
/// in a new value.
fn is_required_collection(field: &Field) -> bool {
    field.presence == Presence::Required && field.multiplicity != Multiplicity::One
}

/// Whether the values of `field` are strings that a caller passes as `impl Into<String>`.
fn takes_text(field: &Field) -> bool {
    field.target == Target::Scalar(ScalarKind::String) && field.text_kind.is_none()
}

/// The name of `field` without a `r#` prefix: the one place that strips it.
fn plain_name(field: &Field) -> &str {
    field
        .rust_name
        .strip_prefix("r#")
        .unwrap_or(&field.rust_name)
}

/// The identifier of `field` as the struct declares it. The setter takes its argument under
/// this name too, so a field named by a keyword has a raw argument, `r#type`: `type` is no
/// identifier, and any other spelling would not say which field the argument sets.
fn field_ident(field: &Field) -> Ident {
    match field.rust_name.strip_prefix("r#") {
        Some(raw) => Ident::new_raw(raw, Span::call_site()),
        None => Ident::new(&field.rust_name, Span::call_site()),
    }
}

/// The name of the setter of `field`: `with_` and the field's name without a `r#` prefix.
fn setter_name(field: &Field) -> Ident {
    format_ident!("with_{}", plain_name(field))
}

/// The type of an argument that gives one value of `field`.
fn value_type(field: &Field, element: &impl Fn(&Field) -> TokenStream) -> TokenStream {
    if takes_text(field) {
        quote! { impl Into<String> }
    } else {
        element(field)
    }
}

/// The value of the field `field` from the argument `argument`, which has [`value_type`].
fn stored_value(field: &Field, argument: &Ident) -> TokenStream {
    let value = if takes_text(field) {
        quote! { #argument.into() }
    } else {
        quote! { #argument }
    };
    if field.boxed {
        quote! { Box::new(#value) }
    } else {
        value
    }
}

/// The items of the argument `argument` of a list setter, as the items the list holds.
fn stored_items(field: &Field, argument: &Ident) -> TokenStream {
    match (takes_text(field), field.boxed) {
        (false, false) => quote! { #argument },
        (true, false) => quote! { #argument.into_iter().map(Into::into) },
        (false, true) => quote! { #argument.into_iter().map(Box::new) },
        (true, true) => quote! { #argument.into_iter().map(|item| Box::new(item.into())) },
    }
}

/// The entries of the argument `argument` of a map setter, as the entries the map holds.
fn stored_entries(field: &Field, argument: &Ident) -> TokenStream {
    if !takes_text(field) && !field.boxed {
        return quote! { #argument };
    }
    let value = stored_value(field, &format_ident!("value"));
    quote! { #argument.into_iter().map(|(key, value)| (key, #value)) }
}

/// The collection `field` that a setter adds to: the field itself when it is not optional,
/// else the field made present as `empty` when it is absent.
fn collection(field: &Field, empty: TokenStream) -> TokenStream {
    let ident = field_ident(field);
    match field.presence {
        Presence::Required => quote! { self.#ident },
        Presence::Optional => quote! { self.#ident.get_or_insert_with(#empty) },
    }
}

/// A doc comment of the line `text`.
fn doc(text: &str) -> TokenStream {
    let text = format!(" {text}");
    quote! { #[doc = #text] }
}

/// The first line of the documentation of `new`.
///
/// `arguments` is the number of arguments `new` takes, `has_required_bool` whether the struct
/// has a required `bool`, which starts `false`, and `has_collection` whether it has a required
/// list or map, which starts empty.
fn new_summary(
    name: &Ident,
    arguments: usize,
    has_required_bool: bool,
    has_collection: bool,
) -> String {
    let rest = if has_collection {
        "absent or empty"
    } else {
        "absent"
    };
    match (arguments, has_required_bool) {
        (0, false) => format!("Returns a `{name}` with every field {rest}."),
        (0, true) => format!(
            "Returns a `{name}` with each required `bool` `false` and every other field {rest}."
        ),
        (_, false) => {
            format!("Returns a `{name}` with its required fields set and every other field {rest}.")
        }
        (_, true) => format!(
            "Returns a `{name}` with the given fields set, each required `bool` `false` and every other field {rest}."
        ),
    }
}

/// The initializer of `field` in the body of `new`.
fn initial_value(field: &Field) -> TokenStream {
    let ident = field_ident(field);
    if is_required_bool(field) {
        return quote! { #ident: false };
    }
    if is_argument(field) {
        // The argument has the field's name, so a plain value is the shorthand `field`.
        return if takes_text(field) || field.boxed {
            let value = stored_value(field, &ident);
            quote! { #ident: #value }
        } else {
            quote! { #ident }
        };
    }
    match (field.presence, field.multiplicity) {
        (Presence::Optional, _) => quote! { #ident: None },
        (Presence::Required, Multiplicity::List) => quote! { #ident: Vec::new() },
        (Presence::Required, Multiplicity::Map) => {
            quote! { #ident: std::collections::BTreeMap::new() }
        }
        (Presence::Required, Multiplicity::One) => unreachable!(
            "the required single value `{}` is an argument or a required `bool`",
            field.rust_name
        ),
    }
}

/// `new`, or nothing when the struct has more than [`MAX_ARGUMENTS`] arguments, or has none and
/// no `Default` for `new()` to agree with.
///
/// A required `bool` is no argument: it starts `false`. With arguments the body names every
/// field, so that it does not depend on `Default`; with none, `Default` gives the same value.
fn constructor(
    name: &Ident,
    has_default: bool,
    fields: &[Field],
    element: &impl Fn(&Field) -> TokenStream,
) -> TokenStream {
    let argument_count = fields.iter().filter(|field| is_argument(field)).count();
    if argument_count > MAX_ARGUMENTS || (argument_count == 0 && !has_default) {
        return TokenStream::new();
    }
    let arguments = fields
        .iter()
        .filter(|field| is_argument(field))
        .map(|field| {
            let argument = field_ident(field);
            let ty = value_type(field, element);
            quote! { #argument: #ty }
        });
    let summary = doc(&new_summary(
        name,
        argument_count,
        fields.iter().any(is_required_bool),
        fields.iter().any(is_required_collection),
    ));
    let body = if argument_count == 0 {
        quote! { Self::default() }
    } else {
        let initial = fields.iter().map(initial_value);
        quote! { Self { #(#initial,)* } }
    };
    quote! {
        #summary
        #[must_use]
        pub fn new(#(#arguments),*) -> Self {
            #body
        }
    }
}

/// `with_<field>` for `field`: it sets a single value and adds to a list or a map.
fn setter(field: &Field, element: &impl Fn(&Field) -> TokenStream) -> TokenStream {
    let method = setter_name(field);
    let ident = field_ident(field);
    let ty = value_type(field, element);
    // What differs by shape: the type of the argument and the statement that stores it.
    let (summary, parameter, store) = match field.multiplicity {
        Multiplicity::One => {
            let value = stored_value(field, &ident);
            let value = match field.presence {
                Presence::Required => value,
                Presence::Optional => quote! { Some(#value) },
            };
            (
                format!("Sets `{}`.", field.wire_name),
                ty,
                quote! { self.#ident = #value; },
            )
        }
        Multiplicity::List => {
            let list = collection(field, quote! { Vec::new });
            let items = stored_items(field, &ident);
            (
                format!("Adds to `{}`.", field.wire_name),
                quote! { impl IntoIterator<Item = #ty> },
                quote! { #list.extend(#items); },
            )
        }
        Multiplicity::Map => {
            let map = collection(field, quote! { std::collections::BTreeMap::new });
            let entries = stored_entries(field, &ident);
            (
                format!("Adds to `{}`.", field.wire_name),
                quote! { impl IntoIterator<Item = (String, #ty)> },
                quote! { #map.extend(#entries); },
            )
        }
    };
    let summary = doc(&summary);
    quote! {
        #summary
        #[must_use]
        pub fn #method(mut self, #ident: #parameter) -> Self {
            #store
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(rust_name: &str, presence: Presence, multiplicity: Multiplicity) -> Field {
        Field {
            rust_name: rust_name.to_owned(),
            wire_name: rust_name.trim_start_matches("r#").to_owned(),
            attribute: false,
            presence,
            multiplicity,
            target: Target::Scalar(ScalarKind::Boolean),
            boxed: false,
            xsi_always: false,
            text_kind: None,
        }
    }

    /// A required field that is not a `bool`; `element` gives it the type `bool` all the same.
    fn required(name: &str) -> Field {
        let mut field = field(name, Presence::Required, Multiplicity::One);
        field.target = Target::Scalar(ScalarKind::Int);
        field
    }

    fn required_bool(name: &str) -> Field {
        field(name, Presence::Required, Multiplicity::One)
    }

    fn optional(name: &str) -> Field {
        field(name, Presence::Optional, Multiplicity::One)
    }

    fn text(mut field: Field) -> Field {
        field.target = Target::Scalar(ScalarKind::String);
        field
    }

    fn boxed(mut field: Field) -> Field {
        field.target = Target::Type(0);
        field.boxed = true;
        field
    }

    /// The element type of every field in these tests: `bool`, `String` for a text field and
    /// `Inner` for a field of a generated type.
    fn element(field: &Field) -> TokenStream {
        match field.target {
            Target::Scalar(ScalarKind::String) => quote! { String },
            Target::Type(_) => quote! { Inner },
            _ => quote! { bool },
        }
    }

    /// The text of the `impl` block the generator writes for `Thing` with `fields`.
    fn block(has_default: bool, fields: &[Field]) -> String {
        let name = format_ident!("Thing");
        impl_block(&name, has_default, fields, element).to_string()
    }

    /// The text of `tokens`, in the form that `block` has, to look for in it.
    fn as_text(tokens: TokenStream) -> String {
        tokens.to_string()
    }

    fn numbered(count: usize) -> Vec<Field> {
        (0..count).map(|i| required(&format!("f{i}"))).collect()
    }

    #[test]
    fn a_struct_without_required_fields_has_a_new_that_is_default() {
        let fields = [optional("a")];
        let tokens = block(true, &fields);
        assert!(
            tokens.contains(&as_text(
                quote! { pub fn new() -> Self { Self::default() } }
            )),
            "{tokens}"
        );
        assert!(tokens.contains("Returns a `Thing` with every field absent."));
    }

    #[test]
    fn a_struct_without_required_fields_and_without_default_has_no_new() {
        let tokens = block(false, &[optional("a")]);
        assert!(!tokens.contains("fn new"), "{tokens}");
        assert!(tokens.contains("fn with_a"), "{tokens}");
    }

    #[test]
    fn one_required_field_is_the_one_argument_and_the_rest_are_named() {
        let fields = [
            required("a"),
            optional("b"),
            field("c", Presence::Required, Multiplicity::List),
            field("d", Presence::Optional, Multiplicity::List),
        ];
        let tokens = block(false, &fields);
        let want = as_text(quote! {
            pub fn new(a: bool) -> Self {
                Self { a, b: None, c: Vec::new(), d: None, }
            }
        });
        assert!(tokens.contains(&want), "{tokens}");
    }

    #[test]
    fn seven_required_fields_have_a_new_and_eight_have_none() {
        let seven = block(false, &numbered(MAX_ARGUMENTS));
        assert!(seven.contains("fn new"), "{seven}");
        let eight = block(false, &numbered(MAX_ARGUMENTS + 1));
        assert!(!eight.contains("fn new"), "{eight}");
        assert!(eight.contains("fn with_f7"), "{eight}");
    }

    #[test]
    fn a_required_bool_is_no_argument_and_starts_false() {
        let fields = [required("a"), required_bool("flag"), optional("b")];
        let tokens = block(false, &fields);
        let new = as_text(quote! {
            pub fn new(a: bool) -> Self {
                Self { a, flag: false, b: None, }
            }
        });
        assert!(tokens.contains(&new), "{tokens}");
        assert!(
            tokens.contains(
                "Returns a `Thing` with the given fields set, each required `bool` `false` and every other field absent."
            ),
            "{tokens}"
        );
        assert!(
            tokens.contains("fn with_flag (mut self , flag : bool)"),
            "{tokens}"
        );
    }

    #[test]
    fn a_struct_of_required_bools_has_a_new_without_arguments() {
        let tokens = block(true, &[required_bool("a"), required_bool("b")]);
        assert!(
            tokens.contains(&as_text(
                quote! { pub fn new() -> Self { Self::default() } }
            )),
            "{tokens}"
        );
        assert!(tokens.contains(
            "Returns a `Thing` with each required `bool` `false` and every other field absent."
        ));
    }

    #[test]
    fn seven_arguments_and_two_required_bools_have_a_new() {
        let mut fields = numbered(MAX_ARGUMENTS);
        fields.push(required_bool("x"));
        fields.push(required_bool("y"));
        let tokens = block(false, &fields);
        assert!(tokens.contains("fn new"), "{tokens}");
        assert!(tokens.contains("x : false"), "{tokens}");
    }

    #[test]
    fn a_text_field_takes_into_string_and_a_list_of_text_extends() {
        let fields = [
            text(required("name")),
            text(field("tags", Presence::Optional, Multiplicity::List)),
        ];
        let tokens = block(true, &fields);
        let new = as_text(quote! {
            pub fn new(name: impl Into<String>) -> Self {
                Self { name: name.into(), tags: None, }
            }
        });
        assert!(tokens.contains(&new), "{tokens}");
        let setter = as_text(quote! {
            pub fn with_tags(mut self, tags: impl IntoIterator<Item = impl Into<String> >) -> Self {
                self.tags.get_or_insert_with(Vec::new).extend(tags.into_iter().map(Into::into));
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
    }

    #[test]
    fn an_optional_text_field_is_stored_as_some_of_the_converted_argument() {
        let tokens = block(true, &[text(optional("label"))]);
        let setter = as_text(quote! {
            pub fn with_label(mut self, label: impl Into<String>) -> Self {
                self.label = Some(label.into());
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
    }

    #[test]
    fn a_required_list_is_extended_in_place() {
        let tokens = block(
            true,
            &[field("columns", Presence::Required, Multiplicity::List)],
        );
        let setter = as_text(quote! {
            pub fn with_columns(mut self, columns: impl IntoIterator<Item = bool>) -> Self {
                self.columns.extend(columns);
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
        assert!(tokens.contains("Adds to `columns`."));
    }

    #[test]
    fn a_list_stores_its_items_as_each_kind_of_item_needs() {
        let plain = field("a", Presence::Required, Multiplicity::List);
        let texts = text(field("b", Presence::Required, Multiplicity::List));
        let boxes = boxed(field("c", Presence::Required, Multiplicity::List));
        let mut boxed_texts = text(field("d", Presence::Required, Multiplicity::List));
        boxed_texts.boxed = true;
        let argument = format_ident!("items");
        assert_eq!(
            stored_items(&plain, &argument).to_string(),
            as_text(quote! { items })
        );
        assert_eq!(
            stored_items(&texts, &argument).to_string(),
            as_text(quote! { items.into_iter().map(Into::into) })
        );
        assert_eq!(
            stored_items(&boxes, &argument).to_string(),
            as_text(quote! { items.into_iter().map(Box::new) })
        );
        assert_eq!(
            stored_items(&boxed_texts, &argument).to_string(),
            as_text(quote! { items.into_iter().map(|item| Box::new(item.into())) })
        );
    }

    #[test]
    fn a_boxed_field_takes_the_unboxed_type_and_boxes_it() {
        let tokens = block(false, &[boxed(optional("filter")), boxed(required("join"))]);
        let optional_setter = as_text(quote! {
            pub fn with_filter(mut self, filter: Inner) -> Self {
                self.filter = Some(Box::new(filter));
                self
            }
        });
        assert!(tokens.contains(&optional_setter), "{tokens}");
        let new = as_text(quote! {
            pub fn new(join: Inner) -> Self {
                Self { filter: None, join: Box::new(join), }
            }
        });
        assert!(tokens.contains(&new), "{tokens}");
    }

    #[test]
    fn a_raw_identifier_field_names_its_setter_without_the_prefix() {
        let mut raw = optional("r#type");
        raw.wire_name = "type".to_owned();
        let tokens = block(true, &[raw]);
        let setter = as_text(quote! {
            pub fn with_type(mut self, r#type: bool) -> Self {
                self.r#type = Some(r#type);
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
        assert!(tokens.contains("Sets `type`."));
    }

    #[test]
    fn the_block_is_gated_on_the_builders_feature() {
        let tokens = block(true, &[optional("a")]);
        assert!(
            tokens.starts_with(&as_text(quote! { #[cfg(feature = "builders")] impl Thing })),
            "{tokens}"
        );
    }

    #[test]
    #[should_panic(expected = "is generated twice")]
    fn two_fields_with_one_setter_name_are_refused() {
        block(true, &[optional("a"), optional("r#a")]);
    }

    #[test]
    fn a_required_map_is_not_an_argument_and_its_setter_adds_entries() {
        let tokens = block(
            true,
            &[
                text(field("labels", Presence::Required, Multiplicity::Map)),
                optional("a"),
            ],
        );
        let new = as_text(quote! {
            pub fn new() -> Self { Self::default() }
        });
        assert!(tokens.contains(&new), "{tokens}");
        let setter = as_text(quote! {
            pub fn with_labels(
                mut self,
                labels: impl IntoIterator<Item = (String, impl Into<String>)>
            ) -> Self {
                self.labels.extend(labels.into_iter().map(|(key, value)| (key, value.into())));
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
    }

    #[test]
    fn an_optional_map_is_made_present_when_it_is_added_to() {
        let tokens = block(
            true,
            &[field("labels", Presence::Optional, Multiplicity::Map)],
        );
        let setter = as_text(quote! {
            pub fn with_labels(
                mut self,
                labels: impl IntoIterator<Item = (String, bool)>
            ) -> Self {
                self.labels.get_or_insert_with(std::collections::BTreeMap::new).extend(labels);
                self
            }
        });
        assert!(tokens.contains(&setter), "{tokens}");
    }

    #[test]
    fn a_new_value_has_a_required_map_empty() {
        let fields = [
            required("a"),
            field("labels", Presence::Required, Multiplicity::Map),
        ];
        let tokens = block(false, &fields);
        assert!(
            tokens.contains("labels : std :: collections :: BTreeMap :: new ()"),
            "{tokens}"
        );
    }

    #[test]
    fn the_first_line_of_new_says_what_the_struct_starts_as() {
        let name = format_ident!("Thing");
        let summary = |arguments, has_required_bool, has_collection| {
            new_summary(&name, arguments, has_required_bool, has_collection)
        };
        assert_eq!(
            summary(0, false, false),
            "Returns a `Thing` with every field absent."
        );
        assert_eq!(
            summary(0, false, true),
            "Returns a `Thing` with every field absent or empty."
        );
        assert_eq!(
            summary(0, true, false),
            "Returns a `Thing` with each required `bool` `false` and every other field absent."
        );
        assert_eq!(
            summary(0, true, true),
            "Returns a `Thing` with each required `bool` `false` and every other field absent or empty."
        );
        assert_eq!(
            summary(2, false, false),
            "Returns a `Thing` with its required fields set and every other field absent."
        );
        assert_eq!(
            summary(2, false, true),
            "Returns a `Thing` with its required fields set and every other field absent or empty."
        );
        assert_eq!(
            summary(2, true, false),
            "Returns a `Thing` with the given fields set, each required `bool` `false` and every other field absent."
        );
        assert_eq!(
            summary(2, true, true),
            "Returns a `Thing` with the given fields set, each required `bool` `false` and every other field absent or empty."
        );
    }

    #[test]
    fn the_doc_of_new_names_a_required_list_as_empty() {
        let tokens = block(
            false,
            &[
                required("a"),
                field("c", Presence::Required, Multiplicity::List),
            ],
        );
        assert!(
            tokens.contains("every other field absent or empty."),
            "{tokens}"
        );
    }
}
