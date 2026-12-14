---
title: Choose Cargo features
description: Enable the categories of metadata types a program uses, and keep the build time and memory of busbar-sf-types down.
---

# Choose Cargo features

The default feature is `common`, which compiles only the types that two or more categories share. Every other type is behind a feature, so a dependency names what it uses. Compiling every category takes several minutes and several gigabytes of memory.

## Name the categories you use

Each category of metadata types is a module under `metadata` behind a feature of the same name: `apex` enables `metadata::apex`, `objects` enables `metadata::objects`.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects"] }
```

A category feature also enables the features of the categories its types refer to: `apex` enables `packaging`, and `objects` enables `picklists`. You do not name those.

## Find the feature of a type

- The page of a type on [docs.rs](https://docs.rs/busbar-sf-types) states the feature that compiles it. Search for the type's name there.
- In a build that has the type, its descriptor states the feature:

  ```rust
  let catalog = busbar_sf_types::descriptor::catalog();
  let apex_class = catalog.types_named("ApexClass").next().expect("ApexClass is compiled in");
  assert_eq!(apex_class.feature(), "apex");
  ```

  `catalog().features()` lists every feature of the crate, enabled or not, with the features each enables.

## Add the modules that are not categories

| To | Enable |
|---|---|
| parse a document as the type a string names | `dyn-component` |
| look up the directory, suffix and child types of a metadata type | `registry` |
| check a document as the API version a package states | `api-versions` |
| build a component in Rust with `new` and `with_…` setters | `builders` |
| derive `schemars::JsonSchema` on every generated type | `schemars` |
| use the checked values `Username`, `OrgName` and `TextPattern` | `text-pattern` |
| use the checked value `Origin` | `origin` |
| use the typed record of a standard object | its `sobject-…` feature, such as `sobject-user` |
| use every settings type and the `settings` object of a scratch org definition | `scratch-org-settings` |

[Cargo features](../reference/features.md) is the full list.

## Keep the build time down

- **Prefer categories to `full`.** `full` enables every category, the settings, `packaging` and `api-versions`.
- **Enable `dyn-component` with the categories you parse, not with `full`.** The module instantiates a deserializer for every enabled document type, which is why `full` leaves it out.
- **Enable `schemars` only in the build that writes schemas.** It derives a JSON Schema for every enabled type.
- **Enable `builders` only in a crate that constructs components.** It adds an `impl` block to every enabled struct.
- **Use a bundle when it matches the work.** `deployments`, `package-dev` and the other bundles each enable a set of categories; [Cargo features](../reference/features.md#bundles) lists them.

When a workspace builds every category, as the tests of this repository do, less debug information lowers the memory and disk the build needs. The repository's CI sets:

```bash
CARGO_PROFILE_TEST_DEBUG=line-tables-only
CARGO_INCREMENTAL=0
```
