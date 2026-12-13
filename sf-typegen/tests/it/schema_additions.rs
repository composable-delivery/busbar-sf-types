//! `sf_typegen::schema_additions` on the fixtures under `tests/fixtures/schema_additions/`:
//! `metadata.d.ts` declares `Widget`, `Part`, `Status` and `Metadata`; `first.wsdl` and
//! `second.wsdl` declare more.

use crate::error_chains::chain;
use crate::generated::{fixture, package, sources};
use sf_typegen::declarations::{DeclarationSource, DeclaredSchema};
use sf_typegen::schema_additions::{
    Comparison, Disagreement, Element, NumericKind, Redeclared, SchemaAdditions,
    SchemaAdditionsCommand, Source, Wsdl, WsdlReadError, WsdlUnion,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const FIRST: &str = "first file";
const SECOND: &str = "second file";

fn declared() -> DeclaredSchema {
    let source = DeclarationSource::listed(
        package("@salesforce/types"),
        fixture("schema_additions"),
        [PathBuf::from("metadata.d.ts")],
    );
    DeclaredSchema::read(&sources([source])).expect("the declarations fixture reads")
}

#[test]
fn declarations_in_which_two_types_have_one_name_are_an_error_naming_it() {
    let source = crate::generated::fixture_source("same_name_imported");
    let error = DeclaredSchema::read(&sources([source]))
        .expect_err("two declarations are named FlowShared");
    assert!(
        matches!(
            &error,
            sf_typegen::declarations::GenerationError::DuplicateDeclaredName { name }
                if name == "FlowShared"
        ),
        "{error}"
    );
}

fn wsdl(file: &str, label: &str) -> Wsdl {
    Wsdl::read(&fixture("schema_additions").join(file), label).expect("the WSDL fixture reads")
}

fn compare(files: &[(&str, &str)]) -> Comparison {
    let wsdls = files
        .iter()
        .map(|(file, label)| wsdl(file, label))
        .collect();
    Comparison::of(&declared(), WsdlUnion::of(wsdls))
}

fn both() -> Comparison {
    compare(&[("first.wsdl", FIRST), ("second.wsdl", SECOND)])
}

fn element(name: &str, type_name: &str, optional: bool, list: bool) -> Element {
    Element {
        name: name.to_owned(),
        type_name: type_name.to_owned(),
        optional,
        list,
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn a_source_holds_its_label_and_the_version_of_the_address_path() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    assert_eq!(
        additions.sources,
        [Source {
            label: FIRST.to_owned(),
            api_version: "68.0".to_owned()
        }]
    );
}

#[test]
fn a_wsdl_whose_address_has_no_version_is_refused() {
    let error = Wsdl::read(&fixture("schema_additions").join("no_version.wsdl"), "none")
        .expect_err("the address ends in no version");
    assert!(matches!(error, WsdlReadError::NoApiVersion), "{error}");
}

#[test]
fn a_type_the_declarations_lack_is_listed_with_its_base_and_sorted_elements() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    let gadget = additions.types.get("Gadget").expect("Gadget is added");
    assert_eq!(gadget.base.as_deref(), Some("Metadata"));
    assert_eq!(
        gadget.elements,
        [
            element("blob", "base64Binary", true, false),
            element("made", "date", true, false),
            element("model", "string", false, false),
            element("price", "double", true, false),
            element("widgets", "Widget", true, true),
        ]
    );
    assert!(!additions.types.contains_key("Widget"));
    assert!(!additions.types.contains_key("Metadata"));
}

#[test]
fn an_element_the_declarations_lack_is_listed_under_its_type() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    assert_eq!(
        additions
            .elements
            .get("Widget")
            .expect("Widget lacks elements"),
        &[
            element("color", "string", true, false),
            element("tags", "string", true, true),
        ]
    );
    assert_eq!(
        additions
            .elements
            .get("Part")
            .expect("Part lacks an element"),
        &[element("rank", "int", true, false)]
    );
    assert!(!additions.elements.contains_key("Metadata"));
}

#[test]
fn an_enumeration_the_declarations_lack_keeps_the_wsdl_order_of_its_values() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    assert_eq!(
        additions.enums.get("Mode"),
        Some(&strings(&["Slow", "Fast"]))
    );
    assert!(!additions.enums.contains_key("Status"));
    assert!(!additions.enums.contains_key("ID"));
}

#[test]
fn an_enumeration_value_the_declarations_lack_is_listed_under_its_enumeration() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    assert_eq!(
        additions.enum_values.get("Status"),
        Some(&strings(&["Pending"]))
    );
    assert_eq!(additions.enum_values.len(), 1);
}

