//! The list semantics the generator derives from the registry and the presets of a generation,
//! and the statements it refuses, on the fixture `tests/fixtures/list_semantics/`.

use crate::generated::{fixture_source, generate_error_from, generate_from, sources};
use sf_typegen::declarations::{
    DeclarationSources, GenerationError, ListSemantics, ListSemanticsError, Multiplicity,
    OutputCrate, StatedBy,
};
use sf_typegen::registry::{RegistryFile, RegistryPreset};

fn preset(name: &str, file: RegistryFile) -> RegistryPreset {
    RegistryPreset::new(name, file)
}

/// One child type of `ZzParent` as the registry writes it: `element` is its `xmlElementName`
/// when given (its `directoryName` is `directory`), `unique_id` its `uniqueIdElement`.
fn child(id: &str, directory: &str, element: Option<&str>, unique_id: Option<&str>) -> String {
    let element = element
        .map(|element| format!(r#","xmlElementName":"{element}""#))
        .unwrap_or_default();
    let unique_id = unique_id
        .map(|key| format!(r#","uniqueIdElement":"{key}""#))
        .unwrap_or_default();
    format!(
        r#""{id}":{{"id":"{id}","name":"{id}","directoryName":"{directory}"{element}{unique_id}}}"#
    )
}

/// A registry with one type, named `parent`, that has the `children` and the `transformer`
/// strategy.
fn registry_of(parent: &str, transformer: &str, children: &[String]) -> RegistryFile {
    let children = children.join(",");
    let text = format!(
        r#"{{
  "types": {{"zzparent": {{
    "id": "zzparent", "name": "{parent}", "directoryName": "zzparents",
    "strategies": {{"adapter": "default", "transformer": "{transformer}"}},
    "children": {{"types": {{{children}}}, "suffixes": {{}}}}
  }}}},
  "suffixes": {{}}, "strictDirectoryNames": {{}}, "childTypes": {{}}
}}"#
    );
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

/// A registry whose one child states a list of `ZzParent`: `items` with the `unique_id`.
fn keyed(field: &str, unique_id: &str) -> RegistryFile {
    registry_of(
        "ZzParent",
        "standard",
        &[child("zzchild", "kids", Some(field), Some(unique_id))],
    )
}

/// A registry whose one child states the list `field` of `ZzParent` as a decomposed child.
fn decomposed(field: &str) -> RegistryFile {
    registry_of(
        "ZzParent",
        "decomposed",
        &[child("zzchild", "kids", Some(field), None)],
    )
}

fn base() -> DeclarationSources {
    sources([fixture_source("list_semantics")])
}

fn semantics(
    generated: &crate::generated::Generated,
    owner: &str,
    field: &str,
) -> Option<ListSemantics> {
    generated
        .generation
        .types
        .iter()
        .find(|t| t.salesforce_name.as_deref() == Some(owner))
        .and_then(|t| t.fields.iter().find(|f| f.wire_name == field))
        .unwrap_or_else(|| panic!("{owner}.{field} is generated"))
        .list_semantics
        .clone()
}

fn set(key: &str) -> Option<ListSemantics> {
    Some(ListSemantics::Set {
        keys: vec![key.into()],
    })
}

fn refused(sources: DeclarationSources) -> ListSemanticsError {
    match generate_error_from(sources) {
        GenerationError::ListSemantics(error) => error,
        other => panic!("expected a list semantics error, got {other}"),
    }
}

#[test]
fn a_child_with_a_unique_id_element_makes_a_set_keyed_by_it_and_every_other_list_is_unclassified() {
    let generated = generate_from(base().with_registry(keyed("items", "name")));
    assert_eq!(semantics(&generated, "ZzParent", "items"), set("name"));
    assert_eq!(
        semantics(&generated, "ZzParent", "steps"),
        Some(ListSemantics::Unclassified)
    );
    assert_eq!(
        semantics(&generated, "ZzParent", "others"),
        Some(ListSemantics::Unclassified)
    );
    assert_eq!(
        semantics(&generated, "ZzItem", "tags"),
        Some(ListSemantics::Unclassified)
    );
    assert_eq!(semantics(&generated, "ZzParent", "single"), None);
    assert_eq!(semantics(&generated, "ZzItem", "name"), None);
}

#[test]
fn a_child_without_an_element_name_is_the_list_named_by_its_directory() {
    let registry = registry_of(
        "ZzParent",
        "standard",
        &[child("zzchild", "items", None, Some("name"))],
    );
    let generated = generate_from(base().with_registry(registry));
    assert_eq!(semantics(&generated, "ZzParent", "items"), set("name"));
}

/// `ZzNamed` has a `fullName`, which names the file of a decomposed child of that type.
#[test]
fn a_decomposed_child_makes_a_set_keyed_by_the_full_name_of_the_item() {
    let generated = generate_from(base().with_registry(decomposed("named")));
    assert_eq!(semantics(&generated, "ZzParent", "named"), set("fullName"));
}

/// `ZzItem` has no `fullName`, so the file of a decomposed child of that type is named by its
/// `name`.
#[test]
fn a_decomposed_child_of_an_item_without_a_full_name_is_keyed_by_its_name() {
    let generated = generate_from(base().with_registry(decomposed("items")));
    assert_eq!(semantics(&generated, "ZzParent", "items"), set("name"));
}

#[test]
fn a_child_that_states_no_key_leaves_its_list_unclassified() {
    let registry = registry_of(
        "ZzParent",
        "standard",
        &[child("zzchild", "kids", Some("items"), None)],
    );
    let generated = generate_from(base().with_registry(registry));
    assert_eq!(
        semantics(&generated, "ZzParent", "items"),
        Some(ListSemantics::Unclassified)
    );
}

/// The middle type is `ZzGroup`, which holds `members`; the root `ZzParent` has no such field,
/// so reading the leaf with the root as its parent would be refused.
#[test]
fn a_child_of_a_child_is_read_with_its_own_parent() {
    let text = r#"{
  "types": {"zzparent": {
    "id": "zzparent", "name": "ZzParent", "directoryName": "zzparents",
    "children": {"types": {"zzmiddle": {
      "id": "zzmiddle", "name": "ZzGroup", "directoryName": "middles",
      "strategies": {"adapter": "default", "transformer": "decomposed"},
      "children": {"types": {"zzleaf": {
        "id": "zzleaf", "name": "ZzItem", "directoryName": "leaves", "xmlElementName": "members"
      }}, "suffixes": {}}
    }}, "suffixes": {}}
  }},
  "suffixes": {}, "strictDirectoryNames": {}, "childTypes": {}
}"#;
    let registry: RegistryFile = serde_json::from_str(text).expect("a registry");
    let generated = generate_from(base().with_registry(registry));
    assert_eq!(semantics(&generated, "ZzGroup", "members"), set("name"));
    assert_eq!(
        semantics(&generated, "ZzParent", "items"),
        Some(ListSemantics::Unclassified)
    );
}

#[test]
fn without_a_registry_or_presets_every_list_is_unclassified() {
    let generated = generate_from(base());
    for t in &generated.generation.types {
        for f in &t.fields {
            let expected =
                (f.multiplicity == Multiplicity::List).then_some(ListSemantics::Unclassified);
            assert_eq!(
                f.list_semantics, expected,
                "{}.{}",
                t.rust_name, f.wire_name
            );
        }
    }
}

#[test]
fn a_preset_states_sets_as_the_registry_does() {
    let generated =
        generate_from(base().with_registry_preset(preset("beta.json", keyed("items", "name"))));
    assert_eq!(semantics(&generated, "ZzParent", "items"), set("name"));
}

#[test]
fn the_registry_and_a_preset_that_state_one_list_alike_agree() {
    let generated = generate_from(
        base()
            .with_registry(keyed("named", "fullName"))
            .with_registry_preset(preset("beta.json", decomposed("named"))),
    );
    assert_eq!(semantics(&generated, "ZzParent", "named"), set("fullName"));
}

#[test]
fn two_statements_that_give_a_list_different_keys_are_refused_naming_both() {
    let error = refused(
        base()
            .with_registry(keyed("named", "fullName"))
            .with_registry_preset(preset("beta.json", keyed("named", "name"))),
    );
    let ListSemanticsError::ConflictingKeys {
        first,
        first_key,
        second,
        second_key,
    } = &error
    else {
        panic!("expected conflicting keys, got {error}");
    };
    assert_eq!(first.stated_by(), &StatedBy::Registry);
    assert_eq!(second.stated_by(), &StatedBy::Preset("beta.json".into()));
    for statement in [first, second] {
        assert_eq!(statement.owner(), "ZzParent");
        assert_eq!(statement.field(), "named");
        assert_eq!(statement.child(), "zzchild");
    }
    assert_eq!(
        (first_key.as_str(), second_key.as_str()),
        ("fullName", "name")
    );
}

#[test]
fn the_registry_that_gives_one_list_two_keys_is_refused() {
    let registry = registry_of(
        "ZzParent",
        "standard",
        &[
            child("zzchild", "kids", Some("named"), Some("fullName")),
            child("zzchild2", "kids2", Some("named"), Some("name")),
        ],
    );
    let error = refused(base().with_registry(registry));
    let ListSemanticsError::ConflictingKeys {
        first,
        first_key,
        second,
        second_key,
    } = &error
    else {
        panic!("expected conflicting keys, got {error}");
    };
    assert_eq!(first.stated_by(), &StatedBy::Registry);
    assert_eq!(second.stated_by(), &StatedBy::Registry);
    assert_eq!(first.child(), "zzchild");
    assert_eq!(second.child(), "zzchild2");
    assert_eq!(
        (first_key.as_str(), second_key.as_str()),
        ("fullName", "name")
    );
}

#[test]
fn a_stated_parent_that_two_generated_structs_are_named_is_refused() {
    let error = refused(
        sources([fixture_source("list_semantics_same_name")]).with_registry(keyed("fromA", "name")),
    );
    assert!(
        matches!(
            &error,
            ListSemanticsError::SeveralTypes { statement, type_name }
                if statement.owner() == "ZzParent" && type_name == "ZzParent"
        ),
        "{error}"
    );
}

#[test]
fn a_stated_child_whose_parent_is_no_generated_struct_is_refused() {
    let registry = registry_of(
        "ZzMissing",
        "standard",
        &[child("zzchild", "kids", Some("items"), Some("name"))],
    );
    let error = refused(base().with_registry(registry));
    assert!(
        matches!(
            &error,
            ListSemanticsError::NoType { statement, type_name }
                if statement.owner() == "ZzMissing"
                    && statement.field() == "items"
                    && statement.child() == "zzchild"
                    && type_name == "ZzMissing"
        ),
        "{error}"
    );
}

#[test]
fn a_stated_child_whose_element_is_no_field_is_refused() {
    let error = refused(base().with_registry(keyed("nothing", "name")));
    assert!(
        matches!(error, ListSemanticsError::NoField { .. }),
        "{error}"
    );
}

#[test]
fn a_stated_child_whose_field_is_not_a_list_is_refused() {
    let error = refused(base().with_registry(keyed("single", "name")));
    assert!(
        matches!(error, ListSemanticsError::NotAList { .. }),
        "{error}"
    );
}

#[test]
fn a_set_of_items_that_are_not_structs_is_refused() {
    let error = refused(base().with_registry(keyed("steps", "name")));
    assert!(
        matches!(error, ListSemanticsError::ItemNotAStruct { .. }),
        "{error}"
    );
}

#[test]
fn a_key_that_is_not_a_field_of_one_value_of_the_item_is_refused() {
    let missing = refused(base().with_registry(keyed("items", "label")));
    assert!(
        matches!(missing, ListSemanticsError::NoKeyField { ref key, .. } if key == "label"),
        "{missing}"
    );
    let listed = refused(base().with_registry(keyed("items", "tags")));
    assert!(
        matches!(listed, ListSemanticsError::NoKeyField { ref key, .. } if key == "tags"),
        "{listed}"
    );
}

#[test]
fn the_written_descriptor_states_the_semantics() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    base()
        .with_registry(keyed("items", "name"))
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let mut written = String::new();
    let mut directories = vec![output.path().to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).expect("a written directory") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                written.push_str(&std::fs::read_to_string(&path).expect("a written file"));
            }
        }
    }
    let squeezed: String = written.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        squeezed.contains(
            r#"list_semantics: Some(crate::descriptor::ListSemantics::Set { keys: &["name"]"#
        ),
        "the set is not written"
    );
    assert!(
        squeezed.contains("list_semantics: Some(crate::descriptor::ListSemantics::Unclassified)")
    );
    assert!(squeezed.contains("list_semantics: None"));
}
