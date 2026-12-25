//! Check a package against what one org declares, before deploying it.
//!
//! The example looks a type up in the descriptor catalog, builds an `OrgSupport` from the
//! results of `describeMetadata` and `listMetadata(Settings)` (given here as data: no org is
//! called), and names the types of a `package.xml` that the org does not declare.
//!
//! ```sh
//! cargo run -p busbar-sf-types --example descriptor_and_org_support --features metadata_api,registry,apex,automation,custommetadata,integration,objects,reports,settings
//! ```
//!
//! The manifest is read from `tests/fixtures/built/package.xml`. The fixtures are a git
//! submodule and are not part of the published package, so run this in a checkout with
//! `git submodule update --init`.
//!
//! Limits:
//!
//! - `OrgSupport` matches type names only. It does not check fields, API versions,
//!   dependencies, limits or permissions, so `Declared` does not mean that a deploy succeeds.
//! - The catalog holds only the types whose Cargo feature is enabled. A manifest name outside
//!   them is reported as unknown, not judged.

use busbar_sf_types::descriptor::OrgSupport;
use busbar_sf_types::packaging::packages::{Package, PackageTypeMembers};
use busbar_sf_types::traits::XmlSerializable;

// region: check-manifest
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
// endregion

fn describe_a_type() {
    // region: describe-a-type
    use busbar_sf_types::descriptor::{catalog, Multiplicity, TypeKind};

    let report = catalog()
        .types_named("Report")
        .find(|descriptor| descriptor.kind() == TypeKind::MetadataComponent)
        .expect("the `reports` feature compiles Report");
    assert_eq!(report.feature(), "reports");

    let columns = report.field("columns").expect("a report has columns");
    assert_eq!(columns.multiplicity(), Multiplicity::List);
    assert!(report.field("colour").is_none());
    // endregion
    println!(
        "Report: module {}, feature {}, {} fields",
        report.module(),
        report.feature(),
        report.fields().len()
    );
}

fn read_org() -> OrgSupport {
    // region: org-results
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
    // endregion
    org
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    describe_a_type();
    let org = read_org();

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/built/package.xml"
    );
    let mut manifest = Package::from_metadata_xml(&std::fs::read_to_string(path)?)?;
    // The fixture manifest has no settings, so add two.
    manifest.types.push(PackageTypeMembers {
        name: "Settings".into(),
        members: vec!["Security".into(), "Forecasting".into()],
    });

    let (not_declared, unknown) = check_manifest(&org, &manifest);
    assert!(unknown.is_empty(), "not compiled in: {unknown:?}");
    assert_eq!(
        not_declared,
        ["ConnectedApp", "ForecastingSettings", "Report"]
    );

    println!("manifest entries: {}", manifest.types.len());
    println!("not declared by the org: {}", not_declared.join(", "));
    Ok(())
}
