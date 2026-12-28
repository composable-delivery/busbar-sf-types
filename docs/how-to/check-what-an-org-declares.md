---
title: Check what an org does not declare
description: Compare the types of a package with one org's describeMetadata result and settings list, before deploying.
---

# Check what an org does not declare

`descriptor::OrgSupport` takes the results of two Metadata API calls to one org, `describeMetadata` and `listMetadata` for the type `Settings`, and states for a type whether the org declares it. Use it to name the types of a package that a target org does not have, before a deploy.

The crate calls no org. You make the two calls and give it the results.

## Enable the features

`OrgSupport` needs `metadata_api` and `registry`. It judges only types that are compiled in, so enable the [category features](./choose-features.md) of the types your package holds. This set covers the manifest of the whole example:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = [
    "metadata_api", "registry",
    "apex", "automation", "custommetadata", "integration", "objects", "reports", "settings",
] }
serde_json = "1"
```

`all-types` compiles every metadata type, at a much higher build cost.

## Read the org's results

Here the two results are JSON with the field names of the Metadata API result types, cut down to what the check reads: `xmlName` and `childXmlNames` of each described object, and `fullName` of each settings component. A settings component also needs its two dates to be read.

<!-- example: crates/sf-types/examples/descriptor_and_org_support.rs#org-results -->
```rust
use busbar_sf_types::descriptor::{Described, OrgSupport, Support};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::metadata_api::{DescribeMetadataResult, FileProperties};
use busbar_sf_types::metadata::reports::{DashboardFolder, Report, ReportFolder};

// The result of `describeMetadata`, cut down to what this check needs.
let describe: DescribeMetadataResult = serde_json::from_str(
    r#"{"metadataObjects": [
        {"xmlName": "ApexClass"},
        {"xmlName": "ApexTestSuite"},
        {"xmlName": "ApexTrigger"},
        {"xmlName": "CustomMetadata"},
        {"xmlName": "Dashboard"},
        {"xmlName": "CustomObject", "childXmlNames": ["CustomField", "ListView"]},
        {"xmlName": "Workflow", "childXmlNames": ["WorkflowAlert", "WorkflowRule"]}
    ]}"#,
)
.expect("a describeMetadata result");
// The result of `listMetadata` for the type `Settings`.
let settings: Vec<FileProperties> = serde_json::from_str(
    r#"[{"fullName": "Security", "type": "Settings",
         "createdDate": "2026-01-01", "lastModifiedDate": "2026-01-01"}]"#,
)
.expect("a listMetadata result");

let org = OrgSupport::new(&describe, &settings);

assert_eq!(org.of(ApexClass::DESCRIPTOR), Support::Declared);
assert_eq!(org.of(Report::DESCRIPTOR), Support::NotDeclared);
// A folder type is judged by the type its folders hold: the describe lists `Dashboard`
// and not `DashboardFolder`, and it lists no `Report`.
assert_eq!(org.of(DashboardFolder::DESCRIPTOR), Support::Declared);
assert_eq!(org.of(ReportFolder::DESCRIPTOR), Support::NotDeclared);
```

A folder type such as `ReportFolder` is judged by the type its folders hold, because a describe lists `Report` and not `ReportFolder`.

## Check a manifest

`not_declared` takes descriptors and returns the Salesforce names the org does not declare, sorted and without repeats. This function looks up each name of a `package.xml` in the catalog. A settings type appears in a manifest as a member of `Settings`, so it is found by its `settings_member`.

<!-- example: crates/sf-types/examples/descriptor_and_org_support.rs#check-manifest -->
```rust
/// Returns the types of `manifest` that `org` does not declare, and the manifest entries that
/// name no type compiled into this build.
fn check_manifest(
    org: &busbar_sf_types::descriptor::OrgSupport,
    manifest: &busbar_sf_types::packaging::packages::Package,
) -> (Vec<&'static str>, Vec<String>) {
    use busbar_sf_types::descriptor::{catalog, TypeDescriptor, TypeKind};

    let catalog = catalog();
    let mut types: Vec<&'static TypeDescriptor> = Vec::new();
    let mut unknown = Vec::new();
    for entry in &manifest.types {
        if entry.name == "Settings" {
            // A manifest names every settings type as a member of `Settings`.
            for member in &entry.members {
                // `*` names no one settings type, so it is not judged.
                if member == "*" {
                    continue;
                }
                match catalog.types().iter().copied().find(|descriptor| {
                    descriptor.kind() == TypeKind::Settings
                        && descriptor.settings_member() == Some(member.as_str())
                }) {
                    Some(descriptor) => types.push(descriptor),
                    None => unknown.push(format!("Settings:{member}")),
                }
            }
        } else {
            // Two Rust types can share one Salesforce name; take those that are components.
            let before = types.len();
            types.extend(
                catalog
                    .types_named(&entry.name)
                    .filter(|descriptor| descriptor.kind().is_metadata_component()),
            );
            if types.len() == before {
                unknown.push(entry.name.clone());
            }
        }
    }
    (org.not_declared(types), unknown)
}
```

Read the manifest with `Package::from_metadata_xml`, from `busbar_sf_types::packaging::packages`. The whole program is [`examples/descriptor_and_org_support.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/descriptor_and_org_support.rs).

Treat the second list as a failure too. A name the build does not hold was not judged, and `not_declared` cannot report it.

## Look up one type

The catalog states each compiled-in type's kind, feature, module and fields.

<!-- example: crates/sf-types/examples/descriptor_and_org_support.rs#describe-a-type -->
```rust
use busbar_sf_types::descriptor::{catalog, Multiplicity, TypeKind};

let report = catalog()
    .types_named("Report")
    .find(|descriptor| descriptor.kind() == TypeKind::MetadataComponent)
    .expect("the `reports` feature compiles Report");
assert_eq!(report.feature(), "reports");

let columns = report.field("columns").expect("a report has columns");
assert_eq!(columns.multiplicity(), Multiplicity::List);
assert!(report.field("colour").is_none());
```

## What the answer does not say

- `Declared` does not mean that a deploy succeeds. Only type names are matched. Fields, API versions, dependencies, limits and user permissions are not read.
- A `*` member of `Settings` is not judged: the check skips it, so it says nothing about which settings types the source holds or the org declares.
- With an empty settings list, every settings type is `NotDeclared`. A settings type that has no `settings_member` is always `NotDeclared`.
- A nested value type, an enum or a Tooling record is `NotAComponent`, and `not_declared` leaves it out.
- `Support` is `#[non_exhaustive]`, so a `match` on it needs a wildcard arm.
- The descriptor API is new in 0.0.2.

To find the scratch org features that would add a missing type, see [Find the scratch org features your metadata needs](./find-scratch-org-requirements.md).
