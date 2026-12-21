---
title: Read and write a metadata document
description: Read the XML document of a metadata component into its Rust type and write it back, and what a read checks and refuses.
---

# Read and write a metadata document

Use this when the type of the document is known when the program is compiled. For a type known only as a name, see [Parse a document by the name of its type](./parse-by-type-name.md).

## Enable the feature of the type

The types of a category are compiled with the feature named for the category. `ApexClass` is in `apex`:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex"] }
```

The page of a type on [docs.rs](https://docs.rs/busbar-sf-types) states its feature.

## Read, change and write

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

`from_metadata_xml` and `to_metadata_xml` are functions of `traits::XmlSerializable`. Import the trait, or import `busbar_sf_types::prelude::*`, which exports the traits and every enabled type.

A type whose name no other generated type has is also exported at the crate root: `busbar_sf_types::ApexClass` and `busbar_sf_types::metadata::apex::ApexClass` are one type.

## What a read refuses

`from_metadata_xml` returns an `XmlError::Deserialize` for:

| Document | Refused when |
|---|---|
| Root element | its local name is not the type's `XML_ROOT_ELEMENT` |
| Content after the root element | it is anything but whitespace, comments and processing instructions |
| Size | the text passes one of `document::Limits::DEFAULT`: 32 MiB, 128 open elements, a name of 255 bytes, 64 attributes on an element, 4 000 000 nodes |
| An element whose field is an enum | its text is not a value the enum declares |
| A required element whose type is an enum or a date | it is absent |
| An element whose field is not a list | it comes up twice |

The items of a list may have other elements between them. A read takes them as one list, in the order they have in the document, and reads the elements between them in the same pass, so what lies between two items is not limited.

A read does not refuse an element the type does not declare: it ignores it. To find such elements, use the checks in [Parse a document by the name of its type](./parse-by-type-name.md#report-what-a-document-holds-that-its-type-does-not-declare).

To read a text under other limits, parse it with `Document::parse_within` and read the type with `Document::read`. See [Change a document and keep the rest as written](./change-a-document.md).

## What a write produces

`to_metadata_xml` writes a new document from the value. It does not keep the order of the elements, the comments or the empty elements of a text the value was read from. To keep them, hold the text as a [`Document`](./change-a-document.md).

A decimal number keeps the scale it was read with: `66.0` is written as `66.0`.

## Handle the error

`XmlError` is `#[non_exhaustive]`, so a `match` on it needs a wildcard arm. Its message is a fixed sentence; the underlying error is its `source()`.
