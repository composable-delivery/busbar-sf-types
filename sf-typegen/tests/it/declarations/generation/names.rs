//! "Names" on `DeclarationSources::generate`: the Rust name of each enum variant, its wire
//! form, and the child modules that same-named types are split into after placement.

use super::generated_crate::fixture_crate;
use crate::generated::{generate, named, ty};
use std::fs;
use std::process::Command;

/// Each enum of the `enum_variants` fixture with its variants, in declaration order, as
/// (Rust name, literal): one row per clause of the variant rule.
const ENUMS: &[(&str, &[(&str, &str)])] = &[
    (
        "ZzMode",
        &[
            // A hyphen is not an identifier character: it becomes `_`, and each part is
            // capitalised.
            ("DeleteOnly", "delete-only"),
            // Split at `_`; the rest of each part keeps its case.
            ("LAChat", "LA_Chat"),
            // All lowercase: the first letter is capitalised.
            ("Ios", "ios"),
            // All uppercase: kept.
            ("IOS", "IOS"),
            // Parentheses dropped, the space becomes `_`.
            ("ValueLegacy", "Value (Legacy)"),
            // A leading digit takes a leading `_`.
            ("_9lives", "9lives"),
            // `Self` cannot be a variant name.
            ("SelfValue", "Self"),
            // Three literals that give one name: the first keeps it, the next take `2`, `3`.
            ("AB", "a-b"),
            ("AB2", "a_b"),
            ("AB3", "a b"),
            // The second `ios` gives no variant.
        ],
    ),
    (
        "ZzSymbols",
        &[
            // The empty literal.
            ("Empty", ""),
            // One separator: no letter or digit.
            ("Symbol", "-"),
            // A second, different all-symbol literal takes `2`.
            ("Symbol2", "+/"),
            // The literal `Empty` comes after the empty literal, so it takes `2`.
            ("Empty2", "Empty"),
        ],
    ),
    (
        "ZzEmptyFirst",
        &[
            // The literal `Empty` first keeps the name; the empty literal after it takes `2`.
            ("Empty", "Empty"),
            ("Empty2", ""),
        ],
    ),
];

#[test]
fn enum_variant_names_follow_the_variant_rule_with_a_rename_exactly_where_they_differ() {
    let generated = generate("enum_variants");
    for (name, variants) in ENUMS {
        let expected: Vec<(String, Option<String>)> = variants
            .iter()
            .map(|(rust, literal)| {
                let rename = (rust != literal).then(|| (*literal).to_owned());
                ((*rust).to_owned(), rename)
            })
            .collect();
        assert_eq!(generated.enum_variants(name), expected, "{name}");
    }
}

/// The name, up to the index, of each module [`round_trip_tests`] writes; also the filter that
/// selects exactly those modules' tests.
const ROUND_TRIP_MODULE_PREFIX: &str = "variant_round_trip_";

/// A `#[cfg(test)]` module for the generated crate asserting that each variant of the enum at
/// `path` is its literal on the wire, both ways, and that the first is the `Default`.
fn round_trip_tests(index: usize, path: &str, variants: &[(&str, &str)]) -> String {
    let mut cases = String::new();
    for (rust, literal) in variants {
        cases.push_str(&format!("        ({path}::{rust}, {literal:?}),\n"));
    }
    let (first_rust, first_literal) = variants[0];
    format!(
        "\n#[cfg(test)]\nmod {ROUND_TRIP_MODULE_PREFIX}{index} {{\n\
         #[test]\n\
         fn each_variant_is_its_literal_on_the_wire() {{\n\
         let cases = [\n{cases}    ];\n\
         for (variant, literal) in cases {{\n\
         let text = serde_json::to_string(&variant).expect(\"serializes\");\n\
         assert_eq!(text, serde_json::to_string(literal).expect(\"a string\"), \"{{literal}}\");\n\
         let back: {path} = serde_json::from_str(&text).expect(\"deserializes\");\n\
         assert_eq!(serde_json::to_string(&back).expect(\"serializes\"), text, \"{{literal}}\");\n\
         }}\n\
         }}\n\
         #[test]\n\
         fn the_first_variant_is_the_default() {{\n\
         assert_eq!(\n\
         serde_json::to_string(&<{path} as Default>::default()).expect(\"serializes\"),\n\
         serde_json::to_string(&{path}::{first_rust}).expect(\"serializes\"),\n\
         );\n\
         assert_eq!(serde_json::to_string(&{path}::{first_rust}).expect(\"serializes\"), {quoted:?});\n\
         }}\n\
         }}\n",
        quoted = format!("\"{first_literal}\""),
    )
}

