//! The whole scratch org requirement table, read through the descriptors of the catalog and
//! compared with the two files it is generated from.
//!
//! Every component or settings type with a Salesforce name must state what the files say for
//! its name; every other descriptor must be
//! [`NotAComponent`](ScratchOrgRequirement::NotAComponent). A folder type, one that the
//! committed registry file gives a `folderContentType`, states what the files say for the type
//! whose components it holds, unless the files state the folder type's own name. The test reads
//! that rule from the registry file, not from the crate's own registry table.

mod registry_file;

use busbar_sf_types::descriptor::{catalog, ScratchOrgRequirement};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The JSON file `file` of `sf-typegen/schema`.
fn schema_file(file: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sf-typegen/schema")
        .join(file);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is JSON: {error}", path.display()))
}

/// The strings of the array `key` of `value`.
fn strings<'v>(value: &'v Value, key: &str) -> Vec<&'v str> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is an array"))
        .iter()
        .map(|item| item.as_str().expect("an item is a string"))
        .collect()
}

#[test]
fn every_descriptor_of_the_catalog_states_what_the_files_say() {
    let requirements = schema_file("type-requirements.json");
    let baseline_file = schema_file("baseline-types.json");
    let baseline: BTreeSet<&str> = strings(&baseline_file, "types")
        .into_iter()
        .chain(strings(&baseline_file, "settings"))
        .collect();
    let samples = requirements["types"]
        .as_object()
        .expect("types is an object");
    let folders = registry_file::folder_contents();
    assert!(!folders.is_empty(), "the registry file has folder types");

    // Counts of the four cases: baseline, sample, not stated, not a component.
    let mut counts = [0_usize; 4];
    for descriptor in catalog().types() {
        let actual = descriptor.scratch_org_requirement();
        let own_name = match descriptor.salesforce_name() {
            Some(name) if descriptor.kind().is_metadata_component() => name,
            _ => {
                assert_eq!(
                    actual,
                    ScratchOrgRequirement::NotAComponent,
                    "{} is of kind {:?} and has the Salesforce name {:?}",
                    descriptor.rust_name(),
                    descriptor.kind(),
                    descriptor.salesforce_name()
                );
                counts[3] += 1;
                continue;
            }
        };
        // The name the files are read under: that of the type a folder type holds, unless the
        // files state the folder type's own name.
        let stated = baseline.contains(own_name) || samples.contains_key(own_name);
        let name = match folders.get(own_name) {
            Some(content) if !stated => content.as_str(),
            _ => own_name,
        };
        if baseline.contains(name) {
            assert_eq!(actual, ScratchOrgRequirement::Baseline, "{name}");
            counts[0] += 1;
        } else if let Some(entry) = samples.get(name) {
            let features = strings(entry, "features");
            let settings = strings(entry, "settings");
            match actual {
                ScratchOrgRequirement::Sample(sample) => {
                    assert_eq!(sample.features(), features, "{name}: features");
                    assert_eq!(sample.settings(), settings, "{name}: settings");
                }
                other => panic!("{name} has {other:?}, and a sample definition was expected"),
            }
            counts[1] += 1;
        } else {
            assert_eq!(actual, ScratchOrgRequirement::NotStated, "{name}");
            counts[2] += 1;
        }
    }
    println!(
        "descriptors: {} baseline, {} sample, {} not stated, {} not a component",
        counts[0], counts[1], counts[2], counts[3]
    );
    for (case, count) in ["baseline", "sample", "not stated", "not a component"]
        .into_iter()
        .zip(counts)
    {
        assert!(count > 0, "no descriptor of the catalog is {case}");
    }
}
