//! Generation of the table of registered metadata types from Salesforce's registry file.
//!
//! The input is `metadataRegistry.json` of Salesforce's source-deploy-retrieve library
//! (Apache-2.0), copied unchanged into `sf-typegen/registry/source-deploy-retrieve/` beside
//! `LICENSE.txt` and a `SOURCE` file naming the repository and the commit. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. read | [`RegistryFile`] | the file as typed structs; a field or strategy value the generator does not know is an error |
//! | 2. check | [`MetadataRegistry::parse`] | the `suffixes`, `strictDirectoryNames` and `childTypes` indexes agree with the types, or an error lists every disagreement |
//! | 3. render | [`MetadataRegistry::to_rust`] | the text of one Rust file holding the static tables |
//! | 4. write | [`RegistryCommand`] | `crates/sf-types/src/registry/table.rs` |
//!
//! The output is deterministic: running the generator twice gives identical bytes. The tables
//! are `#[rustfmt::skip]` and one type per line, so `cargo fmt` leaves them as written.
//!
//! This module does not depend on `busbar-sf-types`, so a generated crate that does not
//! compile never stops the generator from building. The strategy enums of [`raw`] mirror
//! those of `busbar_sf_types::registry`.
//!
//! [`describe`] reads the committed `describeMetadata` result; it is the input of one test
//! that compares it with the registry.

mod checked;
mod command;
pub mod describe;
pub mod raw;
mod render;

#[cfg(test)]
mod describe_check;

