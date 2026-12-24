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

/// What the table text states: the default module, and each settings type with the module
/// its row writes, when it writes one. The text is one invocation of the macro
/// `settings_statics`.
fn table(text: &str) -> (String, Vec<(String, Option<String>)>) {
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
    let [TokenTree::Ident(default_word), default, TokenTree::Ident(types_word), TokenTree::Group(group)] =
        tokens.as_slice()
    else {
        panic!("the table is a default module and the types");
    };
    assert_eq!(default_word, "default_module");
    assert_eq!(types_word, "types");
    assert_eq!(group.delimiter(), Delimiter::Brace);
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    for token in group.stream() {
        if matches!(&token, TokenTree::Punct(comma) if comma.as_char() == ',') {
            let mut strings = std::mem::take(&mut row).into_iter();
            let name = strings.next().expect("a row names its type");
            let module = strings.next();
            assert!(strings.next().is_none(), "{name}");
            rows.push((name, module));
        } else {
            row.push(string(&token));
        }
    }
    assert!(row.is_empty(), "every row ends in a comma");
    (string(default), rows)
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
/// with its module unless that is the default, and that what the generated crate derives of
/// each holds: its Rust name, the name of its component and the feature of its module.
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
    for (name, module) in &rows {
        let descriptor = settings[name.as_str()];
        assert_ne!(module.as_deref(), Some(default.as_str()), "{name}");
        let module = module.as_deref().unwrap_or(&default);
        assert_eq!(descriptor.module, module, "{name}");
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
fn the_table_lists_each_settings_type_with_its_module() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source("settings_types")])
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|e| panic!("{TABLE_FILE}: {e}"));
    assert_eq!(
        text.lines().skip(2).collect::<Vec<&str>>(),
        [
            "crate::descriptor::settings_statics! {",
            "    default_module \"settings::org_settings\"",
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
    assert_eq!(table(&text), (String::new(), Vec::new()));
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
