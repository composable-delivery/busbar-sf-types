---
title: Change a document and keep the rest as written
description: Hold a metadata document as a lossless tree with document::Document, so that an update changes only what the value changed.
---

# Change a document and keep the rest as written

A typed write is a new document: it does not keep the order of the elements, the comments or the empty elements of the text that was read. `document::Document` holds the text as a lossless tree, so an update changes only what the value changed. Use it to edit a file that is kept in version control.

The module `document` needs no feature. The type that is read needs the feature of its category.

## Parse, read, change, update

```rust
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::apex::ApexClass;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = "<?xml version=\"1.0\"?>\n<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
    <status>Active</status>\n    <apiVersion>66.0</apiVersion>\n</ApexClass>\n";

    let mut document = Document::parse(xml)?;
    assert_eq!(document.root_name(), "ApexClass");
    assert_eq!(document.to_xml(), xml);
    let mut class: ApexClass = document.read()?;
    assert_eq!(class.api_version, "66.0".parse().expect("a decimal"));

    class.api_version = "67.0".parse().expect("a decimal");
    document.update(&class)?;
    assert_eq!(document.to_xml(), xml.replace("66.0", "67.0"));
    Ok(())
}
```

1. `Document::parse` reads the text under `Limits::DEFAULT`. `to_xml` returns the text that was parsed.
2. `read` returns the document as a type that implements `MetadataType`. It makes the checks `from_metadata_xml` makes (see [What a read refuses](./read-and-write-a-document.md#what-a-read-refuses)), with two differences: a root element of another name is `XmlError::Deserialize` from `read` and `XmlError::Undeclared` from `from_metadata_xml`, and a typed read follows at most 128 open elements (`descriptor::UNDECLARED_MAX_DEPTH`) even when the document was parsed under larger limits.
3. Change the value.
4. `update` writes the value into the document. In the example `<status>` stays before `<apiVersion>`, where the text had it, and only the version differs.
5. `to_xml` returns the text after the update.

## What the tree holds and what a read refuses

`Document::parse` accepts any well-formed document within the limits, whatever elements it holds, and `to_xml` returns it as written. A read into a type is checked against the type: `read` refuses a document that holds an element or an enum value the type does not declare, or `xsi:nil` on an element whose field needs a value, with the `XmlError` variant that lists the findings. `update` reads the document first, so it refuses the same documents with `UpdateError::Read` and leaves them unchanged.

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
