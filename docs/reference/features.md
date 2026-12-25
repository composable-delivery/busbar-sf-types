---
title: Cargo features
description: Every kind of Cargo feature of busbar-sf-types, what each enables, the bundles, and the features docs.rs builds with.
---

# Cargo features

The default feature is `common`. Nothing else is enabled by default.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects", "dyn-component"] }
```

Minimum supported Rust version: 1.94.

## Features

| Feature | Enables |
|---|---|
| `common` | The module `common`: the types that two or more categories use. Every category feature enables it |
| one for each category, such as `apex`, `objects`, `flows`, `permissions` | The module of that category under `metadata`, and the features of the categories its types refer to |
| `settings` | `settings::org_settings`: the org settings types an org with no added feature supports |
| `scratch-org-settings` | Every settings type, and `settings::scratch_def::ScratchOrgSettings`, the typed `settings` object of a scratch org definition |
| `packaging` | `packaging::packages`: the Tooling API records and requests of packaging |
| `metadata_api` | The Metadata API's own result types, in `metadata::metadata_api`; with `registry`, also `descriptor::OrgSupport` and `descriptor::Support` |
| `api_schema_types` | `cross_category::api_schema_types::ApiSchemaTypes`, the index type of the `@salesforce/types` declarations, and the categories it refers to |
| `all-types` | Every generated metadata, settings and packaging type category, `metadata_api` and `api_schema_types` among them. No capability feature |
| `all-sobjects` | The ten `sobject-…` record features |
| `full` | Every feature of the crate |
| `dyn-component` | The module `dyn_component`: parsing, checking and updating a document as the type a string names |
| `registry` | The module `registry`: the metadata type registry |
| `api-versions` | The API versions in which an org is known to declare a type, a field or an enum value, the constant `SUPPORTED_API_VERSIONS`, and the checks of a document as the API version its package states |
| `declaration-sources` | The input of the generator that declared a type, a field or an enum value, and each input that revised a field, with the name and version of each npm package |
| `documentation-links` | The URL of the page of the Metadata API Developer Guide that documents a metadata type, and the title of the guide |
| `canonical` | The canonical form of a metadata document read against its type, and the BLAKE3 digests of it that two copies of one component share whatever their formatting |
| `scratch-org-requirements` | The scratch org features and settings that Salesforce's Metadata Coverage Report names for a Metadata API component, and the types an org with no added feature supports: `TypeDescriptor::scratch_org_requirement` and `descriptor::ScratchOrgRequirements` |
| `builders` | A `with_<field>` setter for each field of every generated struct except the records of `sobjects`. `new` takes the required fields other than `bool`, in declaration order, and exists for a struct with at most seven of them; a required `bool` starts `false`. A setter of a list or map takes an iterator and adds to it; a string is `impl Into<String>`; a boxed field takes the unboxed type |
| `schemars` | `schemars::JsonSchema` on the generated types, but not on the two records that hold a secret, `PackageInstallRequest` and `ScratchOrgInfo`, and the module `schema_registry`, whose `schema_for_type` returns the schema of an enabled metadata, settings or packaging type that a string names. It has none for a record that only `sobjects` declares, whose schema `schemars::schema_for!` derives, and a name such as `ApexClass` gives the metadata type's schema, not the record's. Nor has it one for a `…WithoutSecrets` type |
| `text-pattern` | The checked values `values::Username`, `values::OrgName` and `values::TextPattern` |
| `origin` | The checked value `values::Origin`, and `text-pattern` |
| `sobject-…` | The typed record of one standard object in `sobjects` |

`descriptor::catalog().features()` returns the features the generator writes, which are the categories, `all-types`, `api-versions`, `declaration-sources`, `documentation-links` and `scratch-org-requirements`, each with the features it enables. It does not list the hand-written ones, such as `full` or `registry`. Each `TypeDescriptor` names the feature of its type.

## How-to guides by feature

| Feature | Guide |
|---|---|
| a category feature, `all-types` | [Choose Cargo features](../how-to/choose-features.md) |
| none: typed reads and writes | [Read and write a metadata document](../how-to/read-and-write-a-document.md) |
| none: `Document` | [Change a document and keep the rest as written](../how-to/change-a-document.md) |
| `dyn-component` | [Parse a document by the name of its type](../how-to/parse-by-type-name.md) |
| `registry` | [Look up a metadata type](../how-to/look-up-a-metadata-type.md) |
| `documentation-links` | [Link a metadata type to its documentation page](../how-to/link-a-type-to-its-documentation.md) |
| `declaration-sources` | [Find which input declared a type, field or enum value](../how-to/find-which-input-declared-a-field.md) |
| `metadata_api` with `registry` | [Check what an org does not declare](../how-to/check-what-an-org-declares.md) |
| `scratch-org-requirements` | [Find the scratch org features your metadata needs](../how-to/find-scratch-org-requirements.md) |
| `api-versions` | [Check a document as an API version](../how-to/check-as-an-api-version.md) |
| `canonical` | [Compare two copies of a component](../how-to/compare-two-copies-of-a-component.md) |
| `builders` | [Build a component in Rust](../how-to/build-a-component.md) |
| `schemars` | [Check JSON against the schema of a metadata type](../how-to/check-json-against-a-schema.md) |
| `sobject-…`, `all-sobjects` | [Read query results into typed records](../how-to/read-query-results-into-records.md) |

## Feature groups

- `all-types`: every generated metadata, settings and packaging type category. It enables no capability feature.
- `all-sobjects`: the ten `sobject-…` record features.
- `full`: every feature of the crate: `all-types`, `all-sobjects`, every capability feature (`api-versions`, `builders`, `canonical`, `declaration-sources`, `documentation-links`, `dyn-component`, `origin`, `registry`, `schemars`, `scratch-org-requirements`, `text-pattern`) and every use-case bundle.

Most programs that need every type want `all-types` plus the capabilities they use. `full` is the most expensive build, mostly because of `schemars`. In one measurement of `cargo check` of the library (dev profile, dependencies partly built, a 12-core Mac with 64 GB of memory), `full` took 93 s and 7.9 GB of peak memory, and `all-types` took 45 s and 3.9 GB.

## Standard object features

| Feature | Object | API |
|---|---|---|
| `sobject-active-scratch-org` | `ActiveScratchOrg` | REST |
| `sobject-apex-class` | `ApexClass` | Tooling |
| `sobject-apex-trigger` | `ApexTrigger` | Tooling |
| `sobject-organization` | `Organization` | REST |
| `sobject-package-install-request` | `PackageInstallRequest` | Tooling |
| `sobject-permission-set` | `PermissionSet` | REST |
| `sobject-permission-set-assignment` | `PermissionSetAssignment` | REST |
| `sobject-scratch-org-info` | `ScratchOrgInfo` | REST |
| `sobject-subscriber-package-version` | `SubscriberPackageVersion` | Tooling |
| `sobject-user` | `User` | REST |

## Bundles

A bundle enables a set of other features for one kind of work.

| Bundle | Enables |
|---|---|
| `org-shape` | `scratch-org-settings` |
| `deployments` | `common`, `objects`, `layouts`, `permissions`, `apex`, `flows`, `automation` |
| `metadata-etl` | `all-types`, `api-versions`, `scratch-org-requirements` |
| `package-dev` | `packaging`, `objects`, `permissions`, `apex` |
| `experience-dev` | `experience`, `objects`, `layouts`, `permissions` |
| `data-operations` | `datacloud`, `batch`, `analytics` |
| `service-operations` | `servicecloud`, `servicecatalog`, `messaging`, `quickactions` |
| `ai-dev` | `ai`, `bots`, `cganalytics` |
| `industry-dev` | `industries`, `servicecloud`, `commerce`, `industriesunifiedinventory` |
| `sales-operations` | `forecasting`, `cpq`, `stages`, `nba` |
| `content-management` | `documents`, `managedcontent`, `feed` |

## The features docs.rs builds with

The documentation on docs.rs is built with `all-types`, `all-sobjects`, `api-versions`, `builders`, `canonical`, `declaration-sources`, `documentation-links`, `dyn-component`, `origin`, `registry`, `scratch-org-requirements` and `text-pattern`. It is built without `schemars`; [Why docs.rs is built without schemars](../explanation/docs-rs-without-schemars.md) gives the reason.

## Optional dependencies

| Dependency | Compiled with |
|---|---|
| `schemars` | `schemars` |
| `regex` | `text-pattern` |
| `url`, `http` | `origin` |
| `blake3` | `canonical` |
| `secrecy` | `packaging`, `sobject-scratch-org-info` |
