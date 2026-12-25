---
title: Choose Cargo features
description: Enable the categories of metadata types a program uses, and keep the build time and memory of busbar-sf-types down.
---

# Choose Cargo features

The default feature is `common`, which compiles only the types that two or more categories share. Every other type is behind a feature, so a dependency names what it uses.

## Name the categories you use

Each category of metadata types is a module under `metadata` behind a feature of the same name: `apex` enables `metadata::apex`, `objects` enables `metadata::objects`.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects"] }
```

A category feature also enables the features of the categories its types refer to: `apex` enables `packaging`, and `objects` enables `picklists`. You do not name those.

## Find the feature of a type

- The page of a type on [docs.rs](https://docs.rs/busbar-sf-types) states the feature that compiles it. Search for the type's name there.
- In a build that has the type, its descriptor states the feature. A build holds no descriptor of a type whose feature is off, so to ask about any type, build with `all-types` once.

The example `type_generation_and_coverage` takes Salesforce type names and prints the feature of each and the dependency line for them:

```bash
cargo run -p busbar-sf-types --example type_generation_and_coverage --features all-types -- Flow Layout
```

It asks the catalog for every type of a name, since two declaration sources can declare one name:

<!-- example: crates/sf-types/examples/type_generation_and_coverage.rs#features-of-a-type -->
```rust
fn features_of(catalog: &Catalog, name: &str) -> BTreeSet<&'static str> {
    catalog
        .types_named(name)
        .map(|found| found.feature())
        .collect()
}
```

<!-- example: crates/sf-types/examples/type_generation_and_coverage.rs#find -->
```rust
for (name, feature) in [
    ("ApexClass", "apex"),
    ("CustomObject", "objects"),
    ("CustomField", "objects"),
    ("PermissionSet", "permissions"),
    ("Flow", "flows"),
] {
    assert_eq!(features_of(&catalog, name), BTreeSet::from([feature]));
}
// A name that no type has, and the name of an sObject record that no other type has.
assert!(features_of(&catalog, "ApexClas").is_empty());
assert!(features_of(&catalog, "PermissionSetAssignment").is_empty());
```

The records of `sobjects` are not in this catalog; each has the feature `sobject-<name>`.

`catalog().features()` lists the features the generator writes, enabled or not, with the features each enables. That is enough to leave out of a list the features that another one turns on already:

<!-- example: crates/sf-types/examples/type_generation_and_coverage.rs#minimal-features -->
```rust
/// Adds to `into` every feature that `feature` turns on, directly or not.
fn enabled_by(catalog: &Catalog, feature: &str, into: &mut BTreeSet<&'static str>) {
    let Some(descriptor) = catalog.feature(feature) else {
        return;
    };
    for &other in descriptor.enables() {
        if into.insert(other) {
            enabled_by(catalog, other, into);
        }
    }
}

/// Removes from `wanted` each feature that another one of them turns on already.
fn without_implied(catalog: &Catalog, wanted: &BTreeSet<&'static str>) -> Vec<&'static str> {
    let mut implied = BTreeSet::new();
    for feature in wanted {
        enabled_by(catalog, feature, &mut implied);
    }
    wanted.difference(&implied).copied().collect()
}
```

<!-- example: crates/sf-types/examples/type_generation_and_coverage.rs#implied -->
```rust
// A category feature turns on the categories that its types refer to.
let apex = catalog.feature("apex").expect("`apex` is generated");
assert_eq!(apex.enables(), ["common", "packaging"]);
assert_eq!(
    without_implied(&catalog, &BTreeSet::from(["apex", "packaging", "objects"])),
    ["apex", "objects"]
);
// Only the features that the generator writes are listed.
assert!(catalog.feature("all-types").is_some());
assert!(catalog.feature("registry").is_none());
```

Features written by hand, such as `registry` and `full`, are not in that list.

## Add the modules that are not categories

| To | Enable |
|---|---|
| parse a document as the type a string names | `dyn-component` |
| look up the directory, suffix and child types of a metadata type | `registry` |
| check a document as the API version a package states | `api-versions` |
| compare two copies of a component by their canonical digests | `canonical` |
| find the scratch org features and settings a component needs | `scratch-org-requirements` |
| find which input of the generator declared a type, a field or an enum value | `declaration-sources` |
| link a metadata type to its page of the Metadata API Developer Guide | `documentation-links` |
| ask which types an org declares (`descriptor::OrgSupport`) | `metadata_api` and `registry` |
| build a component in Rust with `new` and `with_…` setters | `builders` |
| derive `schemars::JsonSchema` on the generated types | `schemars` |
| use the checked values `Username`, `OrgName` and `TextPattern` | `text-pattern` |
| use the checked value `Origin` | `origin` |
| use the typed record of a standard object | its `sobject-…` feature, such as `sobject-user` |
| use every settings type and the `settings` object of a scratch org definition | `scratch-org-settings` |

[Cargo features](../reference/features.md) is the full list.

## Take every type, or everything

Three features name groups:

- `all-types`: every generated metadata, settings and packaging type category. It enables no capability feature.
- `all-sobjects`: the ten `sobject-…` record features.
- `full`: every feature of the crate: `all-types`, `all-sobjects`, every capability feature (`api-versions`, `builders`, `canonical`, `declaration-sources`, `documentation-links`, `dyn-component`, `origin`, `registry`, `schemars`, `scratch-org-requirements`, `text-pattern`) and every use-case bundle.

Most programs that need every type want `all-types` plus the capabilities they use. `full` is the most expensive build, mostly because of `schemars`. In one measurement of `cargo check` of the library (dev profile, dependencies partly built, a 12-core Mac with 64 GB of memory), `full` took 93 s and 7.9 GB of peak memory, and `all-types` took 45 s and 3.9 GB.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["all-types", "dyn-component", "registry"] }
```

## Keep the build time down

- **Prefer categories to `all-types`, and `all-types` to `full`.**
- **Enable `dyn-component` with the categories you parse.** The module instantiates a deserializer for every enabled document type.
- **Enable `schemars` only in the build that writes schemas.** It derives a JSON Schema for the enabled types.
- **Enable `builders` only in a crate that constructs components.** It adds an `impl` block to every enabled struct.
- **Use a bundle when it matches the work.** `deployments`, `package-dev` and the other bundles each enable a set of features; [Cargo features](../reference/features.md#bundles) lists them.

When a workspace builds every category, as the tests of this repository do, less debug information lowers the memory and disk the build needs. The repository's CI sets:

```bash
CARGO_PROFILE_TEST_DEBUG=line-tables-only
CARGO_INCREMENTAL=0
```
