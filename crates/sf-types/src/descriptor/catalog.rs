//! [`Catalog`], the description of everything this build of the crate compiled in.

use super::{FeatureDescriptor, ModuleDescriptor, TypeDescriptor};
use serde::Serialize;

/// The descriptors of every type compiled into this build, with every module and feature of
/// the crate.
///
/// [`types`](Self::types) holds only the types whose feature this build enabled: the
/// descriptor of a type whose feature is off is not compiled in and cannot be found.
/// [`modules`](Self::modules) and [`features`](Self::features) describe the whole crate,
/// enabled or not.
///
/// The catalog serializes as one JSON document holding all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Catalog {
    pub(crate) types: &'static [&'static TypeDescriptor],
    pub(crate) modules: &'static [ModuleDescriptor],
    pub(crate) features: &'static [FeatureDescriptor],
}

/// Returns the [`Catalog`] of this build of the crate.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// let catalog = busbar_sf_types::descriptor::catalog();
/// let components = catalog
///     .types()
///     .iter()
///     .filter(|t| t.kind().is_metadata_component())
///     .count();
/// assert!(components > 0);
/// let apex_class = catalog.types_named("ApexClass").next().expect("ApexClass is compiled in");
/// assert_eq!(apex_class.feature(), "apex");
/// assert!(serde_json::to_string_pretty(&catalog)?.contains("\"ApexClass\""));
/// # }
/// # Ok::<(), serde_json::Error>(())
/// ```
#[must_use]
pub fn catalog() -> Catalog {
    crate::descriptor_table::CATALOG
}

impl Catalog {
    /// Returns the descriptor of every type compiled in, ordered by Salesforce name (types
    /// without one first), then module, then Rust name.
    #[must_use]
    pub const fn types(&self) -> &'static [&'static TypeDescriptor] {
        self.types
    }

    /// Returns every generated module, compiled in or not, ordered by path.
    #[must_use]
    pub const fn modules(&self) -> &'static [ModuleDescriptor] {
        self.modules
    }

    /// Returns the entries of the crate's `[features]` table that the generator writes, ordered
    /// by name: the categories, `all-types`, `api-versions` and `scratch-org-requirements`.
    /// A feature written by hand, such as `full` or `registry`, is not listed.
    #[must_use]
    pub const fn features(&self) -> &'static [FeatureDescriptor] {
        self.features
    }

    /// Returns the compiled-in types whose Salesforce name is `salesforce_name`.
    ///
    /// A name usually names one type. Two declaration sources can declare the same name
    /// (a Metadata API type and a packaging record, say), in which case each is returned, in
    /// module order. A type whose feature is off is never returned.
    pub fn types_named(
        &self,
        salesforce_name: &str,
    ) -> impl Iterator<Item = &'static TypeDescriptor> {
        let types = self.types;
        let start = types.partition_point(|t| t.salesforce_name() < Some(salesforce_name));
        let end = types.partition_point(|t| t.salesforce_name() <= Some(salesforce_name));
        types[start..end].iter().copied()
    }

    /// Returns the module whose path is `path`, such as `metadata::apex`.
    #[must_use]
    pub fn module(&self, path: &str) -> Option<&'static ModuleDescriptor> {
        let modules = self.modules;
        modules
            .binary_search_by(|module| module.path().cmp(path))
            .ok()
            .map(|index| &modules[index])
    }

    /// Returns the feature named `name`, such as `apex`.
    #[must_use]
    pub fn feature(&self, name: &str) -> Option<&'static FeatureDescriptor> {
        let features = self.features;
        features
            .binary_search_by(|feature| feature.name().cmp(name))
            .ok()
            .map(|index| &features[index])
    }
}
