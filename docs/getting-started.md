---
title: Getting started
description: A tutorial that adds busbar-sf-types to a Rust program, reads an Apex class document, changes it and writes it.
---

# Getting started

In this tutorial you add `busbar-sf-types` to a Rust program, read the metadata document of an Apex class, change one field and write the document. You need Rust 1.94 or later. You do not need a Salesforce org, the Salesforce CLI or Node.js.

## 1. Create a program

```bash
cargo new read-apex-class
cd read-apex-class
```

## 2. Add the dependency

The types of each category of metadata are behind a Cargo feature. An Apex class is in the category `apex`:

```bash
cargo add busbar-sf-types@0.0.2 --features apex
```

`Cargo.toml` then holds:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex"] }
```

The feature `apex` compiles the module `busbar_sf_types::metadata::apex`.

## 3. Read a document

Replace `src/main.rs` with:

```rust
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::traits::XmlSerializable;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#;

    let class = ApexClass::from_metadata_xml(xml)?;
    assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));
    Ok(())
}
```

`xml` is the text of a file such as `classes/MyClass.cls-meta.xml`. `from_metadata_xml` is a function of the trait `XmlSerializable`, which every type that is a document implements, so the trait is imported. The element `<status>` is the field `status`, whose type is the enum `ApexCodeUnitStatus`.

Run it:

```bash
cargo run
```

The program prints nothing: the assertion holds. The first build compiles the crate, which takes longer than the builds after it.

## 4. Change a field and write the document

Make `class` mutable, set the field, and write the value with `to_metadata_xml`:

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
    assert!(written.contains("<apiVersion>66.0</apiVersion>"));
    Ok(())
}
```

Run it again with `cargo run`. Both assertions hold: the written document has the changed status and the API version that was read.

## What you did

- Enabled one category of metadata types with a Cargo feature.
- Read a metadata document into a typed struct with `from_metadata_xml`.
- Changed a field and wrote a document with `to_metadata_xml`.

## Next

- `to_metadata_xml` writes a new document, which does not keep the comments or the order of the elements of the text that was read. To keep them, see [Change a document and keep the rest as written](./how-to/change-a-document.md).
- To read a file whose type you know only as a name, see [Parse a document by the name of its type](./how-to/parse-by-type-name.md).
- To pick the features of a real program, see [Choose Cargo features](./how-to/choose-features.md).
