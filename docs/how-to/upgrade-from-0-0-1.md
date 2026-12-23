---
title: Upgrade from 0.0.1
description: The changes a program written for busbar-sf-types 0.0.1 needs to compile and run with 0.0.2, with links to the release notes.
---

# Upgrade from 0.0.1

Most programs written for 0.0.1 need changes. This page lists what to change, in the order a build reports it. Each item links to the section of the [release notes](../../CHANGES-0.0.2.md) that has the details.

## 1. Change the dependency

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects"] }
```

Seventeen features are removed with their modules, `settings` enables fewer types, and `ScratchOrgSettings` is behind `scratch-org-settings`. See [Cargo features](../../CHANGES-0.0.2.md#breaking-cargo-features).

## 2. Fix the import paths

The glob re-exports are removed: `busbar_sf_types::metadata::ApexClass` does not exist. Name a type at the crate root (`busbar_sf_types::ApexClass`) or by its full module path (`busbar_sf_types::metadata::apex::ApexClass`). The crate-root path does not depend on the module that holds the type. See [import paths](../../CHANGES-0.0.2.md#breaking-import-paths).

## 3. Fix the field types

- A field that was `serde_json::Value` because its type was declared in another module has that type.
- A number is `i32`, `i64`, `Decimal` or `f64`, where it was `f64`.
- A date is a `TemporalValue`.
- A struct holds the fields of the types it extends, such as `full_name` and `content` on `ApexClass`. A struct literal that lists every field needs them, or `..Default::default()`.

See [field types](../../CHANGES-0.0.2.md#breaking-field-types).

## 4. Rename the enum variants

Every variant is in upper camel case: `FilterOperation::notEqual` is `FilterOperation::NotEqual`. The text read and written is unchanged. See [enums](../../CHANGES-0.0.2.md#breaking-enums).

## 5. Fix the uses of the traits

- `MetadataType` is implemented by components only. A nested type, such as `FlowStart`, is read and written as part of its component.
- `IS_FOLDER_TYPE`, `SUPPORTS_WILDCARD`, `folder_path`, `full_name` and the trait `ToApiName` are removed.
- `XmlError` holds a boxed source error and is `#[non_exhaustive]`: a `match` on it needs a wildcard arm.

See [traits and errors](../../CHANGES-0.0.2.md#breaking-traits-and-errors).

## 6. Check what the program reads

These compile and behave differently:

- `from_metadata_xml` refuses a root element of another name, an element or an enum value the type does not declare, `xsi:nil` on an element whose field needs a value, content after the root, and a text beyond the default limits. See [reading](../../CHANGES-0.0.2.md#breaking-from_metadata_xml-checks-the-document).
- A document or JSON value that omits a required element whose type is an enum is refused with `missing field`. See [required fields](../../CHANGES-0.0.2.md#breaking-required-and-optional-fields).
- A JSON key that no field of the struct declares is refused with serde's unknown-field error, and an XML attribute the type does not declare, other than a namespace declaration or an `xsi` attribute, is refused with `XmlError::Undeclared`. 0.0.1 dropped both.
- A `Decimal` field is written to JSON as a string and read from a string.

## 7. Settings and packaging records

- Forty-seven types that implemented `SettingsType` do not. See [settings types](../../CHANGES-0.0.2.md#breaking-settings-types).
- `PackageInstallRequest` and `SubscriberPackageVersion` have every field as an `Option` of a typed value, and `PackageInstallRequest` cannot be serialized. See [packaging records](../../CHANGES-0.0.2.md#breaking-packageinstallrequest-and-subscriberpackageversion).
- `schema_registry::all_schema_types` is removed. See [smaller changes](../../CHANGES-0.0.2.md#breaking-smaller-changes).