#[test]
fn each_enum_variant_round_trips_to_its_exact_literal_in_the_compiled_crate() {
    let krate = fixture_crate("enum_variants");
    let lib = krate.src.join("lib.rs");
    let mut text = fs::read_to_string(&lib).expect("the generated lib.rs");
    let mut features = Vec::new();
    for (index, (name, variants)) in ENUMS.iter().enumerate() {
        let t = named(&krate.generation, name);
        text.push_str(&round_trip_tests(
            index,
            &format!("crate::{}::{}", t.module, t.rust_name),
            variants,
        ));
        features.push(t.feature.clone());
    }
    fs::write(&lib, text).expect("extending lib.rs");
    features.sort();
    features.dedup();
    let output = Command::new(env!("CARGO"))
        .args(["test", "--lib", "--offline", "--no-default-features"])
        .args(["--features", &features.join(",")])
        .arg("--manifest-path")
        .arg(&krate.manifest)
        .args(["--", ROUND_TRIP_MODULE_PREFIX])
        .env("CARGO_TARGET_DIR", krate.dir.path().join("target"))
        .env_remove("RUSTFLAGS")
        .output()
        .expect("running cargo");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "cargo test --features {features:?} failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for index in 0..ENUMS.len() {
        for test in [
            "each_variant_is_its_literal_on_the_wire",
            "the_first_variant_is_the_default",
        ] {
            let line = format!("test {ROUND_TRIP_MODULE_PREFIX}{index}::{test} ... ok");
            assert!(stdout.contains(&line), "missing `{line}` in:\n{stdout}");
        }
    }
    // The filter selects only the modules this test appended, so the count line is exactly
    // two tests for each enum, whatever other tests the crate has.
    let expected = format!(
        "test result: ok. {} passed; 0 failed; 0 ignored; 0 measured;",
        2 * ENUMS.len()
    );
    assert!(
        stdout.contains(&expected),
        "missing `{expected}` in:\n{stdout}"
    );
}

#[test]
fn same_named_types_placed_in_one_module_are_split_into_child_modules_on_its_feature() {
    let generated = generate("same_name_placed_by_use");
    assert_eq!(
        generated.shape("ApexComp", "first"),
        ty("crate::metadata::apex::zz_first::ZzShared")
    );
    assert_eq!(
        generated.shape("ApexComp", "second"),
        ty("crate::metadata::apex::zz_second::ZzShared")
    );
    for child in ["metadata::apex::zz_first", "metadata::apex::zz_second"] {
        assert_eq!(generated.feature_of_module(child), "apex", "{child}");
        let types: Vec<_> = generated
            .generation
            .types
            .iter()
            .filter(|t| t.module == child)
            .collect();
        assert_eq!(types.len(), 1, "{child}: {types:?}");
        assert_eq!(types[0].rust_name, "ZzShared");
        assert_eq!(types[0].feature, "apex");
    }
    let shared = &generated.generation.shared_rust_names;
    assert_eq!(shared.len(), 1, "{shared:?}");
    assert_eq!(shared[0].rust_name, "ZzShared");
}

#[test]
fn same_named_types_from_one_file_take_their_namespaces_names_as_a_prefix_instead() {
    // `ZzAlpha.ZzShared` and `ZzBeta.ZzShared`, both in `apex.d.ts`, both used only by
    // `ApexComp`: no child module, each Rust name prefixed by its namespace's name.
    let generated = generate("same_name_one_file");
    assert_eq!(
        generated.shape("ApexComp", "alpha"),
        ty("crate::metadata::apex::ZzAlphaZzShared")
    );
    assert_eq!(
        generated.shape("ApexComp", "beta"),
        ty("crate::metadata::apex::ZzBetaZzShared")
    );
    for t in generated
        .generation
        .types
        .iter()
        .filter(|t| t.salesforce_name.as_deref() == Some("ZzShared"))
    {
        assert_eq!(t.module, "metadata::apex", "{}", t.rust_name);
        assert_eq!(t.feature, "apex", "{}", t.rust_name);
    }
    assert!(generated.generation.shared_rust_names.is_empty());
}
