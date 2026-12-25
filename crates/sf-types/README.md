# busbar-sf-types

Rust types for Salesforce metadata: the documents of the Metadata API, org settings, packaging records and a few standard objects, with the facts about each type as data.

The metadata types are generated from the TypeScript declarations Salesforce publishes in [`@salesforce/types`](https://www.npmjs.com/package/@salesforce/types) and [`@salesforce/packaging`](https://www.npmjs.com/package/@salesforce/packaging), for API version 68.0. The crate holds data and converts it. It has no HTTP client and calls no API.

The full reference is on [docs.rs](https://docs.rs/busbar-sf-types). Upgrading from 0.0.1? Most programs must change: see the [release notes of 0.0.2](https://github.com/composable-delivery/busbar-sf-types/blob/v0.0.2/CHANGES-0.0.2.md).

## Install

The default feature compiles only the types that several categories share. Name the categories you use:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "objects"] }
```

Each category of metadata types is a module under `metadata` behind a Cargo feature of the same name: `apex` enables `metadata::apex`, `objects` enables `metadata::objects`.

Three features name groups:

- `all-types`: every generated metadata, settings and packaging type category. It enables no capability feature.
- `all-sobjects`: the ten `sobject-…` record features.
- `full`: every feature of the crate: `all-types`, `all-sobjects`, every capability feature (`api-versions`, `builders`, `canonical`, `declaration-sources`, `documentation-links`, `dyn-component`, `origin`, `registry`, `schemars`, `scratch-org-requirements`, `text-pattern`) and every use-case bundle.

Most programs that need every type want `all-types` plus the capabilities they use. `full` is the most expensive build, mostly because of `schemars`. In one measurement of `cargo check` of the library (dev profile, dependencies partly built, a 12-core Mac with 64 GB of memory), `full` took 93 s and 7.9 GB of peak memory, and `all-types` took 45 s and 3.9 GB.

## Read and write a metadata document

A typed read refuses a document that holds an element or an enum value the type does not declare. Strict reads are deliberate, and there is no lenient mode. Retrieve at an API version the types support, 66.0 to 68.0; orgs on newer releases still serve those versions.

```rust
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::traits::XmlSerializable;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#;

    let mut class = ApexClass::from_metadata_xml(xml)?;
    assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));

    class.status = Some(ApexCodeUnitStatus::Inactive);
    let written = class.to_metadata_xml()?;
    assert!(written.contains("<status>Inactive</status>"));
    Ok(())
}
```

## Change a document and keep the rest as written

A typed write is a new document: it does not keep the order of the elements, the comments or the empty elements of the text that was read. `Document` holds the text as a lossless tree, so an update changes only what the value changed.

```rust
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::apex::ApexClass;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = "<?xml version=\"1.0\"?>\n<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
    <status>Active</status>\n    <apiVersion>66.0</apiVersion>\n</ApexClass>\n";

    let mut document = Document::parse(xml)?;
    let mut class: ApexClass = document.read()?;
    class.api_version = "67.0".parse().expect("a decimal");
    document.update(&class)?;
    assert_eq!(document.to_xml(), xml.replace("66.0", "67.0"));
    Ok(())
}
```

## Parse by the name of the type

With the `dyn-component` feature, a document is parsed as the type a string names, with the checks every typed read makes.

```rust
use busbar_sf_types::dyn_component::{parse_component, ParseComponentError};

let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <notAField>1</notAField>
</ApexClass>"#;

let error = parse_component("ApexClass", xml).expect_err("an undeclared element");
assert!(matches!(error, ParseComponentError::Undeclared(_)));
```

## Find a type's directory and suffix

With the `registry` feature, the crate holds the metadata types of Salesforce's [source-deploy-retrieve](https://github.com/forcedotcom/source-deploy-retrieve) registry.

```rust
use busbar_sf_types::registry;

let class = registry::type_named("ApexClass").expect("the registry lists ApexClass");
assert_eq!(class.directory_name(), "classes");
assert_eq!(class.suffix(), Some("cls"));

let field = registry::type_with_suffix("field").expect("the suffix of CustomField");
assert_eq!(registry::parent_of(field).map(|parent| parent.name()), Some("CustomObject"));
```

## Examples

`examples/` holds one example for each of the how-to guides except the upgrade guide, and the code blocks of the guides are taken from them. The header of each gives the command and the features it needs. Most read documents from `tests/fixtures`, a git submodule that the published package does not hold, so run them in a checkout of the [repository](https://github.com/composable-delivery/busbar-sf-types) after `git submodule update --init`.

## Features

| Feature | Enables |
|---|---|
| one for each category, such as `apex`, `objects`, `flows`, `permissions` | the module of that category under `metadata` |
| `settings`, `scratch-org-settings` | org settings types, and the typed `settings` object of a scratch org definition |
| `packaging` | Tooling API records and requests of packaging |
| `all-types` | every category, the settings and `packaging`; no capability feature |
| `all-sobjects` | every `sobject-…` feature |
| `full` | every feature of the crate |
| `dyn-component` | parsing, checking and updating a document as the type a string names |
| `registry` | the metadata type registry |
| `canonical` | the canonical form of a document read against its type, and its BLAKE3 digests |
| `builders` | a `with_<field>` setter for each field of every generated struct, and `new` taking its required fields other than `bool`, for a struct with at most seven; a list or map setter adds |
| `api-versions` | the API versions in which a type, field or enum value is known to exist, and checks of a document as an earlier API version |
| `scratch-org-requirements` | the scratch org features and settings that Salesforce's Metadata Coverage Report names for a Metadata API component, and the types an org with no added feature supports; a folder type states the requirement of the type it holds |
| `declaration-sources` | which input of the generator declared a type, a field or an enum value, with the name and version of each npm package |
| `documentation-links` | the URL of the page of the Metadata API Developer Guide that documents a metadata type |
| `metadata_api` | the Metadata API's own result types; with `registry` also `descriptor::OrgSupport`, which reads an org's `describeMetadata` result and list of settings components and names the types it does not declare, judging a folder type by the type it holds |
| `schemars` | `schemars::JsonSchema` on the generated types, but not on the two records that hold a secret, `PackageInstallRequest` and `ScratchOrgInfo` |
| `text-pattern`, `origin` | checked values, such as a user name or an org's HTTPS origin |
| `sobject-…`, such as `sobject-user` | the typed record of one standard object |
| `deployments`, `package-dev`, `org-shape`, `metadata-etl` and the other bundles | a set of features for one kind of work |

The [crate documentation](https://docs.rs/busbar-sf-types) lists every module and the feature that compiles it.

## Minimum Rust version

Rust 1.94.

## Licence

Licensed under either of the Apache License, Version 2.0 (`LICENSE-APACHE`) or the MIT license (`LICENSE-MIT`) at your option. The types are generated from files Salesforce publishes; `ATTRIBUTION.md` names each source, its licence and its copyright holder, and `licenses/Salesforce-LICENSE.txt` holds the Apache-2.0 licence and copyright notice of the Salesforce packages.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
