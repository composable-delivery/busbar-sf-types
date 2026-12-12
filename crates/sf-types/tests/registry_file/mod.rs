//! The committed registry file, read with `serde_json` and not through the crate's own registry
//! table, for tests that state the rule for folder types from the file itself.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Pushes every type of the object `types`, and the types of each one's `children`, onto `into`.
fn collect<'file>(types: &'file Value, into: &mut Vec<&'file Value>) {
    let Some(types) = types.as_object() else {
        return;
    };
    for entry in types.values() {
        into.push(entry);
        collect(&entry["children"]["types"], into);
    }
}

/// The name of the type each folder type of the registry file holds, by the folder type's name.
///
/// A folder type is a type with a `folderContentType`, the id of the type whose components it
/// holds.
///
/// # Panics
///
/// Panics when the file cannot be read, or when a `folderContentType` is the id of no type.
pub fn folder_contents() -> BTreeMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sf-typegen/registry/source-deploy-retrieve/metadataRegistry.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    let file: Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is JSON: {error}", path.display()));
    let mut all = Vec::new();
    collect(&file["types"], &mut all);
    let names: BTreeMap<&str, &str> = all
        .iter()
        .filter_map(|entry| Some((entry["id"].as_str()?, entry["name"].as_str()?)))
        .collect();
    all.iter()
        .filter_map(|entry| {
            let id = entry["folderContentType"].as_str()?;
            let content = names
                .get(id)
                .unwrap_or_else(|| panic!("the folder content type {id} is a type of the file"));
            Some((entry["name"].as_str()?.to_owned(), (*content).to_owned()))
        })
        .collect()
}
