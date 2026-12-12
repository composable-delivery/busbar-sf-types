//! `OrgSupport` and the scratch org requirement table, against the committed baseline file.
//!
//! The baseline file, which the generator writes from the two answers of an org with no added
//! feature, names the types that org supports. An `OrgSupport` built from those names must
//! declare exactly the descriptors of the catalog that the table states as
//! [`Baseline`](ScratchOrgRequirement::Baseline). The rule for a folder type is stated on both
//! sides from the committed registry file: the describe of that org lists the type a folder
//! type holds and not the folder type, and the table gives the folder type the requirement of
//! the type it holds.

mod registry_file;

use busbar_sf_types::descriptor::{catalog, OrgSupport, ScratchOrgRequirement, Support};
use busbar_sf_types::metadata::metadata_api::{
    DescribeMetadataObject, DescribeMetadataResult, FileProperties,
};
use busbar_sf_types::temporal_value::TemporalValue;
use serde::Deserialize;
use std::collections::BTreeSet;

fn described(xml_name: &str) -> DescribeMetadataObject {
    DescribeMetadataObject {
        xml_name: xml_name.into(),
        ..DescribeMetadataObject::default()
    }
}

fn listed(full_name: &str) -> FileProperties {
    let date: TemporalValue = "2026-01-01".parse().expect("a calendar date");
    FileProperties {
        created_by_id: String::new(),
        created_by_name: String::new(),
        created_date: date.clone(),
        file_name: format!("settings/{full_name}.settings"),
        full_name: full_name.into(),
        id: String::new(),
        last_modified_by_id: String::new(),
        last_modified_by_name: String::new(),
        last_modified_date: date,
        manageable_state: None,
        namespace_prefix: None,
        r#type: "Settings".into(),
    }
}

#[derive(Deserialize)]
struct Baseline {
    types: BTreeSet<String>,
    settings: BTreeSet<String>,
}

#[test]
fn an_org_built_from_the_baseline_names_declares_exactly_the_baseline_types() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../sf-typegen/schema/baseline-types.json"
    );
    let text = std::fs::read_to_string(path).expect("the committed baseline file");
    let baseline: Baseline = serde_json::from_str(&text).expect("the baseline file's JSON");
    let describe = DescribeMetadataResult {
        metadata_objects: baseline.types.iter().map(|name| described(name)).collect(),
        ..DescribeMetadataResult::default()
    };
    let members: Vec<FileProperties> = baseline
        .settings
        .iter()
        .map(|name| {
            listed(
                name.strip_suffix("Settings")
                    .expect("a settings name ends in Settings"),
            )
        })
        .collect();
    let org = OrgSupport::new(&describe, &members);

    // The folder rule on the side of the table: a folder type has the requirement of the
    // type it holds, unless the baseline file lists the folder type's own name.
    let folders = registry_file::folder_contents();
    assert!(
        folders
            .keys()
            .all(|folder| !baseline.types.contains(folder) && !baseline.settings.contains(folder)),
        "the describe of the baseline org lists no folder type, which the folder rule is for"
    );
    let is_baseline =
        |name: &str| baseline.types.contains(name) || baseline.settings.contains(name);

    let differing: Vec<String> = catalog()
        .types()
        .iter()
        .filter(|descriptor| {
            let declared = org.of(descriptor) == Support::Declared;
            let expected = descriptor.kind().is_metadata_component()
                && descriptor.salesforce_name().is_some_and(|name| {
                    is_baseline(folders.get(name).map_or(name, String::as_str))
                });
            let requirement =
                descriptor.scratch_org_requirement() == ScratchOrgRequirement::Baseline;
            declared != expected || requirement != expected
        })
        .map(|descriptor| {
            format!(
                "{} ({:?}, {:?}) declared {:?}, requirement {:?}",
                descriptor.rust_name(),
                descriptor.salesforce_name(),
                descriptor.kind(),
                org.of(descriptor),
                descriptor.scratch_org_requirement()
            )
        })
        .collect();
    assert!(differing.is_empty(), "differing: {differing:#?}");
}
