//! `sf_typegen::schema_additions` on the fixtures under `tests/fixtures/schema_additions/`:
//! `metadata.d.ts` declares `Widget`, `Part`, `Status` and `Metadata`; `first.wsdl` and
//! `second.wsdl` declare more.

use crate::generated::{fixture, package, sources};
use sf_typegen::declarations::{DeclarationSource, DeclaredSchema};
use sf_typegen::schema_additions::{
    Comparison, Disagreement, Element, NumericKind, Redeclared, SchemaAdditions, Source, Wsdl,
    WsdlReadError, WsdlUnion,
};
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
                element: "sku".to_owned(),
                declared_list: false,
                wsdl_list: true,
            },
        ]
    );
    assert!(comparison
        .additions
        .elements
        .values()
        .flatten()
        .all(|e| e.name != "name" && e.name != "sku"));
    let text = comparison.to_string();
    assert!(text.contains("Part.name: the declarations have string, the WSDL has xsd:boolean"));
    assert!(text.contains("Widget.sku: the declarations have one value, the WSDL has a list"));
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
