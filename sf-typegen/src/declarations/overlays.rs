//! The documentation overlays of [`DeclarationSources::with_overlays`](super::DeclarationSources::with_overlays):
//! hand-written doc comments for generated types and their fields, since the declarations
//! carry none.

use super::GenerationError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The overlay of one type: its description and its fields' descriptions by member name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub(super) struct TypeOverlay {
    /// The doc comment of the type.
    pub description: Option<String>,
    /// The doc comment of each field, by TypeScript member name.
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
}

/// Every overlay, by Salesforce type name.
pub(super) type Overlays = BTreeMap<String, TypeOverlay>;

/// Reads the overlays at `path`; none when `path` is `None`.
pub(super) fn read(path: Option<&Path>) -> Result<Overlays, GenerationError> {
    let Some(path) = path else {
        return Ok(Overlays::new());
    };
    let text = std::fs::read_to_string(path).map_err(|source| GenerationError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    toml_edit::de::from_str(&text).map_err(|source| GenerationError::Overlays {
        path: path.to_path_buf(),
        source,
    })
}