#[test]
fn an_element_declared_as_number_gets_the_numeric_kind_of_the_wsdl() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    let widget = additions.numbers.get("Widget").expect("Widget has numbers");
    assert_eq!(widget.get("size"), Some(&NumericKind::Int));
    assert_eq!(widget.get("weight"), Some(&NumericKind::Long));
    assert_eq!(widget.get("ratio"), Some(&NumericKind::Double));
    assert_eq!(widget.len(), 3);
    assert!(!additions.numbers.contains_key("Gadget"));
}

#[test]
fn the_anonymous_type_of_an_operation_wrapper_is_ignored() {
    let additions = compare(&[("first.wsdl", FIRST)]).additions;
    assert!(!additions.types.contains_key("deploy"));
    let json = additions.to_json().expect("the additions serialize");
    assert!(!json.contains("zzWrapperOnly"), "{json}");
    assert!(!json.contains("deploy"), "{json}");
}

#[test]
fn the_union_of_two_files_holds_what_each_declares() {
    let additions = both().additions;
    assert!(
        additions.types.contains_key("Gadget"),
        "from the first file"
    );
    assert_eq!(
        additions.types.get("Doohickey").map(|t| t.elements.clone()),
        Some(vec![element("level", "int", false, false)])
    );
    assert_eq!(
        additions.enums.get("Shade"),
        Some(&strings(&["Light", "Dark"]))
    );
    assert_eq!(
        additions.sources,
        [
            Source {
                label: FIRST.to_owned(),
                api_version: "68.0".to_owned()
            },
            Source {
                label: SECOND.to_owned(),
                api_version: "67.0".to_owned()
            },
        ]
    );
}

const THIRD: &str = "third file";

fn names(elements: &[Element]) -> Vec<&str> {
    elements.iter().map(|e| e.name.as_str()).collect()
}

#[test]
fn a_type_declared_in_two_files_has_the_elements_of_both_the_first_files_first() {
    let comparison = both();
    let gadget = &comparison.additions.types["Gadget"];
    assert_eq!(
        names(&gadget.elements),
        ["blob", "made", "model", "price", "widgets", "extra"],
        "the first file's elements in its order, then the one only the second file has"
    );
    assert!(
        !comparison
            .disagreements
            .iter()
            .any(|d| matches!(d, Disagreement::Redeclared(_))),
        "the second file's Gadget is a subset in everything but one element, which agrees: {:?}",
        comparison.disagreements
    );
}

#[test]
fn the_order_the_files_are_given_decides_the_order_of_the_elements() {
    let comparison = compare(&[("second.wsdl", SECOND), ("first.wsdl", FIRST)]);
    let gadget = &comparison.additions.types["Gadget"];
    assert_eq!(
        names(&gadget.elements),
        ["extra", "model", "blob", "made", "price", "widgets"]
    );
}

#[test]
fn an_enumeration_declared_in_several_files_has_the_values_of_all_the_first_files_first() {
    let additions = compare(&[
        ("first.wsdl", FIRST),
        ("second.wsdl", SECOND),
        ("third.wsdl", THIRD),
    ])
    .additions;
    assert_eq!(
        additions.enums.get("Mode"),
        Some(&strings(&["Slow", "Fast", "Medium"]))
    );
}

#[test]
fn an_element_with_a_different_type_or_cardinality_in_two_files_is_reported_and_the_first_kept() {
    let comparison = compare(&[("first.wsdl", FIRST), ("third.wsdl", THIRD)]);
    let redeclared: Vec<&Redeclared> = comparison
        .disagreements
        .iter()
        .filter_map(|d| match d {
            Disagreement::Redeclared(redeclared) => Some(redeclared),
            _ => None,
        })
        .collect();
    let difference = |element: &str| Redeclared {
        name: "Gadget".to_owned(),
        element: Some(element.to_owned()),
        kept: FIRST.to_owned(),
        dropped: THIRD.to_owned(),
    };
    assert_eq!(
        redeclared,
        [&difference("model"), &difference("price")],
        "model is string then int, price one value then a list"
    );
    let gadget = &comparison.additions.types["Gadget"];
    let model = gadget.elements.iter().find(|e| e.name == "model");
    assert_eq!(model, Some(&element("model", "string", false, false)));
    assert_eq!(
        names(&gadget.elements),
        ["blob", "made", "model", "price", "widgets", "prices", "zeta"]
    );
    assert!(comparison
        .to_string()
        .contains("Gadget.model: \"third file\" declares it differently"));
}

