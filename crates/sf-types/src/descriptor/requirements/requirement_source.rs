//! [`RequirementSource`] and the functions that list the sources of the requirement table.

use crate::requirement_table;
use serde::Serialize;

/// The API version and the label of one source of the requirement table.
///
/// The table is written from two files: the pages of the Metadata Coverage Report, which hold
/// the sample definitions ([`requirement_sources`]), and the answers of one scratch org that
/// has no added feature, which hold the baseline ([`baseline_sources`]). Each source is stated
/// as the API version and the label it was given when it was read, and the two files need not
/// be of the same version.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{baseline_sources, requirement_sources};
///
/// for source in requirement_sources().iter().chain(baseline_sources()) {
///     println!("{}: {}", source.api_version(), source.label());
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct RequirementSource {
    api_version: &'static str,
    label: &'static str,
}

impl RequirementSource {
    /// The source labelled `label`, of the API version `api_version`.
    pub(crate) const fn new(api_version: &'static str, label: &'static str) -> Self {
        Self { api_version, label }
    }

    /// Returns the API version of the source, such as `68.0`, as text because the `ApiVersion`
    /// type exists only with the `api-versions` feature.
    #[must_use]
    pub const fn api_version(&self) -> &'static str {
        self.api_version
    }

    /// Returns the label the source was given.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        self.label
    }
}

/// Returns the pages of the Metadata Coverage Report that the sample definitions of the
/// requirement table were read from, in the order they were read.
///
/// The slice is empty when the generator had no requirements file or no baseline file, and
/// then the table lists no type, and every component or settings type is
/// [`NotStated`](super::ScratchOrgRequirement::NotStated).
#[must_use]
pub fn requirement_sources() -> &'static [RequirementSource] {
    requirement_table::REQUIREMENT_SOURCES
}

/// Returns the orgs that the baseline of the requirement table was read from, in the order
/// they were read.
///
/// The slice is empty when the generator had no requirements file or no baseline file.
#[must_use]
pub fn baseline_sources() -> &'static [RequirementSource] {
    requirement_table::BASELINE_SOURCES
}
