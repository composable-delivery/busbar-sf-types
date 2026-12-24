---
title: Check a document as an API version
description: Check a metadata document against the API version its package states, with the api-versions feature.
---

# Check a document as an API version

The types are those of one API version, 68.0. A package states its own version in its `package.xml`, and an org at an earlier version does not declare everything the types hold. With the `api-versions` feature, a check takes the version a package states and also refuses what an org is known not to declare at that version.

The supported versions are 66.0 to 68.0, the constant `busbar_sf_types::SUPPORTED_API_VERSIONS`.

## Enable the features

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["apex", "api-versions", "dyn-component"] }
```

`dyn-component` is needed only for the parse by name. The bundle `metadata-etl` enables `api-versions` with every type.

## Make an `ApiVersion`

```rust
use busbar_sf_types::descriptor::ApiVersion;

fn main() -> Result<(), busbar_sf_types::descriptor::ParseApiVersionError> {
    let version: ApiVersion = "68.0".parse()?;
    assert_eq!(version, ApiVersion::new(68));
    assert_eq!(version.to_string(), "68.0");
    assert!("68".parse::<ApiVersion>().is_err());
    Ok(())
}
```

## Report the undeclared elements at a version

```rust
use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
use busbar_sf_types::metadata::apex::ApexClass;

fn main() -> Result<(), busbar_sf_types::traits::XmlError> {
    let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>
    <packageName>unknown</packageName>
</ApexClass>"#;

    let version = ApiVersion::new(68);
    let undeclared = undeclared_elements_at(ApexClass::DESCRIPTOR, version, xml)?;
    assert_eq!(undeclared.len(), 1);
    assert_eq!(undeclared[0].path(), "ApexClass/packageName");
    assert_eq!(undeclared[0].version(), version);
    assert_eq!(undeclared[0].declared_in(), None);
    Ok(())
}
```

`declared_in()` returns the versions known to declare what was reported, or `None` when no supported version declares it. `descriptor::undeclared_values_at` makes the same check of enum values.

## Parse at a version

`parse_component_at` is `parse_component` with the checks made as the version given:

```rust
use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::dyn_component::{parse_component_at, ParseComponentError};

let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <packageName>unknown</packageName>
</ApexClass>"#;

let Err(ParseComponentError::Undeclared(elements)) =
    parse_component_at("ApexClass", ApiVersion::new(67), xml)
else {
    panic!("ApexClass declares no packageName");
};
assert_eq!(elements[0].path(), "ApexClass/packageName");
```

The message of the error names the version checked and, after each path, the versions known to declare it:

```text
the document holds elements or attributes the type does not declare at 67.0: ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)
```

## A version outside the supported ones

A check as a version outside `SUPPORTED_API_VERSIONS` is refused with `XmlError::UnsupportedApiVersion`, or `ParseComponentError::UnsupportedApiVersion` from `parse_component_at`:

```rust
use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::traits::XmlError;

let version = ApiVersion::new(30);
let Err(XmlError::UnsupportedApiVersion(error)) =
    undeclared_elements_at(ApexClass::DESCRIPTOR, version, "<ApexClass/>")
else {
    panic!("30.0 is not a supported version");
};
assert_eq!(error.version(), version);
assert_eq!(error.supported(), busbar_sf_types::SUPPORTED_API_VERSIONS);
```

## What a check at an earlier version accepts

A check as an earlier version accepts what the types declare, less what an org is known not to declare at that version.

| A type, field or enum value | At an earlier supported version |
|---|---|
| has no known range of versions | accepted. Most have none |
| has a range that contains the version | accepted |
| has a range that does not contain the version | reported, with the range as `declared_in()` |
| was declared by an org only at earlier versions, so the types do not hold it | reported at every version |

`TypeDescriptor::versions()`, `field_versions(&str)` and `value_versions(&str)` return the range of a type, a field and an enum value, and `former_fields()` and `former_values()` return what an org declared only at earlier supported versions.