#[test]
fn a_simple_type_without_enumeration_values_is_written_as_the_type_it_restricts() {
    let additions = compare_one("simple_types.wsdl", "simple types").additions;
    let holder = &additions.types["Holder"];
    assert_eq!(
        holder.elements,
        [
            element("chain", "string", true, false),
            element("count", "int", true, false),
            element("ghost", "Ghost", true, true),
            element("ident", "string", false, false),
            element("scope", "string", true, false),
        ],
        "ID, Scope and the chain Chained are string, Count is int"
    );
    for simple in ["ID", "Scope", "Chained", "Count"] {
        assert!(!additions.enums.contains_key(simple), "{simple}");
        assert!(!additions.types.contains_key(simple), "{simple}");
    }
}

#[test]
fn a_type_name_no_file_declares_is_listed_as_undeclared_and_kept_on_its_element() {
    let comparison = compare_one("simple_types.wsdl", "simple types");
    assert_eq!(comparison.additions.undeclared, ["Ghost"]);
    assert!(comparison.to_string().contains("undeclared: 1 (Ghost)"));
    assert!(both().additions.undeclared.is_empty());
}

fn compare_one(file: &str, label: &str) -> Comparison {
    compare(&[(file, label)])
}

#[test]
fn an_element_with_a_different_type_or_cardinality_is_reported_and_not_written() {
    let comparison = compare(&[("first.wsdl", FIRST)]);
    assert_eq!(
        comparison.disagreements,
        [
            Disagreement::ElementType {
                owner: "Part".to_owned(),
                element: "name".to_owned(),
                declared: "string".to_owned(),
                wsdl: "xsd:boolean".to_owned(),
            },
            Disagreement::ElementCardinality {
                owner: "Widget".to_owned(),
                element: "labels".to_owned(),
                declared_list: true,
                wsdl_list: false,
            },
        ]
    );
    assert!(comparison
        .additions
        .elements
        .values()
        .flatten()
        .all(|e| e.name != "name" && e.name != "labels"));
    let text = comparison.to_string();
    assert!(text.contains("Part.name: the declarations have string, the WSDL has xsd:boolean"));
    assert!(text.contains("Widget.labels: the declarations have a list, the WSDL has one value"));
}

#[test]
fn an_element_declared_as_one_value_that_the_wsdl_has_as_a_list_is_written_under_lists() {
    let comparison = compare(&[("first.wsdl", FIRST)]);
    assert_eq!(
        comparison.additions.lists,
        BTreeMap::from([("Widget".to_owned(), BTreeSet::from(["sku".to_owned()]))])
    );
    assert!(comparison
        .disagreements
        .iter()
        .all(|disagreement| !matches!(
            disagreement,
            Disagreement::ElementCardinality { element, .. } if element == "sku"
        )));
    assert!(comparison
        .to_string()
        .contains("lists: 1 types, 1 elements"));
    let json = comparison
        .additions
        .to_json()
        .expect("the additions serialize");
    assert!(json.contains("\"lists\""), "{json}");
    let read_back = SchemaAdditions::from_json(&json).expect("the file reads back");
    assert_eq!(read_back.lists, comparison.additions.lists);
}

#[test]
fn the_host_and_the_rest_of_the_address_never_reach_the_output() {
    let additions = both().additions;
    let json = additions.to_json().expect("the additions serialize");
    for leaked in [
        "leaky-host",
        "other-host",
        "example.test",
        "00D0",
        "services",
        "https",
    ] {
        assert!(!json.contains(leaked), "{leaked} is in {json}");
    }
}

#[test]
fn the_same_inputs_give_the_same_bytes() {
    let first = both().additions.to_json().expect("the additions serialize");
    let second = both().additions.to_json().expect("the additions serialize");
    assert_eq!(first, second);
    assert!(first.ends_with("}\n"));
    let read_back = SchemaAdditions::from_json(&first).expect("the file reads back");
    assert_eq!(read_back.to_json().expect("the additions serialize"), first);
}

fn read_error(file: &str) -> WsdlReadError {
    Wsdl::read(&fixture("schema_additions").join(file), "fixture")
        .expect_err("the WSDL fixture is refused")
}

#[test]
fn an_xml_schema_type_with_no_stated_meaning_is_refused_by_name() {
    let error = read_error("unknown_xsd_type.wsdl");
    assert!(matches!(error, WsdlReadError::Schema { .. }), "{error}");
    assert!(error.to_string().contains("token"), "{error}");
}

