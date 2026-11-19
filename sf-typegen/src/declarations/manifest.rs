//! The rewrite of the generated crate's `[features]` table, with `toml_edit` so every byte
//! the generator does not own is kept.

use super::GenerationError;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use toml_edit::{Array, DocumentMut, Item, Table};

/// Reads the manifest at `path`.
pub(super) fn read(path: &Path) -> Result<DocumentMut, GenerationError> {
    let text = std::fs::read_to_string(path).map_err(|source| GenerationError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    text.parse().map_err(|source| GenerationError::Manifest {
        path: path.to_path_buf(),
        source,
    })
}

/// `document` with each owned entry of `[features]` set to `features`: an existing entry
/// keeps its place and its key's text, a new one is appended in name order.
pub(super) fn with_features(
    mut document: DocumentMut,
    features: &BTreeMap<String, BTreeSet<String>>,
) -> String {
    if !document.contains_table("features") {
        document.insert("features", Item::Table(Table::new()));
    }
    if let Some(table) = document.get_mut("features").and_then(Item::as_table_mut) {
        for (name, enabled) in features {
            let array: Array = enabled.iter().map(String::as_str).collect();
            let unchanged = table
                .get(name)
                .and_then(Item::as_array)
                .is_some_and(|existing| {
                    existing.iter().map(|v| v.as_str()).collect::<Vec<_>>()
                        == array.iter().map(|v| v.as_str()).collect::<Vec<_>>()
                });
            if unchanged {
                continue;
            }
            match table.get_mut(name).and_then(Item::as_value_mut) {
                Some(value) => {
                    let decor = value.decor().clone();
                    *value = array.into();
                    *value.decor_mut() = decor;
                }
                None => {
                    table.insert(name, toml_edit::value(array));
                }
            }
        }
    }
    document.to_string()
}
