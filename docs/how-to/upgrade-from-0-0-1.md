---
title: Upgrade from 0.0.1
description: The steps that make a program written for the published busbar-sf-types 0.0.1 compile and run with 0.0.2, with code before and after.
---

# Upgrade from 0.0.1

This page takes a program written for the published 0.0.1 to 0.0.2. The steps are in the order in which you meet them: the manifest, then the errors of the build, then what compiles and behaves differently. The [release notes](../../CHANGES-0.0.2.md) name every type, field and enum value that is gone.

## Before you start

- **Rust 1.94 or later.** 0.0.1 declared 1.91.
- **The licence changes.** 0.0.2 is `MIT OR Apache-2.0`; 0.0.1 declares `BSD-3-Clause`. See [licence](../../CHANGES-0.0.2.md#breaking-rust-version-dependencies-and-licence).
- **Check that your types still exist.** 320 types of 0.0.1 are [not generated](../../CHANGES-0.0.2.md#types-removed-by-their-module-in-001), among them those of the `copilot` and `slack` modules. One is `Picklist`: `sobjects::Picklist<V>` in 0.0.2 is a different type.

## 1. Change the dependency

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["settings", "objects", "permissions", "lwc"] }
```

Change these features if you enable them:

| You enable | Change it to |
|---|---|
| `full`, for the types | `all-types`. `full` now means every feature, `schemars` among them, and costs far more to build |
| `metadata-etl` | nothing: it enables `all-types`, `api-versions` and `scratch-org-requirements` |
| `settings`, for settings types that need an org feature | `scratch-org-settings`, which enables every settings type. `org-shape` enables it |
| `codecoverage`, `components`, `conditions`, `copilot`, `decisions`, `discovery`, `explainability`, `lifesciences`, `loyalty`, `navigation`, `policies`, `relatedrecords`, `reputation`, `slack`, `standard`, `telemetry` or `workspace` | the feature of the module that holds your type now, from [the path table](../../CHANGES-0.0.2.md#types-whose-module-path-changed-1387) |

A type can also be behind another feature although 0.0.2 still has the feature you enable. With `experience`, this import compiles against 0.0.1:

```rust
use busbar_sf_types::CommunityRoles;
```

Against 0.0.2 it is an unresolved import (error E0432) until you enable `communities`:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["experience", "communities"] }
```

For each unresolved import, find the type in [the path table](../../CHANGES-0.0.2.md#types-whose-module-path-changed-1387) and enable what its "Also enable" column names. A type that is not in the table has not moved: check [the types removed](../../CHANGES-0.0.2.md#types-removed-by-their-module-in-001).

## 2. Import types from the crate root

The glob re-exports of the modules are gone, and many types are in another module than before. The crate root has each type whose feature is enabled, whichever module holds it.

<!-- snippet: ignore -->
```rust
// 0.0.1
use busbar_sf_types::metadata::{CustomObject, LightningComponentBundle, PermissionSetTabSetting};
use busbar_sf_types::settings::ApexSettings;
use busbar_sf_types::{FilterOperation, PermissionSet};
```

```rust
// 0.0.2
use busbar_sf_types::{
    ApexSettings, CustomObject, DeploymentStatus, FilterOperation, LightningComponentBundle,
    PermissionSet, PermissionSetTabSetting,
};
```

The same holds for `common::enums` and `uncategorized`, which are removed. So are the category modules at the crate root and the modules of `prelude`: `busbar_sf_types::flows::Flow` and `prelude::enums::FilterOperation` become `busbar_sf_types::Flow` and `busbar_sf_types::FilterOperation`. The traits stay in `busbar_sf_types::traits`.

## 3. Rename the enum variants

Every variant is in upper camel case. The text read and written is unchanged.

<!-- snippet: ignore -->
```rust
// 0.0.1
let operation = FilterOperation::notEqual;
```

<!-- snippet-setup
use busbar_sf_types::FilterOperation;
-->
```rust
// 0.0.2
let operation = FilterOperation::NotEqual;
```

An enum can also have lost values, because Salesforce's declarations changed: see [values removed](../../CHANGES-0.0.2.md#enum-values-removed).

An enum can also have gained values: 107 did. A `match` with no wildcard arm on one of them reports the missing arms; add them or a wildcard. The numbers of the variants moved too, so replace a cast with `as` by `as_str()`, which gives the declared text.

## 4. Fix the field values

0.0.1 had no `Option` field. A field that the declarations give as optional is now an `Option`, a number has its own type, and a field that was `serde_json::Value` has the type it refers to.

<!-- snippet: ignore -->
```rust
// 0.0.1
let apex = ApexSettings {
    enable_compile_on_deploy: true,
    default_queueable_delay: 5.0,
    ..Default::default()
};
let object = CustomObject {
    label: "Invoice".to_string(),
    deployment_status: serde_json::json!("Deployed"),
    ..Default::default()
};
let bundle = LightningComponentBundle {
    api_version: 66.0,
    ..Default::default()
};
```

<!-- snippet-setup
use busbar_sf_types::{ApexSettings, CustomObject, DeploymentStatus, LightningComponentBundle};
-->
```rust
// 0.0.2
let apex = ApexSettings {
    enable_compile_on_deploy: Some(true),
    default_queueable_delay: Some(5),
    ..Default::default()
};
let object = CustomObject {
    label: Some("Invoice".to_string()),
    deployment_status: Some(DeploymentStatus::Deployed),
    ..Default::default()
};
let bundle = LightningComponentBundle {
    api_version: Some("66.0".parse().expect("a decimal")),
    ..Default::default()
};
```

Where the program reads a field, "not set" is `None` and no longer an empty string, `false` or `0.0`.

<!-- snippet: ignore -->
```rust
// 0.0.1
if !object.label.is_empty() && object.deployment_status == serde_json::json!("Deployed") {
    println!("{}", object.label);
}
```

<!-- snippet-setup
use busbar_sf_types::{CustomObject, DeploymentStatus};
let object = CustomObject::default();
-->
```rust
// 0.0.2
let labelled = object.label.as_deref().is_some_and(|label| !label.is_empty());
if labelled && object.deployment_status == Some(DeploymentStatus::Deployed) {
    println!("{:?}", object.label);
}
```

Not every string became an `Option`: a field the declarations require, such as `PermissionSet::label`, is still a `String`. See [field types](../../CHANGES-0.0.2.md#breaking-field-types).

## 5. Fix the uses of the traits

`SettingsType` and `JsonSerializable` no longer imply `MetadataType`, so add it to the bound. `full_name()` is removed; `api_name()` returns the component's `fullName`.

<!-- snippet: ignore -->
```rust
// 0.0.1
fn type_name<T: SettingsType>() -> &'static str {
    T::METADATA_TYPE_NAME
}

fn root<T: JsonSerializable>() -> &'static str {
    T::XML_ROOT_ELEMENT
}

fn manifest_name<T: MetadataType>(value: &T) -> Option<String> {
    value.full_name()
}
```

<!-- snippet-setup
use busbar_sf_types::traits::{JsonSerializable, MetadataType, SettingsType};
-->
```rust
// 0.0.2
fn type_name<T: MetadataType + SettingsType>() -> &'static str {
    T::METADATA_TYPE_NAME
}

fn root<T: MetadataType + JsonSerializable>() -> &'static str {
    T::XML_ROOT_ELEMENT
}

fn manifest_name<T: MetadataType>(value: &T) -> Option<String> {
    value.api_name().map(str::to_owned)
}
```

`XmlError` holds its source error in place of a message, and a `match` on it needs a wildcard arm.

<!-- snippet: ignore -->
```rust
// 0.0.1
fn explain(error: XmlError) -> String {
    match error {
        XmlError::Serialize(message) => message,
        XmlError::Deserialize(message) => message,
    }
}
```

<!-- snippet-setup
use busbar_sf_types::traits::XmlError;
-->
```rust
// 0.0.2
fn explain(error: XmlError) -> String {
    match error {
        XmlError::Serialize(source) => source.to_string(),
        XmlError::Deserialize(source) => source.to_string(),
        other => other.to_string(),
    }
}
```

Also:

- `IS_FOLDER_TYPE`, `SUPPORTS_WILDCARD` and `folder_path()` are removed.
- 837 types that are still generated no longer implement `MetadataType`, because they are not documents of their own. See [the list](../../CHANGES-0.0.2.md#metadatatype-lost-type-still-generated-837).
- 52 types no longer implement `SettingsType`. See [settings types](../../CHANGES-0.0.2.md#breaking-settings-types).

## 6. Send only what the types declare

This compiles and behaves differently. 0.0.1 dropped a JSON key that no field declares, and read an absent enum as its first value. 0.0.2 refuses both, so that a read that succeeds has lost nothing. There is no lenient mode.

<!-- snippet: ignore -->
```rust
// 0.0.1: both succeed
let set: PermissionSet = serde_json::from_str(r#"{"label":"Sales","somethingElse":1}"#)?;
let tab: PermissionSetTabSetting = serde_json::from_str(r#"{"tab":"Invoice__c"}"#)?;
```

<!-- snippet-setup fallible
use busbar_sf_types::{PermissionSet, PermissionSetTabSetting};
-->
```rust
// 0.0.2: remove the undeclared key, and state the required value
let set: PermissionSet = serde_json::from_str(r#"{"label":"Sales"}"#)?;
let tab: PermissionSetTabSetting =
    serde_json::from_str(r#"{"tab":"Invoice__c","visibility":"Visible"}"#)?;
```

## 7. Convert JSON that 0.0.1 wrote

0.0.1 wrote every field of a value, set or not. 0.0.2 does not read that JSON as it is: an integer field refuses `5.0`, and a field that has since been removed is an unknown field.

If the program can build the values again from its own data, do that. To read stored JSON, first remove what 0.0.1 wrote for a field nobody set, and write whole numbers as integers:

```rust
use serde_json::Value;

/// Removes from JSON that 0.0.1 wrote the values it wrote for a field nobody set, and writes
/// a whole number as an integer.
fn without_unset(value: Value) -> Option<Value> {
    match value {
        Value::Null | Value::Bool(false) => None,
        Value::String(text) if text.is_empty() => None,
        Value::Number(number) => match number.as_f64() {
            Some(0.0) => None,
            Some(n) if number.is_f64() && n.fract() == 0.0 => Some(Value::from(n as i64)),
            _ => Some(Value::Number(number)),
        },
        Value::Array(items) => {
            let items: Vec<Value> = items.into_iter().filter_map(without_unset).collect();
            (!items.is_empty()).then_some(Value::Array(items))
        }
        Value::Object(map) => {
            let map: serde_json::Map<String, Value> = map
                .into_iter()
                .filter_map(|(key, value)| Some((key, without_unset(value)?)))
                .collect();
            (!map.is_empty()).then_some(Value::Object(map))
        }
        other => Some(other),
    }
}
```

With `text` holding the stored JSON:

<!-- snippet-setup fallible
use busbar_sf_types::ApexSettings;
use serde_json::Value;
let text = r#"{"enableCompileOnDeploy":true}"#.to_string();
fn without_unset(value: Value) -> Option<Value> { Some(value) }
-->
```rust
let stored: Value = serde_json::from_str(&text)?;
let apex: ApexSettings = serde_json::from_value(without_unset(stored).unwrap_or_default())?;
```

Check the result before you use it:

- A `false` or `0` that you set on purpose is removed too, because 0.0.1 wrote it the same way. Set it again.
- A field that is now a `Decimal`, such as `LightningComponentBundle::api_version`, is read from a string. Change its number to a string.
- An enum that nobody set can hold the first value of the enum, which the function keeps.
- A field that has been removed and that you had set is still refused. The [list of removed fields](../../CHANGES-0.0.2.md#fields-removed) names each.

A value that 0.0.2 writes leaves out each `None`, so the `apex` of step 4 is written as `{"defaultQueueableDelay":5,"enableCompileOnDeploy":true}`. A scratch org definition no longer states `false` for every setting that the program did not set.

## 8. Read and write XML, if you want to

0.0.1 had no XML implementation. In 0.0.2 every `MetadataType` reads and writes Metadata API XML.

<!-- snippet-setup fallible
-->
```rust
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::PermissionSet;

let mut set = PermissionSet::from_metadata_xml(
    r#"<PermissionSet xmlns="http://soap.sforce.com/2006/04/metadata">
    <label>Sales</label>
</PermissionSet>"#,
)?;
set.description = Some("The sales team".to_string());
println!("{}", set.to_metadata_xml()?);
```

The read is strict: an element or attribute the type does not declare is refused and named. Retrieve documents at a supported API version, 66.0 to 68.0, which an org of a newer version still serves. To keep a document's formatting and comments, change it through [`Document`](read-and-write-a-document.md) instead.
