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
| `full` | Every category, `settings`, `scratch-org-settings`, `packaging`, `api-versions` and `scratch-org-requirements` |
| `dyn-component` | The module `dyn_component`: parsing, checking and updating a document as the type a string names |
| `registry` | The module `registry`: the metadata type registry |
| `api-versions` | The API versions in which an org is known to declare a type, a field or an enum value, the constant `SUPPORTED_API_VERSIONS`, and the checks of a document as the API version its package states |
| `declaration-sources` | The input of the generator that declared a type, a field or an enum value, and each input that revised a field, with the name and version of each npm package |
| `documentation-links` | The URL of the page of the Metadata API Developer Guide that documents a metadata type, and the title of the guide |
| `canonical` | The canonical form of a metadata document read against its type, and the BLAKE3 digests of it that two copies of one component share whatever their formatting |
| `builders` | A `with_<field>` setter for each field of every generated struct except the records of `sobjects`. `new` takes the required fields other than `bool`, in declaration order, and exists for a struct with at most seven of them; a required `bool` starts `false`. A setter of a list or map takes an iterator and adds to it; a string is `impl Into<String>`; a boxed field takes the unboxed type |
| `schemars` | `schemars::JsonSchema` on every generated type, and the module `schema_registry`, whose `schema_for_type` returns the schema of the enabled type a string names |
| `text-pattern` | The checked values `values::Username`, `values::OrgName` and `values::TextPattern` |
| `origin` | The checked value `values::Origin`, and `text-pattern` |
| `sobject-…` | The typed record of one standard object in `sobjects` |

`full` does not enable `dyn-component`, `registry`, `canonical`, `builders`, `declaration-sources`, `documentation-links`, `schemars`, `text-pattern`, `origin` or any `sobject-…` feature.

`descriptor::catalog().features()` returns every feature of the crate with the features it enables, and each `TypeDescriptor` names the feature of its type.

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
| `metadata-etl` | `full` |
| `package-dev` | `packaging`, `objects`, `permissions`, `apex` |
| `experience-dev` | `experience`, `objects`, `layouts`, `permissions` |
| `data-operations` | `datacloud`, `batch`, `analytics` |
| `service-operations` | `servicecloud`, `servicecatalog`, `messaging`, `quickactions` |
| `ai-dev` | `ai`, `bots`, `cganalytics` |
| `industry-dev` | `industries`, `servicecloud`, `commerce`, `industriesunifiedinventory` |
| `sales-operations` | `forecasting`, `cpq`, `stages`, `nba` |
| `content-management` | `documents`, `managedcontent`, `feed` |

## The features docs.rs builds with

The documentation on docs.rs is built with `full`, `dyn-component`, `registry`, `canonical`, `builders`, `declaration-sources`, `documentation-links`, `text-pattern`, `origin` and every `sobject-…` feature. It is built without `schemars`; [Why docs.rs is built without schemars](../explanation/docs-rs-without-schemars.md) gives the reason.

## Optional dependencies

| Dependency | Compiled with |
|---|---|
| `schemars` | `schemars` |
| `regex` | `text-pattern` |
| `url`, `http` | `origin` |
| `secrecy` | `packaging`, `sobject-scratch-org-info` |
