//! [`FeatureDescriptor`].

use serde::Serialize;

/// The description of one entry of the crate's Cargo `[features]` table: its name, the
/// features it enables, and whether this build enabled it.
///
/// A [`Catalog`](super::Catalog) lists the entries the generator writes. Each module (see [`ModuleDescriptor`]) has a
/// feature, which enables `common` and the features of the modules its types refer to.
/// Because nested types and enums are placed beside the components that use them, a category
/// feature enables another only where one of its components, or one of its types that no
/// component uses (such as `DeployResult`), reaches a component of the other, directly or
/// through nested types (`apex` enables `packaging` for `PackageVersion`); a cross-category
/// feature, such as `api_schema_types`, enables what its fields hold, and `common` enables
/// nothing. Should modules ever refer to each other in a cycle, they share one feature named by their features' names in ascending order
/// joined with `+` (`apex+flows`), and each old name stays as a feature that enables only the
/// shared one (`apex = ["apex+flows"]`); the current inputs give no such cycle.
///
/// [`ModuleDescriptor`]: super::ModuleDescriptor
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FeatureDescriptor {
    pub(crate) name: &'static str,
    pub(crate) enables: &'static [&'static str],
    pub(crate) enabled: bool,
}

impl FeatureDescriptor {
    /// Returns the feature's name, such as `apex`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the names of the features this feature enables, in ascending order.
    ///
    /// Only features are listed: an optional dependency the feature enables (`dep:schemars`)
    /// is not.
    #[must_use]
    pub const fn enables(&self) -> &'static [&'static str] {
        self.enables
    }

    /// Returns whether this build of the crate has the feature enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}
