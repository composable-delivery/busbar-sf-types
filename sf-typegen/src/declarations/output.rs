//! [`OutputCrate`]: where a generation writes.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where [`DeclarationSources::generate`](super::DeclarationSources::generate) writes: the
/// generated crate's source directory and, optionally, its Cargo manifest.
///
/// When a manifest is given, the generator rewrites the lines between the two marker comments
/// [`GENERATED_FEATURES_BEGIN`](super::GENERATED_FEATURES_BEGIN) and
/// [`GENERATED_FEATURES_END`](super::GENERATED_FEATURES_END) of its `[features]` table, and
/// keeps the rest of the file, comments included, as it is. Without one, the table is only
/// returned, as [`Generation::features`](super::Generation::features).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputCrate {
    source_dir: PathBuf,
    manifest: Option<PathBuf>,
}

impl OutputCrate {
    /// Creates an output that writes Rust modules under `source_dir` (the crate's `src`) and
    /// leaves any manifest alone.
    #[must_use]
    pub fn new(source_dir: impl Into<PathBuf>) -> Self {
        Self {
            source_dir: source_dir.into(),
            manifest: None,
        }
    }

    /// Also rewrites the `[features]` table of the manifest at `manifest` (the crate's
    /// `Cargo.toml`).
    #[must_use]
    pub fn with_manifest(mut self, manifest: impl Into<PathBuf>) -> Self {
        self.manifest = Some(manifest.into());
        self
    }

    /// Returns the directory the Rust modules are written under.
    #[must_use]
    pub fn source_dir(&self) -> &Path {
        &self.source_dir
    }

    /// Returns the manifest whose `[features]` table is rewritten, if any.
    #[must_use]
    pub fn manifest(&self) -> Option<&Path> {
        self.manifest.as_deref()
    }
}
