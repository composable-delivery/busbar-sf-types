---
title: busbar-sf-types
description: Rust types for Salesforce metadata, with functions that read and write the XML documents of the Metadata API.
---

`busbar-sf-types` is a Rust crate of types for Salesforce metadata. Each kind of metadata file in a Salesforce project, such as an Apex class, a custom object or a flow, has a Rust type that reads the file's XML and writes it back. The crate also has types for org settings, for the records of packaging and for a few standard objects, and it states the facts about each type as data.

## What it does

A metadata document is an XML file. The crate reads it into a struct whose fields are typed, and writes a struct as a document.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>
```

<!-- snippet-setup fallible
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::traits::XmlSerializable;
let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#;
-->
```rust
let class = ApexClass::from_metadata_xml(xml)?;
assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));
```

The metadata types are generated from the TypeScript declarations Salesforce publishes in the npm packages `@salesforce/types` and `@salesforce/packaging`, for Salesforce API version 68.0. The crate holds data and converts it. It has no HTTP client and calls no API.

## Try it

Add the crate with the feature of the category you use:

```bash
cargo add busbar-sf-types@0.0.2 --features apex
```

Read a document, change a field and write it:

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

[Getting started](./getting-started.md) goes through this example step by step.

## Is it right for you?

**A good fit if you write Rust that:**

- reads, checks or changes the metadata files of a Salesforce project,
- builds metadata documents to deploy,
- needs the directory, file suffix or child types of a metadata type,
- needs a JSON Schema of a metadata type.

**It does not:**

- log in to an org, deploy or retrieve. It has no HTTP client.
- convert a project between source format and metadata format. The registry module names the strategies of each type and applies none of them.
- hold the types of more than one API version. The types are those of API version 68.0; the [`api-versions` feature](./how-to/check-as-an-api-version.md) checks a document as a version from 66.0 to 68.0 (`SUPPORTED_API_VERSIONS`); earlier versions are refused.

## Where to go next

<!-- ux:cards -->
### Learn by doing
*Tutorial*
Add the dependency, then read and write an Apex class.

- [Getting started](./getting-started.md)

### Get a task done
*How-to*
One task on each page.

- [Read and write a metadata document](./how-to/read-and-write-a-document.md)
- [Change a document and keep the rest as written](./how-to/change-a-document.md)
- [Compare two copies of a component](./how-to/compare-two-copies-of-a-component.md)
- [Build a component in Rust](./how-to/build-a-component.md)
- [Parse a document by the name of its type](./how-to/parse-by-type-name.md)
- [Look up a metadata type](./how-to/look-up-a-metadata-type.md)
- [Link a metadata type to its documentation page](./how-to/link-a-type-to-its-documentation.md)
- [Find which input declared a type, field or enum value](./how-to/find-which-input-declared-a-field.md)
- [Check what an org does not declare](./how-to/check-what-an-org-declares.md)
- [Find the scratch org features your metadata needs](./how-to/find-scratch-org-requirements.md)
- [Check a document as an API version](./how-to/check-as-an-api-version.md)
- [Check JSON against the schema of a metadata type](./how-to/check-json-against-a-schema.md)
- [Read query results into typed records](./how-to/read-query-results-into-records.md)
- [Choose Cargo features](./how-to/choose-features.md)
- [Upgrade from 0.0.1](./how-to/upgrade-from-0-0-1.md)

### Look something up
*Reference*
The features, the modules, what a version promises and every change of a release.

- [Cargo features](./reference/features.md)
- [Modules](./reference/modules.md)
- [Stability and support](./reference/stability.md)
- [Benchmarks](./reference/benchmarks.md)
- [Generated API docs on docs.rs](https://docs.rs/busbar-sf-types)
- [Release notes](../CHANGES-0.0.2.md)

### Understand it
*Explanation*
Where the types come from and how they are arranged.

- [How the types are generated](./explanation/how-the-types-are-generated.md)
- [Documents, components and nested types](./explanation/documents-and-components.md)
- [Why docs.rs is built without schemars](./explanation/docs-rs-without-schemars.md)
<!-- /ux:cards -->

> **These pages describe release 0.0.2.** The site is built from the `main` branch, so a page can describe a change that no release holds yet; [docs.rs](https://docs.rs/busbar-sf-types) documents the API of each released version. The crate is pre-1.0 and its API can change between releases; the [release notes](../CHANGES-0.0.2.md) list every change. Report problems on [GitHub](https://github.com/composable-delivery/busbar-sf-types/issues). To work on the crate or its generator, see [Contributing](../CONTRIBUTING.md).
