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

<!-- example: crates/sf-types/examples/typed_xml_documents.rs#read-change-write -->
```rust
/// Reads an `ApexClass` document, marks the class inactive and writes a new document.
fn deactivate(xml: &str) -> Result<String, busbar_sf_types::traits::XmlError> {
    use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
    use busbar_sf_types::traits::XmlSerializable;

    let mut class = ApexClass::from_metadata_xml(xml)?;
    class.status = Some(ApexCodeUnitStatus::Inactive);
    class.to_metadata_xml()
}
```

`deactivate` returns a new document. Every other field of the class reads back from it as it was read. The whole program, which reads a retrieved class of the repository's fixtures, is [`typed_xml_documents.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/typed_xml_documents.rs).

`from_metadata_xml` and `to_metadata_xml` are functions of `traits::XmlSerializable`. Import the trait, or import `busbar_sf_types::prelude::*`, which exports the traits and every enabled type.

A type whose name no other generated type has is also exported at the crate root: `busbar_sf_types::ApexClass` and `busbar_sf_types::metadata::apex::ApexClass` are one type.

## What a read refuses

`from_metadata_xml` scans the text once and reads it only when the scan finds nothing. A document that holds what the type does not declare is refused with the variant of `XmlError` that holds the findings. Strict reads are deliberate, and there is no lenient mode. Retrieve at an API version the types support, 66.0 to 68.0; orgs on newer releases still serve those versions.

| Variant of `XmlError` | The document holds |
|---|---|
| `Undeclared` | an element or attribute that is not a field of its parent's type, or a root element whose local name is not the type's `XML_ROOT_ELEMENT` |
| `UndeclaredValues` | no such element, and an element whose text is not a value of the enum its field holds |
| `NilRequired` | neither, and an element that states `xsi:nil="true"` in a field that cannot be without a value |

<!-- example: crates/sf-types/examples/typed_xml_documents.rs#refused-read -->
```rust
/// Returns the path of every element or attribute that `ApexClass` does not declare. Every
/// other refusal is returned as the error it is.
fn undeclared_paths(xml: &str) -> Result<Vec<String>, busbar_sf_types::traits::XmlError> {
    use busbar_sf_types::metadata::apex::ApexClass;
    use busbar_sf_types::traits::{XmlError, XmlSerializable};

    match ApexClass::from_metadata_xml(xml) {
        Ok(_) => Ok(Vec::new()),
        Err(XmlError::Undeclared(found)) => {
            Ok(found.iter().map(|one| one.path().to_owned()).collect())
        }
        Err(other) => Err(other),
    }
}
```

For a document with `<packageName>` in its `<ApexClass>` root, `undeclared_paths` returns `ApexClass/packageName`. An empty list means the document was read. A document refused for another reason, such as an undeclared enum value or malformed XML, is an error, not an empty list.

An element the types do not declare in a document an org returned is a defect of the generated types. The functions of `descriptor` list every finding of a document without reading it: see [Report what a document holds that its type does not declare](./parse-by-type-name.md#report-what-a-document-holds-that-its-type-does-not-declare).

`from_metadata_xml` returns an `XmlError::Deserialize` for:

| Document | Refused when |
|---|---|
| Content after the root element | it is anything but whitespace, comments and processing instructions |
| Size | the text passes one of `document::Limits::DEFAULT`: 32 MiB, 128 open elements, a name of 255 bytes, 64 attributes on an element, 4 000 000 nodes |
| A required element whose type is an enum or a date | it is absent |
| An element whose field is not a list | it comes up twice |

The items of a list may have other elements between them. A read takes them as one list, in the order they have in the document, and reads the elements between them in the same pass, so what lies between two items is not limited.

To read a text under other limits, parse it with `Document::parse_within` and read the type with `Document::read`. It makes the same checks, except that a root element of another name is `XmlError::Deserialize`, not `Undeclared`, and that it follows at most 128 open elements (`descriptor::UNDECLARED_MAX_DEPTH`) whatever the limits allow. See [Change a document and keep the rest as written](./change-a-document.md).

## What a write produces

`to_metadata_xml` writes a new document from the value. It does not keep the order of the elements, the comments or the empty elements of a text the value was read from. To keep them, hold the text as a [`Document`](./change-a-document.md).

A decimal number keeps the scale it was read with: `66.0` is written as `66.0`.

## Handle the error

`XmlError` is `#[non_exhaustive]`, so a `match` on it needs a wildcard arm. The message of `Serialize` and of `Deserialize` is a fixed sentence, and the underlying error is the `source()`. The message of `Undeclared`, `UndeclaredValues` and `NilRequired` is a fixed sentence and at most the first 10 element paths; no message holds the text of an element.
