//! The documentation overlays of [`DeclarationSources::with_overlays`](super::DeclarationSources::with_overlays):
//! hand-written doc comments for generated types and their fields, since the declarations
//! carry none.

use super::model::GenType;
use super::{GenerationError, TypeKind};
use crate::documentation_pages::DocumentationPages;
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

/// What the doc comments of the generated types are written from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Documentation<'a> {
    /// The hand-written overlays.
    pub overlays: &'a Overlays,
    /// The pages of Salesforce's documentation, if the sources have them.
    pub pages: Option<&'a DocumentationPages>,
}

impl<'a> Documentation<'a> {
    /// Returns the overlay of `t`, if it has one.
    pub fn overlay(&self, t: &GenType) -> Option<&'a TypeOverlay> {
        self.overlays.get(t.salesforce_name.as_deref()?)
    }

    /// Returns the paragraphs of the doc comment of `t`, by the rule of
    /// [`DeclarationSources::with_documentation_pages`](super::DeclarationSources::with_documentation_pages);
    /// none for a type with neither a description nor a page.
    pub fn paragraphs(&self, t: &GenType) -> Vec<String> {
        let description = self
            .overlay(t)
            .and_then(|overlay| overlay.description.clone());
        let Some((pages, url)) = self.page(t) else {
            return description.into_iter().collect();
        };
        let name = t.salesforce_name.as_deref().unwrap_or(&t.rust_name);
        vec![
            description.unwrap_or_else(|| format!("The Metadata API type `{name}`.")),
            format!("Salesforce documents it in the [{}]({url}).", pages.guide()),
        ]
    }

    /// Returns the pages and the URL of the page of `t`, when `t` is a type of the Metadata
    /// API that has a page.
    fn page(&self, t: &GenType) -> Option<(&'a DocumentationPages, &'a str)> {
        if matches!(t.kind, TypeKind::ToolingRecord | TypeKind::Index) {
            return None;
        }
        let pages = self.pages?;
        let url = pages.url(t.salesforce_name.as_deref()?)?;
        Some((pages, url))
    }
}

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
