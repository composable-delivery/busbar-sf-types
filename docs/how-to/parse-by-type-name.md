---
title: Parse a document by the name of its type
description: Parse a metadata document as the type a string names with dyn_component, and refuse a document that holds what the type does not declare.
---

# Parse a document by the name of its type

`from_metadata_xml` needs the Rust type when the program is compiled. When the type is known only as text, such as the name of the directory a file was found in, the module `dyn_component` parses the document as the generated type of that name.

## Enable the features

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "dyn-component"] }
```

A name is looked up among the types whose feature is enabled. With the features above, `ApexClass` is found and `CustomObject` is not: its feature, `objects`, is off.

## Parse

```rust
use busbar_sf_types::dyn_component::parse_component;
use busbar_sf_types::metadata::apex::ApexClass;

fn main() -> Result<(), busbar_sf_types::dyn_component::ParseComponentError> {
    let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
</ApexClass>"#;

    let component = parse_component("ApexClass", xml)?;
    assert_eq!(component.descriptor().salesforce_name(), Some("ApexClass"));
    let class = component.as_any().downcast_ref::<ApexClass>().expect("an ApexClass");
    assert_eq!(class.api_version, "66.0".parse().expect("a decimal"));
    Ok(())
}
```

`parse_component` returns a `Box<dyn DynComponent>`. `descriptor()` returns the descriptor of the generated type, and `as_any()` and `into_any()` give the concrete value.

A name is the name of a metadata component, of a settings type, or of a child type that source format writes as a file of its own, such as `CustomFieldTranslation`.

## What a parse refuses

`parse_component` refuses a document that holds an element the type does not declare, as every typed read does:

```rust
use busbar_sf_types::dyn_component::{parse_component, ParseComponentError};

let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <notAField>1</notAField>
</ApexClass>"#;

let error = parse_component("ApexClass", xml).expect_err("an undeclared element");
assert!(matches!(error, ParseComponentError::Undeclared(_)));
```

It makes three checks in one scan and reads the document only when they find nothing. Each check has its variant of `ParseComponentError`:

| Variant | The document holds |
|---|---|
| `Undeclared` | an element or attribute that the type does not declare, or a root element of another name |
| `UndeclaredValues` | no such element, and an element whose text is not a value of the enum its field holds |
| `NilRequired` | neither, and an element that states `xsi:nil="true"` in a field that cannot be without a value |

The other variants are not findings of a check:

| Variant | Says |
|---|---|
| `UnknownType` | no enabled type has the name |
| `Xml` | the document is not well-formed, passes a limit or is not valid for the type |
| `UnsupportedApiVersion` | `parse_component_at` was given a version outside the supported ones (feature `api-versions`) |

`ParseComponentError` is `#[non_exhaustive]`. What a check found is always `Undeclared`, `UndeclaredValues` or `NilRequired`, never an `XmlError` inside `Xml`. To make the checks as the API version a package states, see [Check a document as an API version](./check-as-an-api-version.md).

## Report what a document holds that its type does not declare

The checks are also functions of `descriptor`, which need no feature but that of the type. They read the text of a document without deserializing it and return every finding in document order, with the path of each element:

```rust
use busbar_sf_types::descriptor::{undeclared_elements, undeclared_values, Described};
use busbar_sf_types::metadata::apex::ApexClass;

fn main() -> Result<(), busbar_sf_types::traits::XmlError> {
    let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Retired</status>
    <packageName>unknown</packageName>
</ApexClass>"#;

    let elements = undeclared_elements(ApexClass::DESCRIPTOR, xml)?;
    assert_eq!(elements[0].path(), "ApexClass/packageName");
    let values = undeclared_values(ApexClass::DESCRIPTOR, xml)?;
    assert_eq!(values[0].path(), "ApexClass/status");
    Ok(())
}
```

`descriptor::nil_required_elements` is the third check. Each function returns at most `descriptor::UNDECLARED_MAX_REPORTED` findings.

## Read and update a `Document`

`dyn_component::read_component(type_name, &Document)` reads a [`Document`](./change-a-document.md) as the named type, with the checks `parse_component` makes, except that a root element of another name is `ParseComponentError::Xml`, not `Undeclared`. `dyn_component::update_component(&mut Document, &dyn DynComponent)` writes a component back into it and returns a `document::UpdateError` when it cannot, which leaves the document unchanged.
