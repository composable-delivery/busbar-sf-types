//! `dyn_component_parser.rs`, the table behind `busbar_sf_types::dyn_component`: one arm for
//! each metadata component and settings type, by Salesforce name, under the type's feature.

use crate::generated::{fixture_source, named, sources};
use sf_typegen::declarations::{Generation, OutputCrate};
use std::fs;

/// The file's name, beside the hand-written `dyn_component.rs`.
const FILE: &str = "dyn_component_parser.rs";

/// Generates `case` and returns what was generated with the text of the parser table.
fn generate(case: &str) -> (Generation, String) {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source(case)])
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(FILE))
        .unwrap_or_else(|error| panic!("reading {FILE}: {error}"));
    (generation, text)
}

/// The arms of `text`: each Salesforce name with the `cfg` line above it and the path of the
/// type it parses.
fn arms(text: &str) -> Vec<(String, String, String)> {
    let file = syn::parse_file(text).expect("the table is Rust");
    let function = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Fn(function) if function.sig.ident == "parser" => Some(function),
            _ => None,
        })
        .expect("a function `parser`");
    let matched = function
        .block
        .stmts
        .iter()
        .find_map(|statement| match statement {
            syn::Stmt::Expr(syn::Expr::Match(matched), _) => Some(matched),
            _ => None,
        })
        .expect("a match");
    matched
        .arms
        .iter()
        .filter_map(|arm| {
            let syn::Pat::Lit(literal) = &arm.pat else {
                return None;
            };
            let syn::Lit::Str(name) = &literal.lit else {
                return None;
            };
            let cfg = arm
                .attrs
                .iter()
                .map(|attribute| {
                    let tokens = &attribute.meta;
                    quote::quote!(#tokens).to_string()
                })
                .collect::<Vec<_>>()
                .join(" ");
            let body = &arm.body;
            let body = quote::quote!(#body)
                .to_string()
                .replace(' ', "")
                .trim_matches(['{', '}'])
                .to_owned();
            Some((name.value(), cfg, body))
        })
        .collect()
}

#[test]
fn a_component_and_a_settings_type_have_an_arm_under_their_feature() {
    let (generation, text) = generate("metadata_bases");
    let arms = arms(&text);
    for name in ["ApexWidget", "ApexScript", "ApexToolSettings"] {
        let t = named(&generation, name);
        let module = &t.module;
        let arm = arms
            .iter()
            .find(|(arm_name, _, _)| arm_name == name)
            .unwrap_or_else(|| panic!("no arm for {name}"));
        assert_eq!(
            arm.1,
            format!("cfg (feature = \"{}\")", t.feature),
            "{name}"
        );
        let parses = format!("Some(|xml|{{<crate::{module}::{name}as");
        assert!(arm.2.starts_with(&parses), "{name}: {}", arm.2);
    }
}

#[test]
fn only_metadata_components_and_settings_types_have_an_arm() {
    let (generation, text) = generate("metadata_bases");
    let names: Vec<String> = arms(&text).into_iter().map(|(name, _, _)| name).collect();
    assert!(!names.contains(&"ApexPart".to_owned()), "{names:?}");
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(generation.types.iter().any(|t| t.rust_name == "ApexPart"));
}

#[test]
fn the_arms_are_sorted_by_salesforce_name_without_a_repeat() {
    let (_, text) = generate("metadata_bases");
    let names: Vec<String> = arms(&text).into_iter().map(|(name, _, _)| name).collect();
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(names, sorted);
}

#[test]
fn emitting_twice_gives_identical_text() {
    assert_eq!(generate("metadata_bases").1, generate("metadata_bases").1);
}