pub use checked::{Disagreement, MetadataRegistry, RegistryError, Source};
pub use command::{read_registry, read_registry_presets, RegistryCommand, RegistryCommandError};
pub use raw::{RegistryFile, RegistryPreset};

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str =
        "https://example.org/repository\n0123456789abcdef0123456789abcdef01234567\n";

    /// A registry of a parent with one child, a strict directory, a folder type and strategies.
    const SMALL: &str = r#"{
  "types": {
    "parent": {
      "id": "parent", "name": "Parent", "directoryName": "parents", "suffix": "parent",
      "strictDirectoryName": true,
      "strategies": {"adapter": "decomposed", "transformer": "decomposed", "decomposition": "folderPerType"},
      "children": {
        "types": {"kid": {"id": "kid", "name": "Kid", "directoryName": "kids", "suffix": "kid"}},
        "suffixes": {"kid": "kid"},
        "directories": {"kids": "kid"}
      }
    },
    "plain": {"id": "plain", "name": "Plain", "directoryName": "plains", "suffix": "plain", "isAddressable": false}
  },
  "suffixes": {"parent": "parent", "plain": "plain"},
  "strictDirectoryNames": {"parents": "parent"},
  "childTypes": {"kid": "parent"}
}"#;

    fn parse(json: &str) -> Result<MetadataRegistry, RegistryError> {
        MetadataRegistry::parse(json, SOURCE)
    }

    #[test]
    fn a_small_registry_renders_one_line_per_type() {
        let registry = parse(SMALL).unwrap();
        let text = registry.to_rust();
        assert!(text.contains("[RegisteredType; 2]"));
        let parent = "RegisteredType::new(\"parent\", \"Parent\", \"parents\")\
            .with_suffix(\"parent\").with_strict_directory_name(true)\
            .with_adapter(Adapter::Decomposed).with_transformer(Transformer::Decomposed)\
            .with_decomposition(Decomposition::FolderPerType)\
            .with_children(&[RegisteredType::new(\"kid\", \"Kid\", \"kids\").with_suffix(\"kid\")]),";
        assert!(text.contains(parent), "{text}");
        assert!(text.contains(
            "RegisteredType::new(\"plain\", \"Plain\", \"plains\").with_suffix(\"plain\")\
             .with_is_addressable(false),"
        ));
        assert!(text.contains("(\"kid\", \"Kid\")"));
        assert!(text.contains("0123456789abcdef0123456789abcdef01234567"));
        let types = text
            .lines()
            .filter(|line| line.trim_start().starts_with("RegisteredType::new("))
            .count();
        assert_eq!(types, 2, "the child is on its parent's line");
    }

    #[test]
    fn emitting_twice_gives_identical_text() {
        let first = parse(SMALL).unwrap().to_rust();
        let second = parse(SMALL).unwrap().to_rust();
        assert_eq!(first, second);
    }

    #[test]
    fn a_field_the_generator_does_not_know_is_refused() {
        let json = SMALL.replacen(
            "\"suffix\": \"plain\",",
            "\"suffix\": \"plain\", \"novel\": 1,",
            1,
        );
        let error = parse(&json).unwrap_err();
        assert!(
            matches!(&error, RegistryError::Json(source) if source.to_string().contains("novel")),
            "{error}"
        );
    }

    #[test]
    fn a_strategy_value_the_generator_does_not_know_is_refused() {
        let json = SMALL.replacen("\"folderPerType\"", "\"everywhere\"", 1);
        assert!(matches!(parse(&json), Err(RegistryError::Json(_))));
        let json = SMALL.replacen(
            "\"decomposed\", \"transformer\"",
            "\"novel\", \"transformer\"",
            1,
        );
        assert!(matches!(parse(&json), Err(RegistryError::Json(_))));
    }

    #[test]
    fn an_index_that_disagrees_with_the_types_is_an_error_listing_each_disagreement() {
        let json = SMALL
            .replacen(
                "\"suffixes\": {\"parent\": \"parent\"",
                "\"suffixes\": {\"parent\": \"plain\"",
                1,
            )
            .replacen(
                "\"childTypes\": {\"kid\": \"parent\"}",
                "\"childTypes\": {\"kid\": \"plain\"}",
                1,
            );
        let RegistryError::IndexesDisagree(found) = parse(&json).unwrap_err() else {
            panic!("expected the indexes to disagree");
        };
        let indexes: Vec<&str> = found.iter().map(|d| d.index).collect();
        assert_eq!(
            indexes,
            ["suffixes", "childTypes", "childTypes"],
            "{found:?}"
        );
    }

    #[test]
    fn a_strict_directory_missing_from_its_index_is_an_error() {
        let json = SMALL.replacen(
            "\"strictDirectoryNames\": {\"parents\": \"parent\"}",
            "\"strictDirectoryNames\": {}",
            1,
        );
        assert!(matches!(
            parse(&json),
            Err(RegistryError::IndexesDisagree(_))
        ));
    }

    #[test]
    fn a_key_that_is_not_the_id_and_a_repeated_name_are_errors() {
        let json = SMALL.replacen(
            "\"plain\": {\"id\": \"plain\"",
            "\"plain\": {\"id\": \"other\"",
            1,
        );
        assert!(matches!(
            parse(&json),
            Err(RegistryError::KeyIsNotId { .. })
        ));
        let json = SMALL.replacen("\"name\": \"Kid\"", "\"name\": \"Plain\"", 1);
        assert!(matches!(
            parse(&json),
            Err(RegistryError::Duplicate { what: "name", .. })
        ));
    }

    #[test]
    fn the_source_file_must_hold_a_url_and_a_commit() {
        assert!(Source::parse(SOURCE).is_ok());
        assert!(matches!(
            Source::parse("https://x\nabc\n"),
            Err(RegistryError::Source)
        ));
        assert!(matches!(
            Source::parse("https://x\n"),
            Err(RegistryError::Source)
        ));
    }

    /// The committed table is what the committed registry generates.
    #[test]
    fn committed_table_is_current() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let registry = read_registry(&root.join("registry/source-deploy-retrieve")).unwrap();
        let committed =
            std::fs::read_to_string(root.join("../crates/sf-types/src/registry/table.rs")).unwrap();
        assert_eq!(
            committed,
            registry.to_rust(),
            "run `cargo run -p sf-typegen --bin metadata_registry` to regenerate the table"
        );
    }
}
