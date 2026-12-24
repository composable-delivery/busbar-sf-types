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

```rust
use busbar_sf_types::registry::{self, Adapter};

let class = registry::type_named("ApexClass").expect("the registry lists ApexClass");
assert_eq!(class.directory_name(), "classes");
assert_eq!(class.suffix(), Some("cls"));
assert_eq!(class.adapter(), Adapter::MatchingContentFile);
```

## Find a type from a file suffix, and its parent

```rust
use busbar_sf_types::registry;

let field = registry::type_with_suffix("field").expect("field is the suffix of CustomField");
let parent = registry::parent_of(field).expect("CustomField has a parent");
assert_eq!(parent.name(), "CustomObject");
```

## Find the child components inside a parent's document

`child_components` returns the child components that the XML document of a parent holds, such as the fields of a custom object:

```rust
use busbar_sf_types::registry::{self, child_components};

fn main() -> Result<(), busbar_sf_types::traits::XmlError> {
    let object = registry::type_named("CustomObject").expect("the registry lists CustomObject");
    let xml = r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
    <fields><fullName>Status__c</fullName></fields>
    <listViews><fullName>All</fullName></listViews>
</CustomObject>"#;

    let children = child_components(object, xml)?;
    let found: Vec<(&str, &str)> = children
        .iter()
        .map(|child| (child.metadata_type().name(), child.name()))
        .collect();
    assert_eq!(found, [("CustomField", "Status__c"), ("ListView", "All")]);
    Ok(())
}
```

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

A `RegisteredType` states `name()`, `directory_name()`, `suffix()`, `in_folder()`, `folder_type()`, `children()` and the strategies `adapter()`, `transformer()`, `decomposition()` and `recomposition()`. `descriptor()` returns the descriptor of the generated type of the same name, when that type's feature is enabled.

## What the module does not do

The strategies are names. The module does not resolve the files of a project or convert between source format and metadata format.

The registry has one type, `Settings`, for every org settings type. `registry::type_of` gives that type for `SecuritySettings`, whose component is the file `settings/Security.settings`, and `Settings` has no descriptor.

`registry::SOURCE_COMMIT` is the commit of source-deploy-retrieve the registry file was copied at.
