---
title: Modules
description: The public modules and traits of busbar-sf-types, what each holds and the Cargo feature that compiles it.
---

# Modules

The crate is `busbar-sf-types`, imported as `busbar_sf_types`. This page is a map of it. The signatures, the fields and the documentation of each item are in the [generated API documentation](https://docs.rs/busbar-sf-types) on docs.rs.

`busbar_sf_types::API_VERSION` is the Salesforce API version of the types, `"68.0"`.

## Modules

| Module | Holds | Compiled with |
|---|---|---|
| `metadata` | The types of the Metadata API, one module for each category, such as `metadata::apex` | the feature named for the category, such as `apex` |
| `settings` | Org settings types, and the `settings` object of a scratch org definition | `settings`, `scratch-org-settings` |
| `packaging` | Tooling API records and requests of packaging | `packaging` |
| `cross_category` | One module for each type whose contents span categories | the features of the categories it spans |
| `common` | The types that two or more categories use | `common`, a default feature that every category feature enables |
| `traits` | The traits the generated types implement: reading and writing XML and JSON | always |
| `component` | A component's name, root element and `api_name()` (`MetadataType`, `WithContent`); see `registry` for directory and suffix | always |
| `document` | `Document`, a metadata document held as a lossless tree, and the limits a text is read under | always |
| `dyn_component` | Parsing, checking and updating a document as the type a string names | `dyn-component` |
| `descriptor` | The name, kind, module, feature and fields of each generated type as static data, the `catalog` of all of them, the checks of a document against a type, and `settings_types`, every generated settings type as a `SettingsListing` whatever features are enabled, with `settings_type` to find one by name | always; the API versions of a type, field or enum value with `api-versions`; the scratch org requirements of a component with `scratch-org-requirements`; the input that declared a type, field or enum value with `declaration-sources`; the page that documents a type with `documentation-links`; `OrgSupport`, the types an org declares, with `metadata_api` and `registry` |
| `registry` | The metadata types of Salesforce's source-deploy-retrieve registry: names, directories, suffixes, child types | `registry` |
| `canonical` | The canonical form of a document read against its type, its BLAKE3 digests, and the comparison of two documents by them | `canonical` |
| `sobjects` | Typed records of standard objects, and the facts of each field | the vocabulary always; each object with its `sobject-…` feature |
| `values` | Checked values, such as a user name or an org's origin | some always, the rest with `text-pattern` or `origin` |
| `text` | The types of a string field whose text is the name of an object, the path of a field or a formula | always |
| `record_id` | Record IDs and key prefixes | always |
| `temporal_value`, `xsi_value`, `declared_enum` | The types of fields that hold a date or time, a value with an `xsi:type`, and the trait of every generated enum | `xsi_value` with the features of the types that hold one |
| `schema_registry` | The JSON Schema of each enabled type, by name | `schemars` |
| `prelude` | The traits and every enabled generated type, for a glob import | always |

## How-to guides by module

| Module | Guide |
|---|---|
| `metadata`, `traits` | [Read and write a metadata document](../how-to/read-and-write-a-document.md), [Choose Cargo features](../how-to/choose-features.md) |
| `document` | [Change a document and keep the rest as written](../how-to/change-a-document.md) |
| `dyn_component` | [Parse a document by the name of its type](../how-to/parse-by-type-name.md) |
| `descriptor` | [Check what an org does not declare](../how-to/check-what-an-org-declares.md), [Find the scratch org features your metadata needs](../how-to/find-scratch-org-requirements.md), [Check a document as an API version](../how-to/check-as-an-api-version.md), [Link a metadata type to its documentation page](../how-to/link-a-type-to-its-documentation.md), [Find which input declared a type, field or enum value](../how-to/find-which-input-declared-a-field.md) |
| `registry` | [Look up a metadata type](../how-to/look-up-a-metadata-type.md), [Link a metadata type to its documentation page](../how-to/link-a-type-to-its-documentation.md) |
| `canonical` | [Compare two copies of a component](../how-to/compare-two-copies-of-a-component.md) |
| `schema_registry` | [Check JSON against the schema of a metadata type](../how-to/check-json-against-a-schema.md) |
| `sobjects`, `record_id`, `values` | [Read query results into typed records](../how-to/read-query-results-into-records.md) |

A setter of the `builders` feature is a method of the type it sets; [Build a component in Rust](../how-to/build-a-component.md) shows them.

## The crate root

Every generated type whose Rust name no other generated type has is exported at the crate root, behind the feature of its module: `busbar_sf_types::ApexClass` and `busbar_sf_types::metadata::apex::ApexClass` are one type. A type that shares its name with a type of another module is named by its module path only.

`busbar_sf_types::Decimal` is the re-export of `rust_decimal::Decimal`, the type of a field the Metadata API schema gives as `xsd:double`.

## Traits

| Trait | Module | Implemented by | Gives |
|---|---|---|---|
| `MetadataType` | `component`, re-exported by `traits` | every document type | `METADATA_TYPE_NAME`, `XML_ROOT_ELEMENT`, `XSI_NAMESPACES`, `api_name()` |
| `WithContent` | `component` | a component whose body is a file, such as `ApexClass` | the `content` of the component |
| `XmlSerializable` | `traits` | every `MetadataType` | `from_metadata_xml`, `to_metadata_xml` |
| `PackageComponent` | `traits` | every `MetadataType` | `package_member()`, the member of a `package.xml` |
| `JsonSerializable` | `traits` | the settings types and the Tooling API records of `packaging` | `to_scratch_def_json`, `from_scratch_def_json` |
| `SettingsType` | `traits` | the settings types | `SCRATCH_DEF_KEY`, `MEMBER_NAME` |
| `ToolingType` | `traits` | the Tooling API records of `packaging` | `TOOLING_TYPE_NAME` |
| `Described` | `descriptor` | every type generated from the declarations | `DESCRIPTOR`, the type's `TypeDescriptor` |
| `DeclaredEnum` | `declared_enum` | every generated enum | `DECLARED`, `declared(&str)`, `as_str()` |

[Documents, components and nested types](../explanation/documents-and-components.md) says which types implement `MetadataType`.

## Kinds of generated type

`descriptor::TypeKind` is the kind of a generated type:

| Kind | Is |
|---|---|
| `MetadataComponent` | a Metadata API component, deployed and retrieved on its own and named by its `fullName`, such as `ApexClass` |
| `Settings` | a component that holds one area of org settings, such as `SecuritySettings`: its name ends in `Settings` and an org deploys it as a member of the registry type `Settings` |
| `MetadataBase` | an abstract base that other metadata types extend, such as `Metadata` or `MetadataWithContent` |
| `NestedValue` | a struct that appears only inside other types, such as `FlowStart` inside `Flow` |
| `Enum` | an enum generated from a union of string literals, such as `FieldType` |
| `ToolingRecord` | a JSON record of a Tooling API object or a packaging request, such as `Package2` |
| `Index` | a lookup table over other types, such as `ApiSchemaTypes`, that no Salesforce API sends or receives |

## Terms

- **The declarations** are the TypeScript declarations of `@salesforce/types` and `@salesforce/packaging` that the metadata types are generated from.
- **The registry** is `metadataRegistry.json` of Salesforce's [source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve) library, which states the directory, suffix and file layout of each metadata type in a project.
- **A document type** is a generated type that is the root of a metadata file: a metadata component, a settings type, or a child type that source format writes as a file of its own, such as `CustomField`.
