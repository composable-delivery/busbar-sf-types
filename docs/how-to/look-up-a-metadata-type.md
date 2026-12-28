---
title: Look up a metadata type
description: Find the directory, file suffix, parent and child types of a metadata type with the registry module.
---

# Look up a metadata type

With the `registry` feature, the module `registry` holds the metadata types of Salesforce's [source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve) registry: the name, directory, file suffix and child types of each type. Use it to work out what a file in a project is, or where a component belongs.

## Enable the feature

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["registry"] }
```

The registry needs no category feature. It is a table, and it lists every type whether or not the Rust type of that name is compiled.

## Find a type and its directory and suffix

<!-- example: crates/sf-types/examples/registry.rs#type-by-name -->
```rust
use busbar_sf_types::registry::{self, Adapter};

let class = registry::type_named("ApexClass").expect("the registry lists ApexClass");
assert_eq!(class.directory_name(), "classes");
assert_eq!(class.suffix(), Some("cls"));
assert_eq!(class.adapter(), Adapter::MatchingContentFile);
```

## Find a type from a file suffix, and its parent

<!-- example: crates/sf-types/examples/registry.rs#type-by-suffix -->
```rust
use busbar_sf_types::registry;

let field = registry::type_with_suffix("field").expect("field is the suffix of CustomField");
let parent = registry::parent_of(field).expect("CustomField has a parent");
assert_eq!(parent.name(), "CustomObject");
```

Several types may share a suffix, and `type_with_suffix` returns one of them. When you know the directory of a file, start from it.

## Classify the files of a project

The module has no function that takes a path. This one combines `types_in`, `type_with_suffix`, `parent_of`, `folder` and `strict_directory`. Its rules are the example's own, for paths relative to the directory that holds `classes` and `objects`; they are not the resolution rules of source-deploy-retrieve.

<!-- example: crates/sf-types/examples/registry.rs#classify -->
```rust
/// Returns the type of the component a file belongs to. `path` is relative to the directory
/// that holds `classes`, `objects` and the rest, with `/` between its parts.
fn classify(path: &str) -> Option<&'static busbar_sf_types::registry::RegisteredType> {
    use busbar_sf_types::registry;

    let (directory, rest) = path.split_once('/')?;
    let file = rest.rsplit('/').next()?;
    let name = file.strip_suffix("-meta.xml").unwrap_or(file);
    let suffix = name.rsplit_once('.').map(|(_, suffix)| suffix);

    if let Some(suffix) = suffix {
        // A type of this directory with this suffix: `classes/A.cls`.
        if let Some(found) = registry::types_in(directory).find(|t| t.suffix() == Some(suffix)) {
            return Some(found);
        }
        // A child in its own file: `objects/A__c/fields/B__c.field-meta.xml`.
        if let Some(child) = registry::type_with_suffix(suffix) {
            if registry::parent_of(child).is_some_and(|p| p.directory_name() == directory) {
                return Some(child);
            }
        }
    } else if file.ends_with("-meta.xml") {
        // The document of a folder: `reports/Sales-meta.xml`.
        if let Some(folder) = registry::types_in(directory).find_map(|t| t.folder()) {
            return Some(folder);
        }
    }
    // A bundle, or a directory whose files have any suffix: `lwc/card/card.js`.
    registry::strict_directory(directory).or_else(|| {
        let mut types = registry::types_in(directory);
        types.next().filter(|_| types.next().is_none())
    })
}
```

[`examples/registry.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/registry.rs) runs it over the files of a retrieve from one org at API 68.0.

## Find the child components inside a parent's document

`child_components` returns the child components that the XML document of a parent holds, such as the fields of a custom object:

<!-- example: crates/sf-types/examples/registry.rs#inline-children -->
```rust
use busbar_sf_types::registry::{self, child_components};

let object = registry::type_named("CustomObject").expect("the registry lists CustomObject");
let xml = r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
    <fields><fullName>Status__c</fullName></fields>
    <listViews><fullName>All</fullName></listViews>
</CustomObject>"#;

let children = child_components(object, xml).expect("a well-formed document");
let found: Vec<(&str, &str)> = children
    .iter()
    .map(|child| (child.metadata_type().name(), child.name()))
    .collect();
assert_eq!(found, [("CustomField", "Status__c"), ("ListView", "All")]);
```

It refuses a document longer than 32 MiB, one with a document type declaration, one nested deeper than 128 elements, and one with more than 100,000 children, with an `XmlError`.

## The lookups

| Lookup | Function |
|---|---|
| by name | `type_named` |
| by id | `type_with_id` |
| by file suffix or legacy suffix | `type_with_suffix` |
| by directory | `types_in` |
| by required directory | `strict_directory` |
| child to parent | `parent_of` |
| by generated type | `type_of(&TypeDescriptor)` |
| every top-level type | `types` |
| the child types of a type | `RegisteredType::children` |

`types` returns the top-level types only. A child type such as `CustomField` comes from its parent's `children()`; `type_named`, `type_with_suffix` and `type_with_id` find child types too.

A `RegisteredType` states `name()`, `directory_name()`, `suffix()`, `in_folder()`, `folder_type()`, `children()` and the strategies `adapter()`, `transformer()`, `decomposition()`, `recomposition()` and `transport()`. `exclude_from_manifest()` says that a manifest leaves the component out, and `enrichment()` what an enrichment type is attached to. `descriptor()` returns the descriptor of the generated type of the same name, when that type's feature is enabled.

## What the module does not do

The strategies are names. The module does not resolve the files of a project or convert between source format and metadata format.

The registry has one type, `Settings`, for every org settings type. `registry::type_of` gives that type for `SecuritySettings`, whose component is the file `settings/Security.settings`, and `Settings` has no descriptor.

`registry::SOURCE_COMMIT` is the commit of source-deploy-retrieve the registry file was copied at.
