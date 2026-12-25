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

## Check a folder of documents without an org

To validate the files of a repository, take the type of each document from its root element, and report every finding by the path of its element. `parse_component` returns the first of the three kinds of finding only, so `check_document` then calls the three functions of `descriptor` with the descriptor that `descriptor::catalog` holds for the name:

<!-- example: crates/sf-types/examples/document_checks_and_dyn_component.rs#check-document -->
```rust
/// Returns every finding of one metadata document, checked as the type its root element names.
/// An empty result means the document reads as that type.
fn check_document(xml: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    use busbar_sf_types::descriptor::{
        catalog, nil_required_elements, undeclared_elements, undeclared_values,
    };
    use busbar_sf_types::document::Document;
    use busbar_sf_types::dyn_component::{parse_component, ParseComponentError};

    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return Ok(vec![error.to_string()]),
    };
    let type_name = document.root_local_name();

    match parse_component(type_name, xml) {
        Ok(_) => Ok(Vec::new()),
        // `parse_component` stops at the first kind of finding. Ask for all three.
        Err(
            ParseComponentError::Undeclared(_)
            | ParseComponentError::UndeclaredValues(_)
            | ParseComponentError::NilRequired(_),
        ) => {
            let descriptor = catalog()
                .types_named(type_name)
                .next()
                .ok_or("a type that was checked has a descriptor")?;
            let mut findings = Vec::new();
            for found in undeclared_elements(descriptor, xml)? {
                findings.push(format!("{}: not declared", found.path()));
            }
            for found in undeclared_values(descriptor, xml)? {
                let name = found.enum_type().rust_name();
                findings.push(format!("{}: not a value of {name}", found.path()));
            }
            for found in nil_required_elements(descriptor, xml)? {
                findings.push(format!("{}: nil, but a value is required", found.path()));
            }
            Ok(findings)
        }
        // No enabled type has the name, or the content does not read as the type.
        Err(error) => Ok(vec![error.to_string()]),
    }
}
```

`check_folder` reads every file under a folder that starts as XML does, so that the source files beside the documents of `classes` and `triggers` are passed over:

<!-- example: crates/sf-types/examples/document_checks_and_dyn_component.rs#check-folder -->
```rust
/// The findings of each file that has any.
type Failed = std::collections::BTreeMap<std::path::PathBuf, Vec<String>>;
/// A check of one document, such as `check_document`.
type Check = fn(&str) -> Result<Vec<String>, Box<dyn std::error::Error>>;

/// Checks every file under `folder` that starts as XML does. Returns the number of files
/// checked and the findings `check` returns for each file that has any.
fn check_folder(
    folder: &std::path::Path,
    check: Check,
) -> Result<(usize, Failed), Box<dyn std::error::Error>> {
    let mut checked = 0;
    let mut failed = Failed::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let bytes = std::fs::read(&path)?;
            let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
            if !text.trim_ascii_start().starts_with(b"<") {
                continue; // source code and other files that are not documents
            }
            checked += 1;
            let findings = match std::str::from_utf8(&bytes) {
                Ok(xml) => check(xml)?,
                Err(_) => vec!["not UTF-8".to_owned()],
            };
            if !findings.is_empty() {
                failed.insert(path, findings);
            }
        }
    }
    Ok((checked, failed))
}
```

Call it as `check_folder(folder, check_document)`. [`document_checks_and_dyn_component.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/document_checks_and_dyn_component.rs) does so on four folders of retrieved metadata, with the features `dyn-component`, `apex`, `integration` and `permissions`. What this does and does not check:

- Enable the feature of every type the folder can hold. A type whose feature is off is reported as `no metadata component type is named ...`, as a misspelled name is.
- The type comes from the root element, so a file with the wrong root element is checked as that type.
- Each function of `descriptor` returns at most `descriptor::UNDECLARED_MAX_REPORTED` (1000) findings for a document.
- The checks are of element and attribute names, enum values and `xsi:nil`. A document whose names and values are declared can still fail to read, for instance when a required element whose type is an enum or a date is absent. `check_document` reports that as `the document is not valid for the type`. Nothing here checks references between files or the rules an org applies on deploy.
- The types are checked against what orgs return at API versions 66.0 to 68.0. To check as the version a package states, see [Check a document as an API version](./check-as-an-api-version.md).

## Read and update a `Document`

`dyn_component::read_component(type_name, &Document)` reads a [`Document`](./change-a-document.md) as the named type, with the checks `parse_component` makes, except that a root element of another name is `ParseComponentError::Xml`, not `Undeclared`. `dyn_component::update_component(&mut Document, &dyn DynComponent)` writes a component back into it and returns a `document::UpdateError` when it cannot, which leaves the document unchanged.
