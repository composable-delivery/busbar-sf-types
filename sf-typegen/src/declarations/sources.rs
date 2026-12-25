//! [`DeclarationSources`]: the set of packages one generation reads.

use super::{DeclarationSource, GenerationError, PackageName, RepositoryPath, TextKindsFile};
use crate::api_versions::ApiVersionHistory;
use crate::categorizer::{Categorizer, IgnoredFeatures};
use crate::documentation_pages::DocumentationPages;
use crate::registry::{RegistryFile, RegistryPreset};
use crate::schema_additions::{Omissions, SchemaAdditions};
use crate::type_requirements::{BaselineTypes, TypeRequirements};
use std::path::Path;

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
    additions: Option<SchemaAdditions>,
    additions_path: Option<RepositoryPath>,
    omissions: Option<Omissions>,
    omissions_path: Option<RepositoryPath>,
    registry_presets: Vec<RegistryPreset>,
    text_kinds: Option<TextKindsFile>,
    text_kinds_path: Option<RepositoryPath>,
    api_versions: Option<ApiVersionHistory>,
    documentation_pages: Option<DocumentationPages>,
    requirements: Option<TypeRequirements>,
    ignored_features: Option<IgnoredFeatures>,
    baseline: Option<BaselineTypes>,
    checked_categories: bool,
    checked_overlays: bool,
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
            additions: None,
            additions_path: None,
            omissions: None,
            omissions_path: None,
            registry_presets: Vec::new(),
            text_kinds: None,
            text_kinds_path: None,
            api_versions: None,
            documentation_pages: None,
            requirements: None,
            ignored_features: None,
            baseline: None,
            checked_categories: false,
            checked_overlays: false,
        })
    }

    /// The same set, with the scratch org features each metadata type needs, which place a
    /// component in a category before any name pattern is tried.
    ///
    /// A component whose requirement names at least one feature that
    /// [`with_ignored_features`](Self::with_ignored_features) does not ignore, and that the
    /// [`with_baseline`](Self::with_baseline) file does not list, belongs to the category of
    /// one such feature: the one that the fewest types of `requirements` name, and, among
    /// features named by as many types, the one that sorts first. The category has the Cargo
    /// feature named by the scratch org feature in lower case, and the module
    /// `metadata::<that name>`; a scratch org feature whose lower-case name is the Cargo
    /// feature of a category in [`CATEGORIES`](crate::categories::CATEGORIES) is that
    /// category, and [`Generation::requirements`](super::Generation::requirements) lists it.
    /// Settings types are placed in the same way as other components. A type that
    /// `requirements` does not list, whose features are all ignored, or that the baseline
    /// lists, is categorized by its name as before. Types that are not components follow the
    /// components that use them, by the rule under "Placement" on
    /// [`generate`](Self::generate).
    ///
    /// An assignment that would make two Cargo features depend on each other is not kept: the
    /// component is categorized by its name, and the report lists it with the two features.
    ///
    /// Without requirements, or without a baseline, every type is categorized by its name.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::Categories`] when a scratch org
    /// feature gives no valid Cargo feature and module name, or an ignored feature is not
    /// named by `requirements`. See [`CategorizerError`](crate::categorizer::CategorizerError).
    #[must_use]
    pub fn with_requirements(mut self, requirements: TypeRequirements) -> Self {
        self.requirements = Some(requirements);
        self
    }

    /// The same set, with the scratch org features that do not place a component in a
    /// category. Each is removed from every type's list before the rule of
    /// [`with_requirements`](Self::with_requirements) is applied.
    #[must_use]
    pub fn with_ignored_features(mut self, ignored: IgnoredFeatures) -> Self {
        self.ignored_features = Some(ignored);
        self
    }

    /// The same set, with the types and settings that an org with no added feature supports.
    /// A component the baseline lists needs no feature, so
    /// [`with_requirements`](Self::with_requirements) does not assign it to a requirement
    /// category.
    #[must_use]
    pub fn with_baseline(mut self, baseline: BaselineTypes) -> Self {
        self.baseline = Some(baseline);
        self
    }

    /// The same set, with the requirements read from the JSON file `requirements`, the
    /// ignored features from the TOML file `ignored` and the baseline from the JSON file
    /// `baseline`, each when the file exists.
    ///
    /// # Errors
    ///
    /// Returns [`GenerationError::Requirements`] for a requirements file that is not one,
    /// [`GenerationError::Baseline`] for a baseline file that is not one,
    /// [`GenerationError::IgnoredFeatures`] for an ignore file that is not one, and
    /// [`GenerationError::Io`] for a file that cannot be read.
    pub fn with_requirement_files(
        mut self,
        requirements: &Path,
        ignored: &Path,
        baseline: &Path,
    ) -> Result<Self, GenerationError> {
        let read = |path: &Path| {
            std::fs::read_to_string(path).map_err(|source| GenerationError::Io {
                path: path.to_path_buf(),
                source,
            })
        };
        if requirements.is_file() {
            let parsed = TypeRequirements::from_json(&read(requirements)?).map_err(|source| {
                GenerationError::Requirements {
                    path: requirements.to_path_buf(),
                    source,
                }
            })?;
            self.requirements = Some(parsed);
        }
        if ignored.is_file() {
            let parsed = IgnoredFeatures::from_toml(&read(ignored)?).map_err(|source| {
                GenerationError::IgnoredFeatures {
                    path: ignored.to_path_buf(),
                    source,
                }
            })?;
            self.ignored_features = Some(parsed);
        }
        if baseline.is_file() {
            let parsed = BaselineTypes::from_json(&read(baseline)?).map_err(|source| {
                GenerationError::Baseline {
                    path: baseline.to_path_buf(),
                    source,
                }
            })?;
            self.baseline = Some(parsed);
        }
        Ok(self)
    }

    /// The categorizer these sources place types by.
    ///
    /// # Errors
    ///
    /// Returns [`GenerationError::Categories`] as [`with_requirements`](Self::with_requirements)
    /// describes.
    pub fn categorizer(&self) -> Result<Categorizer, GenerationError> {
        let requirements = self.requirements.clone().unwrap_or_default();
        let ignored = self.ignored_features.clone().unwrap_or_default();
        Ok(Categorizer::new(
            &requirements,
            &ignored,
            self.baseline.as_ref(),
        )?)
    }

    /// Returns the requirements, if the set has them.
    #[must_use]
    pub fn requirements(&self) -> Option<&TypeRequirements> {
        self.requirements.as_ref()
    }

    /// Returns the baseline, if the set has one.
    #[must_use]
    pub fn baseline(&self) -> Option<&BaselineTypes> {
        self.baseline.as_ref()
    }

    /// Whether [`with_requirements`](Self::with_requirements) was given requirements.
    #[must_use]
    pub fn has_requirements(&self) -> bool {
        self.requirements.is_some()
    }

    /// The same set, with the types, elements, enumerations and enumeration values of
    /// `additions` merged into the declarations before anything is generated.
    ///
    /// The merge happens once, on the parsed declarations, so everything the generator derives
    /// from a declaration it derives from an addition in the same way:
    ///
    /// - Each entry of [`SchemaAdditions::types`] is declared as an interface: its
    ///   [`base`](crate::schema_additions::AddedType::base) is its `extends` clause, so a type
    ///   whose bases reach `Metadata` is a metadata component or a settings type, and a type
    ///   with no base is a nested value type. Its kind, module and feature follow from its name
    ///   and its bases by the rules of [`generate`](Self::generate).
    /// - Each entry of [`SchemaAdditions::elements`] is appended to the members of the declared
    ///   type of that name, after the members it has. An element is optional when its
    ///   [`optional`](crate::schema_additions::Element::optional) is set and an array when its
    ///   [`list`](crate::schema_additions::Element::list) is set.
    /// - Each entry of [`SchemaAdditions::enums`] is declared as a union of string literals, in
    ///   the order of the values. An enumeration whose name a declaration gives to an alias of
    ///   `string` (`type PlanUsageType = string`) replaces that alias, so a field the alias
    ///   typed is typed by the enumeration.
    /// - Each entry of [`SchemaAdditions::enum_values`] is appended to the union of the declared
    ///   enumeration of that name.
    /// - Each element of [`SchemaAdditions::numbers`] gives the `number` that the declared type
    ///   has as that member the numeric kind: a field of `int` is written `i32`, of `long`
    ///   `i64` and of `double` as the generated crate's `Decimal`. A declared `number` that
    ///   nothing lists stays `f64`.
    /// - Each element of [`SchemaAdditions::lists`] is a list in the declared type: its field
    ///   is a `Vec`, also when its element type is untyped.
    ///
    /// An element's type is read as follows: `boolean` is `boolean`; `int`, `long` and
    /// `double` are `number` of the kind named; `string`, `anyURI`,
    /// `base64Binary`, `date`, `dateTime` and `time` are `string`; `anyType`, and a name listed
    /// in [`SchemaAdditions::undeclared`], are `any`; any other name is a reference to the
    /// declared or added type or enumeration of that name.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::Additions`] when an addition
    /// does not apply: an XML Schema scalar with no mapping above, a name that nothing
    /// declares, a name given to two declarations, or a numeric kind or a list for a member
    /// that the declared type does not have itself. See
    /// [`AdditionsError`](super::AdditionsError).
    #[must_use]
    pub fn with_additions(mut self, additions: SchemaAdditions) -> Self {
        self.additions = Some(additions);
        self
    }

    /// Returns the additions, if the set has them.
    #[must_use]
    pub fn additions(&self) -> Option<&SchemaAdditions> {
        self.additions.as_ref()
    }

    /// The same set, stating that the additions were read from the file `path` of the
    /// generator's repository.
    ///
    /// The generated declaration table names the additions by this path, so it is the path
    /// of the file that was read and no other.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns
    /// [`DeclarationFactsError::UnstatedPath`](super::DeclarationFactsError::UnstatedPath) for
    /// additions that have an entry and no path.
    #[must_use]
    pub fn with_additions_path(mut self, path: RepositoryPath) -> Self {
        self.additions_path = Some(path);
        self
    }

    /// Returns the path the additions were read from, if the set states it.
    #[must_use]
    pub fn additions_path(&self) -> Option<&RepositoryPath> {
        self.additions_path.as_ref()
    }

    /// The same set, with the types, elements, enumerations and enumeration values of
    /// `omissions` merged into the declarations after the additions.
    ///
    /// The entries are merged by the code that merges [`SchemaAdditions`], so each is read as
    /// the addition of the same kind is.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::Omissions`] when an entry has no
    /// evidence; when the declarations or the additions already declare what it declares; when
    /// two entries declare the same thing; when it names a type or an enumeration that nothing
    /// declares, or one of another kind than it adds to; or when an element has a type that
    /// nothing declares. See [`OmissionsError`](super::OmissionsError).
    #[must_use]
    pub fn with_omissions(mut self, omissions: Omissions) -> Self {
        self.omissions = Some(omissions);
        self
    }

    /// Returns the omissions, if the set has them.
    #[must_use]
    pub fn omissions(&self) -> Option<&Omissions> {
        self.omissions.as_ref()
    }

    /// The same set, stating that the omissions were read from the file `path` of the
    /// generator's repository.
    ///
    /// The generated declaration table names the omissions by this path, so it is the path
    /// of the file that was read and no other.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns
    /// [`DeclarationFactsError::UnstatedPath`](super::DeclarationFactsError::UnstatedPath) for
    /// omissions that have an entry and no path.
    #[must_use]
    pub fn with_omissions_path(mut self, path: RepositoryPath) -> Self {
        self.omissions_path = Some(path);
        self
    }

    /// Returns the path the omissions were read from, if the set states it.
    #[must_use]
    pub fn omissions_path(&self) -> Option<&RepositoryPath> {
        self.omissions_path.as_ref()
    }

    /// The same set, with the kind a reference page states of the text of some string fields:
    /// the name of an object, the path of a field or a formula.
    ///
    /// The generator writes each field `kinds` names as the type of the generated crate's
    /// `text` module that has the kind's name, in place of `String`, and its
    /// [`FieldDescriptor`](super::FieldDescriptor) has the kind as
    /// [`text_kind`](super::FieldDescriptor::text_kind). Without text kinds every string field
    /// is a `String` without a kind.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::TextKinds`] when an entry names
    /// a type that is not one generated struct, a field that is not a string or a list of
    /// strings of it, or, when the set has documentation pages, a page of a type that has none.
    #[must_use]
    pub fn with_text_kinds(mut self, kinds: TextKindsFile) -> Self {
        self.text_kinds = Some(kinds);
        self
    }

    /// Returns the text kinds, if the set has them.
    #[must_use]
    pub fn text_kinds(&self) -> Option<&TextKindsFile> {
        self.text_kinds.as_ref()
    }

    /// The same set, stating that the text kinds were read from the file `path` of the
    /// generator's repository.
    ///
    /// The generated declaration table names the text kinds by this path, so it is the path
    /// of the file that was read and no other.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns
    /// [`DeclarationFactsError::UnstatedPath`](super::DeclarationFactsError::UnstatedPath) for
    /// text kinds that have an entry and no path.
    #[must_use]
    pub fn with_text_kinds_path(mut self, path: RepositoryPath) -> Self {
        self.text_kinds_path = Some(path);
        self
    }

    /// Returns the path the text kinds were read from, if the set states it.
    #[must_use]
    pub fn text_kinds_path(&self) -> Option<&RepositoryPath> {
        self.text_kinds_path.as_ref()
    }

    /// The same set, with the Metadata API types, fields and enum values that an org shows
    /// absent at some API versions.
    ///
    /// The generated crate's `SUPPORTED_API_VERSIONS` are the history's covered versions. The
    /// generated `version_table.rs`, the one file that holds versions, lists by Salesforce
    /// name what the history has for a metadata component, a settings type, a metadata base, a
    /// nested value or an enum that Salesforce names:
    ///
    /// | For | Lists |
    /// |---|---|
    /// | a struct | [`ApiVersionHistory::type_versions`] |
    /// | a field that is not an XML attribute | [`ApiVersionHistory::field_versions`] of its wire name |
    /// | an enum | no versions of its own, and [`ApiVersionHistory::value_versions`] for each declared value that has a range |
    /// | a struct | [`ApiVersionHistory::former_fields`], less the fields the struct has, as its former fields |
    /// | an enum | [`ApiVersionHistory::former_values`], less the values the enum declares, as its former values |
    ///
    /// An entry of the history that names nothing generated is not in the table and is listed
    /// in [`Generation::unlisted_api_versions`](super::Generation::unlisted_api_versions).
    ///
    /// Without a history, `SUPPORTED_API_VERSIONS` is the one version the types are generated
    /// for, and the table is empty.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::ApiVersions`] when the last
    /// version the history covers is not the version the types are generated for.
    #[must_use]
    pub fn with_api_versions(mut self, history: ApiVersionHistory) -> Self {
        self.api_versions = Some(history);
        self
    }

    /// Returns the API version history, if the set has one.
    #[must_use]
    pub fn api_versions(&self) -> Option<&ApiVersionHistory> {
        self.api_versions.as_ref()
    }

    /// The same set, with the page of Salesforce's documentation for each metadata type.
    ///
    /// The doc comment of a generated type whose Salesforce name has a page ends with a
    /// paragraph that links to it. A type without a description from the overlays of
    /// [`with_overlays`](Self::with_overlays) gets one sentence that names it before the
    /// link:
    ///
    /// ```text
    /// /// The Metadata API type `ApexClass`.
    /// ///
    /// /// Salesforce documents it in the [Metadata API Developer Guide](https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html).
    /// ```
    ///
    /// A [`TypeKind::ToolingRecord`](super::TypeKind::ToolingRecord) or
    /// [`TypeKind::Index`](super::TypeKind::Index) type gets no link: it is no type of the
    /// Metadata API, whatever its name. A page that names no generated type changes nothing.
    #[must_use]
    pub fn with_documentation_pages(mut self, pages: DocumentationPages) -> Self {
        self.documentation_pages = Some(pages);
        self
    }

    /// Returns the documentation pages, if the set has them.
    #[must_use]
    pub fn documentation_pages(&self) -> Option<&DocumentationPages> {
        self.documentation_pages.as_ref()
    }

    /// The same set, with the metadata registry of Salesforce's source-deploy-retrieve library,
    /// which decides which components are settings types, gives each descriptor its registry
    /// type, and whose child types make document types of the generated crate.
    ///
    /// The registry lists every type of org settings under its one type `Settings`. A metadata
    /// component whose name ends in `Settings` is a [`TypeKind::Settings`](super::TypeKind::Settings)
    /// type unless the registry lists a type of that name, top-level or child: such a type,
    /// like `LeadConvertSettings`, has a directory and a suffix of its own and is a
    /// [`TypeKind::MetadataComponent`](super::TypeKind::MetadataComponent), unless a
    /// `[[settings_member]]` of the omissions names it. Each
    /// [`TypeDescriptor::registry_type_name`](super::TypeDescriptor::registry_type_name) is
    /// the registry type the components of the type are deployed under, when the registry
    /// lists it. Without a registry every component whose name ends in `Settings` is a settings
    /// type and no descriptor has a registry type.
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
    /// A child type is left out, and listed in [`Generation::unparsed_children`](super::Generation::unparsed_children), when `P`,
    /// the field or `T` is not found, when `T` is an enum, when `T` is already parsed under
    /// another name, when two children would make `T` a document type under two names, or when
    /// another type is already parsed under the name of `C`, or when children of different
    /// registry types that have the name of `C` would make different generated types document
    /// types under it; none of those children makes a document type.
    ///
    /// Without a registry no document type is generated.
    ///
    /// The registry also states which lists are sets; see
    /// [`with_registry_preset`](Self::with_registry_preset).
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

    /// The same set, with `preset`, a registry file whose statements are added to those of the
    /// registry, added to the registry files the generation reads the lists' semantics from;
    /// the preset's name names the file in error messages.
    ///
    /// Each child type of the registry and of every preset states the semantics of one list:
    /// the child's parent is the struct that holds the list, and the child's `xmlElementName`,
    /// or its `directoryName` when it has none, is the wire name of the list field.
    ///
    /// - A child with a `uniqueIdElement` states a set keyed by it.
    /// - A child without one, whose parent's `strategies.transformer` is `decomposed`, states a
    ///   set keyed by `fullName` when the item struct has a field of that wire name holding one
    ///   value, and by `name` otherwise.
    /// - Any other child states nothing.
    ///
    /// Each [`FieldDescriptor`](super::FieldDescriptor) of a list has
    /// [`list_semantics`](super::FieldDescriptor::list_semantics): the set a statement gives
    /// it, or [`ListSemantics::Unclassified`](super::ListSemantics::Unclassified) when no
    /// statement names it. Without a registry and without presets every list is unclassified.
    /// Presets only add statements, and are not read for anything else.
    ///
    /// # Errors
    ///
    /// [`generate`](Self::generate) returns [`GenerationError::ListSemantics`] when a stated
    /// child's parent is not one generated struct, its element is not a list field of that
    /// struct, the list's items are not a generated struct, the key is not a field of one value
    /// of the items, or two statements give one list different keys. The message names the
    /// parent and the child.
    #[must_use]
    pub fn with_registry_preset(mut self, preset: RegistryPreset) -> Self {
        self.registry_presets.push(preset);
        self
    }

    /// Returns the presets added by [`with_registry_preset`](Self::with_registry_preset), in
    /// the order they were added.
    #[must_use]
    pub fn registry_presets(&self) -> &[RegistryPreset] {
        &self.registry_presets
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

    /// The same set, whose generation checks that the table of
    /// [`CATEGORIES`](crate::categories::CATEGORIES) matches the declarations.
    ///
    /// [`generate`](Self::generate) then returns, before it writes anything,
    /// [`GenerationError::UncategorizedComponents`](super::GenerationError::UncategorizedComponents)
    /// for a metadata component or settings type that no category claims, and
    /// [`GenerationError::UnmatchedCategoryEntries`](super::GenerationError::UnmatchedCategoryEntries)
    /// for a type name that a category lists and no declaration declares. Each error names
    /// every offending entry.
    #[must_use]
    pub fn with_checked_categories(mut self) -> Self {
        self.checked_categories = true;
        self
    }

    /// Whether the generation checks the categories; see
    /// [`with_checked_categories`](Self::with_checked_categories).
    #[must_use]
    pub fn checks_categories(&self) -> bool {
        self.checked_categories
    }

    /// The same set, whose generation checks that the documentation overlays of
    /// [`with_overlays`](Self::with_overlays) match the generated types.
    ///
    /// [`generate`](Self::generate) then returns, before it writes anything,
    /// [`GenerationError::UnmatchedOverlays`](super::GenerationError::UnmatchedOverlays) for an
    /// overlay of a type that is not generated or of a member the type lacks. The error names
    /// every offending entry.
    #[must_use]
    pub fn with_checked_overlays(mut self) -> Self {
        self.checked_overlays = true;
        self
    }

    /// Whether the generation checks the overlays; see
    /// [`with_checked_overlays`](Self::with_checked_overlays).
    #[must_use]
    pub fn checks_overlays(&self) -> bool {
        self.checked_overlays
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
