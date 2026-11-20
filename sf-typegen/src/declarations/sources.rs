//! [`DeclarationSources`]: the set of packages one generation reads.

use super::{DeclarationSource, PackageName};
use crate::registry::RegistryFile;

/// The packages one generation reads, at most one per [`PackageName`].
///
/// # How a name resolves
///
/// A declaration in file `F` that names a type `T` (as a field's type or an intersection
/// operand) resolves by TypeScript's scoping rule, never by searching other packages for the
/// name:
///
/// 1. `F`'s own top-level declaration of `T`.
/// 2. The declaration that an `import` in `F` binds to `T` (`import { T }`,
///    `import { U as T }`, `import type { T }`). A relative specifier (`./x`, `../x`) resolves
///    against `F`'s directory by TypeScript's file lookup; a specifier that starts with the
///    name of a source in the set resolves in that source (see [`DeclarationSource`]); an
///    `export { T } from` or `export * from` in the imported file is followed.
/// 3. A declaration of `T` in a global script of any source: a file with no top-level
///    `import` or `export`.
///
/// What is left is a stated result. A specifier that names no source in the set is outside
/// the inputs, and a field whose type it provides is reported
/// [`NotDeclared`](super::UnresolvedReason::NotDeclared); so is a name found by none of the
/// three steps. A name declared by two global scripts is
/// [`AmbiguousReference`](super::GenerationError::AmbiguousReference). An import that a
/// source in the set should provide but does not is
/// [`UnresolvedImport`](super::GenerationError::UnresolvedImport) or
/// [`NotExported`](super::GenerationError::NotExported).
///
/// # What a declaration becomes
///
/// - An `interface`, or a `type` whose right side is an object type or an intersection of
///   named types and object types, is a struct; the named operands and `extends` types are
///   its bases, whose fields it holds.
/// - A `type` that is a string literal or a union of string literals (apart from `null` and
///   `undefined`) is an enum.
/// - A `type A = B` whose `B` resolves to a declared struct (`DashboardFolder = Folder`) is
///   its own struct `A`, exactly as if declared `B & {}`: it has its own Salesforce name and
///   descriptor, with `B` in its bases and `B`'s fields; its kind follows the rule of
///   [`TypeKind`](super::TypeKind) (so `DashboardFolder` is a component, because its bases
///   reach `Metadata` and it is not in
///   [`ABSTRACT_METADATA_BASES`](crate::categories::ABSTRACT_METADATA_BASES)); and it is
///   placed and gated by its own category. A field typed `A` refers to `A`, not to `B`. It is
///   never a Rust `type` alias and never dropped.
/// - Every other `type A = …` generates no type of its own, and a field typed `A` is typed by
///   what `A` stands for: an alias of an enum is that enum, an alias of `string`, `boolean`
///   or `number` is that scalar (`ID = string` gives `String`), an alias of a declaration
///   outside the inputs is [`NotDeclared`](super::UnresolvedReason::NotDeclared)
///   (`PackageSaveResult = SaveResult` from `@jsforce/jsforce-node`), and an alias of any
///   other union is [`Union`](super::UnresolvedReason::Union). An intersection with an
///   operand that is neither a named type nor an object type generates no type.
/// - A generic `interface` or `type` generates no type; a field that names it is
///   [`Generic`](super::UnresolvedReason::Generic).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationSources {
    sources: Vec<DeclarationSource>,
    overlays: Option<std::path::PathBuf>,
    registry: Option<RegistryFile>,
}

impl DeclarationSources {
    /// Creates the set of `sources`.
    ///
    /// # Errors
    ///
    /// Returns [`DuplicatePackageError`] when two sources have the same package name.
    pub fn new(
        sources: impl IntoIterator<Item = DeclarationSource>,
    ) -> Result<Self, DuplicatePackageError> {
        let sources: Vec<DeclarationSource> = sources.into_iter().collect();
        let mut seen = std::collections::BTreeSet::new();
        for source in &sources {
            if !seen.insert(source.package()) {
                return Err(DuplicatePackageError {
                    package: source.package().clone(),
                });
            }
        }
        Ok(Self {
            sources,
            overlays: None,
            registry: None,
        })
    }

    /// The same set, with the metadata registry of Salesforce's source-deploy-retrieve library,
    /// whose child types make document types of the generated crate.
    ///
    /// In the source format a child type of a registry type is a file of its own: each
    /// `CustomFieldTranslation` of a `CustomObjectTranslation` is a `*.fieldTranslation-meta.xml`
    /// file whose root element is `CustomFieldTranslation`. For each child type `C` of a registry
    /// type `P`, at any nesting depth:
    ///
    /// 1. `E` is `C`'s `xmlElementName`, or else its `directoryName`.
    /// 2. `T` is the generated struct that the field of `P`'s generated type with the wire name
    ///    `E` holds. `P`'s generated type is the one metadata component or settings type named
    ///    `P`; for a `P` that is itself a child, the type its own field found.
    /// 3. When `T` is not already parsed under the name of `C`, it becomes a document type
    ///    named for `C`. It implements `MetadataType` with `METADATA_TYPE_NAME` the name of `C`
    ///    and an `api_name` that returns the field named by `C`'s `uniqueIdElement` when that
    ///    field is a string, else `None`; the generated parser table has an arm for the name
    ///    that gives the type's descriptor with its parser. `T` keeps its
    ///    [`TypeKind`](super::TypeKind).
    ///
    /// A child type is left out, and listed in [`Generation::unparsed_children`], when `P`,
    /// the field or `T` is not found, when `T` is an enum, when `T` is already parsed under
    /// another name, when two children would make `T` a document type under two names, or when
    /// another type is already parsed under the name of `C`.
    ///
    /// Without a registry no document type is generated.
    #[must_use]
    pub fn with_registry(mut self, registry: RegistryFile) -> Self {
        self.registry = Some(registry);
        self
    }

    /// Returns the registry, if the set has one.
    #[must_use]
    pub fn registry(&self) -> Option<&RegistryFile> {
        self.registry.as_ref()
    }

    /// The same set, with the documentation overlays in the TOML file at `path`: a table per
    /// Salesforce type name, whose `description` becomes the doc comment of the generated type
    /// and whose `fields` table maps a member's name to the doc comment of its field.
    ///
    /// ```toml
    /// [CustomObject]
    /// description = "Represents a custom object or standard object configuration."
    /// [CustomObject.fields]
    /// label = "The label of the object as it appears in the UI."
    /// ```
    #[must_use]
    pub fn with_overlays(mut self, path: impl Into<std::path::PathBuf>) -> Self {
        self.overlays = Some(path.into());
        self
    }

    /// Returns the path of the documentation overlays, if the set has one.
    #[must_use]
    pub fn overlays(&self) -> Option<&std::path::Path> {
        self.overlays.as_deref()
    }

    /// Returns the sources, in the order given.
    pub fn iter(&self) -> std::slice::Iter<'_, DeclarationSource> {
        self.sources.iter()
    }

    /// Returns the source of `package`, if the set has one.
    #[must_use]
    pub fn get(&self, package: &PackageName) -> Option<&DeclarationSource> {
        self.sources
            .iter()
            .find(|source| source.package() == package)
    }
}

impl<'set> IntoIterator for &'set DeclarationSources {
    type Item = &'set DeclarationSource;
    type IntoIter = std::slice::Iter<'set, DeclarationSource>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The error of [`DeclarationSources::new`]: two sources have the same package name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("two declaration sources are named {package}")]
pub struct DuplicatePackageError {
    /// The package name given twice.
    pub package: PackageName,
}
