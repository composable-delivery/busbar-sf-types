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
busbar-sf-types = { version = "0.0.2", features = ["api-versions", "dyn-component", "packaging", "integration", "flows", "automation"] }
```

`dyn-component` is needed only for the parse by name. `packaging` holds the `Package` type that reads `package.xml`, and `integration`, `flows` and `automation` hold the three types checked here. The bundle `metadata-etl` enables `api-versions` with every type.

The code is from `examples/api_versions.rs`, which checks three documents an org returned at 68.0:

```text
cargo run -p busbar-sf-types --example api_versions --features api-versions,dyn-component,packaging,integration,flows,automation
```

<!-- example: crates/sf-types/examples/api_versions.rs#imports -->
```rust
use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
use busbar_sf_types::dyn_component::{parse_component_at, ParseComponentError};
use busbar_sf_types::metadata::integration::ConnectedApp;
use busbar_sf_types::packaging::packages::Package;
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::SUPPORTED_API_VERSIONS;
```

## Take the version a package states

`ApiVersion` reads the text `package.xml` holds, such as `68.0`. It refuses `68`.

<!-- example: crates/sf-types/examples/api_versions.rs#version -->
```rust
// The version a package states, from its package.xml.
let manifest = Package::from_metadata_xml(&retrieved("68.0", "package.xml")?)?;
let stated: ApiVersion = manifest.version.parse()?;
assert_eq!(stated, ApiVersion::new(68));
```

## Check the files at a version

`parse_component_at` is `parse_component` with the checks made as the version given. It takes the type's name and the document:

<!-- example: crates/sf-types/examples/api_versions.rs#check-package -->
```rust
/// What the files of a package hold that is not declared at `version`, one line each.
fn check(
    files: &[(&str, String)],
    version: ApiVersion,
) -> Result<Vec<String>, ParseComponentError> {
    let mut findings = Vec::new();
    for (type_name, xml) in files {
        match parse_component_at(type_name, version, xml) {
            Ok(_) => {}
            Err(ParseComponentError::Undeclared(elements)) => {
                for element in elements {
                    let declared = element
                        .declared_in()
                        .map_or_else(|| "no version".to_owned(), |range| range.to_string());
                    findings.push(format!("{}: declared in {declared}", element.path()));
                }
            }
            Err(other) => return Err(other),
        }
    }
    Ok(findings)
}
```

For a package bound for an org at 67.0:

<!-- example: crates/sf-types/examples/api_versions.rs#older-org -->
```rust
let findings = check(&files, ApiVersion::new(67))?;
assert!(findings
    .iter()
    .any(|finding| finding.starts_with("ConnectedApp/oauthConfig/isDPopEnabled")));
```

The connected app holds elements that an org is known to declare only at 68.0.

The message of `ParseComponentError::Undeclared` names the version checked and, after each path, the versions known to declare it:

```text
the document holds elements or attributes the type does not declare at 67.0: ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)
```

## Report the undeclared elements of one type

When you know the type, `descriptor::undeclared_elements_at` needs no `dyn-component`:

<!-- example: crates/sf-types/examples/api_versions.rs#elements -->
```rust
let version = ApiVersion::new(66);
let undeclared = undeclared_elements_at(ConnectedApp::DESCRIPTOR, version, &files[0].1)?;
let dpop = undeclared
    .iter()
    .find(|element| element.path() == "ConnectedApp/oauthConfig/isDPopEnabled")
    .expect("an org at 66.0 declares no isDPopEnabled");
assert_eq!(dpop.version(), version);
assert!(!dpop
    .declared_in()
    .expect("a later version declares it")
    .contains(version));
```

`declared_in()` returns the versions known to declare what was reported, or `None` when no supported version declares it. `descriptor::undeclared_values_at` makes the same check of enum values.

## See what each version refuses

<!-- example: crates/sf-types/examples/api_versions.rs#each-version -->
```rust
for text in ["66.0", "67.0", "68.0"] {
    let version: ApiVersion = text.parse()?;
    println!("at {version}: {} findings", check(&files, version)?.len());
}
```

## A version outside the supported ones

A check as a version outside `SUPPORTED_API_VERSIONS` is refused with `ParseComponentError::UnsupportedApiVersion`, or `XmlError::UnsupportedApiVersion` from the functions of `descriptor`:

<!-- example: crates/sf-types/examples/api_versions.rs#unsupported -->
```rust
let Err(ParseComponentError::UnsupportedApiVersion(error)) = check(&files, ApiVersion::new(58))
else {
    panic!("58.0 is not a supported version");
};
assert_eq!(error.version(), ApiVersion::new(58));
assert_eq!(error.supported(), SUPPORTED_API_VERSIONS);
```

## What a check at an earlier version accepts

A check as an earlier version accepts what the types declare, less what an org is known not to declare at that version.

| A type, field or enum value | At an earlier supported version |
|---|---|
| has no known range of versions | accepted. Most have none |
| has a range that contains the version | accepted |
| has a range that does not contain the version | reported, with the range as `declared_in()` |
| was declared by an org only at earlier versions, so the types do not hold it | reported at every version |

The history covers little. It gives a range to 79 types and to 202 fields of 88 types, and to no enum value, so `undeclared_values_at` refuses what `undeclared_values` refuses. It was taken from the `describeMetadata` and `describeValueType` replies of one org, so differences between editions and licences are not in it. The ranges are those replies, corrected where a retrieve shows the type. A reply can omit a type that an org does declare, so a range can refuse a valid document: report a document refused at the version it was retrieved at. A clean check does not mean the deploy will succeed.

Four fields that an org declared only at earlier versions are refused at every version, those versions included: `AnalyticsVizField.positional`, `BotVersion.aiAgentFieldLevelRecordAccesses`, `EmbdMsgChannelInvitationCondition.embeddedServiceMessagingChannel` and `PricingRecipe.businessVertical`.

`TypeDescriptor::versions()`, `field_versions(&str)` and `value_versions(&str)` return the range of a type, a field and an enum value, and `former_fields()` and `former_values()` return what an org declared only at earlier supported versions.
