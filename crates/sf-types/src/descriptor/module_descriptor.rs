//! [`ModuleDescriptor`].

use serde::Serialize;

/// The description of one generated module: its path and the Cargo feature that compiles it in.
///
/// Every generated module is described, whether its feature is enabled or not. A module is
/// one of four kinds:
///
/// - a category's module, such as `metadata::apex` or `metadata::metadata_api`: the
///   category's metadata components, settings types and Tooling records, the types no
///   component uses and nothing else refers to (such as `DeployResult`), and the nested types
///   and enums that only those use, or that hold only that category's components;
/// - `uncategorized`: the components no category matches, and what only they use; the
///   committed crate has no such component, so it has no such module;
/// - `common`, enabled by every feature: the nested types, enums and bases that two or more
///   categories use and that hold no component; nothing in `common` refers to a type outside
///   it;
/// - a cross-category module: an index ([`TypeKind::Index`](super::TypeKind::Index)), such
///   as `cross_category::api_schema_types`, alone, enabled only by `all-types`; or a nested type
///   that holds components of several categories none of which uses it, with what only it
///   uses, enabled by the categories that use it. Its feature enables the features its
///   types need.
///
/// Because types are placed by use, a type moves when a component of another category starts
/// to use it, or when it starts to hold one. Find a type by its Salesforce name through
/// [`Catalog::types_named`](super::Catalog::types_named), or name it at the crate root, where
/// every type is re-exported; its module path is not stable across releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ModuleDescriptor {
    pub(crate) path: &'static str,
    pub(crate) feature: &'static str,
}

impl ModuleDescriptor {
    /// Returns the module's path inside the crate, such as `metadata::apex`.
    #[must_use]
    pub const fn path(&self) -> &'static str {
        self.path
    }

    /// Returns the name of the Cargo feature the module's items are gated on, such as `apex`.
    #[must_use]
    pub const fn feature(&self) -> &'static str {
        self.feature
    }
}