#[test]
fn the_xml_schema_namespace_is_found_by_its_uri_and_not_by_the_prefix_xsd() {
    let error = read_error("renamed_xsd_prefix.wsdl");
    assert!(matches!(error, WsdlReadError::Schema { .. }), "{error}");
    assert!(error.to_string().contains("token"), "{error}");

    let additions = compare_one("other_xsd_prefix.wsdl", "other prefix").additions;
    assert_eq!(
        additions.types["Holder"].elements,
        [element("word", "token", true, false)],
        "xsd:token in another namespace is a type named token"
    );
    assert_eq!(additions.undeclared, ["token"]);
}

#[test]
fn a_file_that_ends_inside_an_open_element_is_refused() {
    let error = read_error("truncated.wsdl");
    assert!(matches!(error, WsdlReadError::Xml { .. }), "{error}");
    assert!(error.to_string().contains("service"), "{error}");
}

#[test]
fn a_type_declared_twice_in_one_file_is_an_error_naming_the_type() {
    let error = read_error("duplicate_type.wsdl");
    assert!(error.to_string().contains("Holder"), "{error}");
}

#[test]
fn a_type_declared_under_the_name_of_an_xml_schema_scalar_is_an_error_naming_the_type() {
    for (file, name) in [
        ("scalar_named_complex_type.wsdl", "string"),
        ("scalar_named_simple_type.wsdl", "int"),
    ] {
        let error = read_error(file);
        assert!(
            matches!(&error, WsdlReadError::ScalarName { name: found } if found == name),
            "{file}: {error}"
        );
        assert!(error.to_string().contains(name), "{error}");
    }
}

#[test]
fn a_later_address_without_a_version_keeps_the_version_already_found() {
    let wsdl = wsdl("two_addresses.wsdl", "two addresses");
    assert_eq!(wsdl.source.api_version, "68.0");
}

#[test]
fn a_key_the_additions_file_does_not_define_is_refused() {
    let json = both().additions.to_json().expect("the additions serialize");
    let top = json.replacen("{\n", "{\n  \"surprise\": 1,\n", 1);
    let error = SchemaAdditions::from_json(&top).expect_err("an unknown top-level key");
    assert!(chain(&error).contains("surprise"), "{}", chain(&error));
    let nested = json.replacen("\"api_version\"", "\"surprise\": 1, \"api_version\"", 1);
    let error = SchemaAdditions::from_json(&nested).expect_err("an unknown key in a source");
    assert!(chain(&error).contains("surprise"), "{}", chain(&error));
}

#[test]
fn an_element_named_twice_in_the_lists_of_one_type_is_refused_naming_it() {
    let json = r#"{ "format": 1, "sources": [], "types": {}, "elements": {}, "enums": {},
        "enum_values": {}, "numbers": {}, "lists": { "ZzWidget": ["tags", "tags"] } }"#;
    let error = SchemaAdditions::from_json(json).expect_err("a list named twice");
    assert!(
        matches!(&error, sf_typegen::schema_additions::AdditionsReadError::DuplicateList { owner, element }
            if owner == "ZzWidget" && element == "tags"),
        "{error}"
    );
    let once = json.replace("[\"tags\", \"tags\"]", "[\"tags\"]");
    SchemaAdditions::from_json(&once).expect("one element named once");
}

#[test]
fn a_file_without_a_format_or_with_another_one_is_refused_naming_both_versions() {
    let json = both().additions.to_json().expect("the additions serialize");
    assert!(json.contains("\"format\": 1"), "{json}");
    let without = json.replacen("  \"format\": 1,\n", "", 1);
    SchemaAdditions::from_json(&without).expect_err("no format");
    let other = json.replacen("\"format\": 1", "\"format\": 2", 1);
    let error = SchemaAdditions::from_json(&other).expect_err("another format");
    let text = error.to_string();
    assert!(text.contains('2') && text.contains('1'), "{text}");
}

#[test]
fn run_writes_the_additions_file_and_returns_a_summary_of_disagreeing_sources() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let out = directory.path().join("nested").join("additions.json");
    let fixtures = fixture("schema_additions");
    let command = SchemaAdditionsCommand {
        wsdls: vec![
            (fixtures.join("first.wsdl"), FIRST.to_owned()),
            (fixtures.join("second.wsdl"), SECOND.to_owned()),
        ],
        declarations: fixtures.join("metadata.d.ts"),
        out: out.clone(),
    };
    let summary = command.run().expect("the fixtures run");
    let written = std::fs::read_to_string(&out).expect("the additions file is written");
    assert_eq!(
        written,
        both().additions.to_json().expect("the additions serialize")
    );
    assert_eq!(summary.out, out);
    assert!(summary.sources_disagree(), "{summary}");
    let text = summary.to_string();
    assert!(
        text.starts_with(&format!("wrote {}\n", out.display())),
        "{text}"
    );
    assert!(text.contains("disagreements not written: 2"), "{text}");
}
