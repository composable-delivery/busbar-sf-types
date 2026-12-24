//! The generated `settings_table.rs`, on a fixture of two settings types and on the committed
//! inputs, and what the generated crate derives from a row of it.

use crate::generated::{committed_generation, fixture_source, sources};
use proc_macro2::{Delimiter, TokenTree};
use sf_typegen::declarations::{Generation, OutputCrate, TypeDescriptor, TypeKind};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The file the generator writes.
const TABLE_FILE: &str = "settings_table.rs";

/// The string the literal `token` holds.
fn string(token: &TokenTree) -> String {
    let TokenTree::Literal(literal) = token else {
        panic!("a string literal was expected, not {token:?}");
    };
    let literal: syn::LitStr = syn::parse_str(&literal.to_string()).expect("a string literal");
    literal.value()
}

/// A module and the Cargo feature that compiles it, as the table states the two together.
type Placement = (String, String);

/// What the table text states: the default module with its feature, when it states one, and
/// each settings type with the module and feature its row writes, when it writes them. The
/// text is one invocation of the macro `settings_statics`.
fn table(text: &str) -> (Option<Placement>, Vec<(String, Option<Placement>)>) {
    let file = syn::parse_file(text).expect("the table is a Rust file");
    let [syn::Item::Macro(invocation)] = file.items.as_slice() else {
        panic!("the table is one macro invocation");
    };
    let path = &invocation.mac.path;
    assert_eq!(
        quote::quote!(#path).to_string(),
        "crate :: descriptor :: settings_statics"
    );
    let tokens: Vec<TokenTree> = invocation.mac.tokens.clone().into_iter().collect();
    let (default, types_word, group) = match tokens.as_slice() {
        [TokenTree::Ident(module_word), module, TokenTree::Ident(feature_word), feature, TokenTree::Ident(types_word), TokenTree::Group(group)] =>
        {
            assert_eq!(module_word, "default_module");
            assert_eq!(feature_word, "default_feature");
            (Some((string(module), string(feature))), types_word, group)
        }
        [TokenTree::Ident(types_word), TokenTree::Group(group)] => (None, types_word, group),
        _ => panic!("the table is the types, after a default module and feature or after none"),
    };
    assert_eq!(types_word, "types");
    assert_eq!(group.delimiter(), Delimiter::Brace);
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    for token in group.stream() {
        if matches!(&token, TokenTree::Punct(comma) if comma.as_char() == ',') {
            let strings = std::mem::take(&mut row);
            match strings.as_slice() {
                [name] => rows.push((name.clone(), None)),
                [name, module, feature] => {
                    rows.push((name.clone(), Some((module.clone(), feature.clone()))));
                }
                _ => panic!("a row is a name, or a name, a module and a feature: {strings:?}"),
            }
        } else {
            row.push(string(&token));
        }
    }
    assert!(row.is_empty(), "every row ends in a comma");
    (default, rows)
}

/// The settings types of `generation`, in ascending order of Salesforce name.
fn settings_types(generation: &Generation) -> BTreeMap<&str, &TypeDescriptor> {
    generation
        .types
        .iter()
        .filter(|t| t.kind == TypeKind::Settings)
        .map(|t| {
            let name = t
                .salesforce_name
                .as_deref()
                .expect("a settings type is named");
            (name, t)
        })
        .collect()
}

/// Checks that `text` lists the settings types of `generation`, each once, in ascending order,
/// with its module and feature unless they are the default, and that what the generated crate
/// takes each name to be holds: the Rust name, and the name of the component before
/// `Settings`.
fn assert_lists_the_settings_types(text: &str, generation: &Generation) {
    let (default, rows) = table(text);
    let settings = settings_types(generation);
    assert_eq!(
        rows.iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        settings.keys().copied().collect::<Vec<_>>()
    );
    let feature_of: BTreeMap<&str, &str> = generation
        .modules
        .iter()
        .map(|module| (module.path.as_str(), module.feature.as_str()))
        .collect();
    for (name, placement) in &rows {
        let descriptor = settings[name.as_str()];
        let (module, feature) = placement
            .as_ref()
            .or(default.as_ref())
            .unwrap_or_else(|| panic!("{name} has no module, and the table states no default"));
        assert_ne!(
            placement.as_ref().map(|(module, _)| module),
            default.as_ref().map(|(module, _)| module),
            "{name} restates the default module"
        );
        assert_eq!(&descriptor.module, module, "{name}");
        assert_eq!(&descriptor.feature, feature, "{name}");
        let module = module.as_str();
        assert_eq!(&descriptor.rust_name, name);
        assert_eq!(
            descriptor.settings_member.as_deref(),
            name.strip_suffix("Settings"),
            "{name}"
        );
        assert_eq!(
            feature_of.get(module).copied(),
            Some(descriptor.feature.as_str()),
            "{name}"
        );
    }
}

#[test]
fn the_table_lists_each_settings_type_with_its_module_and_feature() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source("settings_types")])
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|e| panic!("{TABLE_FILE}: {e}"));
    assert_eq!(
        text.lines().skip(3).collect::<Vec<&str>>(),
        [
            "crate::descriptor::settings_statics! {",
            "    default_module \"settings::org_settings\"",
            "    default_feature \"settings\"",
            "    types {",
            "        \"IndustriesManufacturingSettings\",",
            "        \"SecuritySettings\",",
            "    }",
            "}",
        ]
    );
    assert_lists_the_settings_types(&text, &generation);
}

#[test]
fn a_generation_with_no_settings_type_writes_an_empty_table() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source("additions")])
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|e| panic!("{TABLE_FILE}: {e}"));
    assert!(settings_types(&generation).is_empty());
    assert_eq!(table(&text), (None, Vec::new()));
}

#[test]
fn the_committed_table_lists_every_committed_settings_type() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/src")
        .join(TABLE_FILE);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let generation = committed_generation();
    assert!(!settings_types(generation).is_empty());
    assert_lists_the_settings_types(&text, generation);
}
