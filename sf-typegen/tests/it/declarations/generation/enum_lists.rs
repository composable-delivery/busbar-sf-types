//! A field that is a list of a generated enum reads each item from the text of its element,
//! through `crate::enum_list`; no other field does.

use crate::generated::{generate, Generated};

const HOLDER: &str = "CustomObjectHolder";

fn with(generated: &Generated, field: &str) -> Option<String> {
    generated.reader(HOLDER, field)
}

#[test]
fn a_list_of_an_enum_reads_its_items_from_text() {
    let generated = generate("cross_file_references");
    assert_eq!(
        with(&generated, "list_kind").as_deref(),
        Some("crate::enum_list::EnumText")
    );
}

#[test]
fn an_optional_list_of_an_enum_reads_its_items_from_text() {
    let generated = generate("cross_file_references");
    assert_eq!(
        with(&generated, "optional_list_kind").as_deref(),
        Some("crate::enum_list::EnumText")
    );
}

#[test]
fn other_fields_do_not_name_the_enum_list_functions() {
    let generated = generate("cross_file_references");
    for field in [
        "plain_kind",
        "optional_kind",
        "list_thing",
        "list_alias",
        "optional_list_thing",
        "optional_list_alias",
        "record_kind",
        "record_thing",
        "index_kind",
        "nullable_kind",
        "undefined_kind",
    ] {
        let found = with(&generated, field);
        assert!(
            !found
                .as_deref()
                .is_some_and(|with| with.contains("enum_list")),
            "{field}: {found:?}"
        );
    }
}

/// An optional single enum keeps the empty-element reader.
#[test]
fn an_optional_enum_keeps_the_empty_element_reader() {
    let generated = generate("cross_file_references");
    assert_eq!(
        with(&generated, "optional_kind").as_deref(),
        Some("crate::empty_element::NoneIfEmpty")
    );
}

/// Every struct is read through `FromMap`, with or without a list or map field, and none
/// derives `serde::Deserialize`, whose implementation drops a key that no field names.
#[test]
fn every_struct_implements_from_map_and_none_derives_deserialize() {
    let generated = generate("cross_file_references");
    let derives_deserialize = |name: &str| {
        let (_, item) = generated.struct_named(name);
        let text = item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("derive"))
            .filter_map(|attr| attr.meta.require_list().ok())
            .map(|list| list.tokens.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        text.contains("Deserialize")
    };

    assert!(generated.has_from_map(HOLDER));
    assert!(!derives_deserialize(HOLDER));
    assert!(generated.has_from_map("FlowThing"));
    assert!(!derives_deserialize("FlowThing"));
}
