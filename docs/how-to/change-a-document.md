---
title: Change a document and keep the rest as written
description: Hold a metadata document as a lossless tree with document::Document, so that an update changes only what the value changed.
---

# Change a document and keep the rest as written

A typed write is a new document: it does not keep the order of the elements, the comments or the empty elements of the text that was read. `document::Document` holds the text as a lossless tree, so an update changes only what the value changed. Use it to edit a file that is kept in version control.

The module `document` needs no feature. The type that is read needs the feature of its category.

## Parse, read, change, update

<!-- example: crates/sf-types/examples/document_model.rs#minimal-edit -->
```rust
/// Returns the text of an `ApexClass` document with its `apiVersion` set to 66.0, and
/// everything else as it was written.
fn set_api_version(xml: &str) -> Result<String, Box<dyn std::error::Error>> {
    use busbar_sf_types::document::Document;
    use busbar_sf_types::metadata::apex::ApexClass;

    let mut document = Document::parse(xml)?;
    assert_eq!(document.to_xml(), xml, "a parse keeps the text");

    let mut class: ApexClass = document.read()?;
    class.api_version = "66.0".parse().expect("a decimal");
    document.update(&class)?;
    Ok(document.to_xml())
}
```

1. `Document::parse` reads the text under `Limits::DEFAULT`. `to_xml` returns the text that was parsed.
2. `read` returns the document as a type that implements `MetadataType`. It makes the checks `from_metadata_xml` makes (see [What a read refuses](./read-and-write-a-document.md#what-a-read-refuses)), with two differences: a root element of another name is `XmlError::Deserialize` from `read` and `XmlError::Undeclared` from `from_metadata_xml`, and a typed read follows at most 128 open elements (`descriptor::UNDECLARED_MAX_DEPTH`) even when the document was parsed under larger limits.
3. Change the value.
4. `update` writes the value into the document. Elements keep their order, comments stay, and the line of `<apiVersion>` is the only one that differs.
5. `to_xml` returns the text after the update.

[`document_model.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/document_model.rs) runs this on a retrieved class with a comment added by hand, checks that one line differs, and shows that `to_metadata_xml` of the same value drops the comment.

## What the tree holds and what a read refuses

`Document::parse` accepts any well-formed document within the limits, whatever elements it holds, and `to_xml` returns it as written. A read into a type is checked against the type: `read` refuses a document that holds an element or an enum value the type does not declare, or `xsi:nil` on an element whose field needs a value, with the `XmlError` variant that lists the findings. `update` reads the document first, so it refuses the same documents with `UpdateError::Read` and leaves them unchanged:

<!-- example: crates/sf-types/examples/document_model.rs#refused-update -->
```rust
/// Whether `update` refuses `class` because the text of `document` does not read as an
/// `ApexClass`. A refused update leaves the document as it was.
fn refuses_to_edit(
    document: &mut busbar_sf_types::document::Document,
    class: &busbar_sf_types::metadata::apex::ApexClass,
) -> bool {
    use busbar_sf_types::document::UpdateError;

    let before = document.to_xml();
    let refused = matches!(document.update(class), Err(UpdateError::Read(_)));
    assert_eq!(document.to_xml(), before);
    refused
}
```

An update keeps what the type does not read and a document that reads can hold: comments, processing instructions, namespace declarations, `xsi` attributes, and attributes inside content that the type holds untyped. Any other attribute the type has no field for is undeclared, so `read` and `update` refuse the document.

## Read under other limits

`Document::parse_within(&str, &Limits)` reads a text under the limits given. `document::Limits` bounds the bytes, the depth, the length of a name, the attributes of an element and the nodes of a text. `Document::limits()` returns the limits a document was read under.

## Errors

| Error | Returned by | Says |
|---|---|---|
| `document::DocumentError` | `parse`, `parse_within` | which limit the text passed, or that it is not well-formed XML, holds a document type declaration, has no root element, or has content after the root element |
| `traits::XmlError` | `read` | that the document does not read as the type, or what it holds that the type does not declare |
| `document::UpdateError` | `update` | why the update was refused, such as a root element that is not the type's, or a document that does not read (`Read`, which holds the `XmlError`) |

No message of an error holds text of the document beyond the paths of elements.

## When the type is a name

With the `dyn-component` feature, `dyn_component::read_component` reads a `Document` as the type a string names, and `dyn_component::update_component` writes the component back. See [Parse a document by the name of its type](./parse-by-type-name.md).
