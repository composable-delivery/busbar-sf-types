//! A required field that is one generated enum has no serde default, so a document without the
//! element is refused; every other required field with a `Default` reads as it.

use crate::generated::generate;

const HOLDER: &str = "CustomObjectHolder";

#[test]
fn a_required_enum_has_no_serde_default() {
    let generated = generate("cross_file_references");
    for field in ["plain_kind", "kind_alias"] {
        assert!(!generated.reads_absent_as_default(HOLDER, field), "{field}");
    }
}

#[test]
fn an_optional_enum_and_a_list_or_map_of_an_enum_keep_the_serde_default() {
    let generated = generate("cross_file_references");
    for field in [
        "optional_kind",
        "nullable_kind",
        "undefined_kind",
        "list_kind",
        "optional_list_kind",
        "record_kind",
        "index_kind",
    ] {
        assert!(generated.reads_absent_as_default(HOLDER, field), "{field}");
    }
}

#[test]
fn a_required_field_of_another_type_keeps_the_serde_default() {
    let generated = generate("cross_file_references");
    for field in ["id", "plain_thing", "plain_alias", "list_thing"] {
        assert!(generated.reads_absent_as_default(HOLDER, field), "{field}");
    }
}
