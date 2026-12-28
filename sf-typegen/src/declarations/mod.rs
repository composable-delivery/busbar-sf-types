//! Generation of the `busbar-sf-types` sources from TypeScript declaration files.
//!
//! The input is a set of [`DeclarationSources`]: npm packages, each a [`DeclarationSource`]
//! with a [`PackageName`] and the files it provides. [`DeclarationSources::generate`] parses
//! every file, resolves each name a declaration uses by TypeScript's own rule (the file's own
//! declaration, else its `import`, else a global declaration), merges the members of
//! intersection bases into the struct that names them, and writes the generated modules into
//! an [`OutputCrate`].
//!
//! Its [`Generation`] says what it wrote and what it could not type: every field that stays
//! `serde_json::Value` is an [`UnresolvedField`] with an [`UnresolvedReason`]; the Cargo
//! `[features]` table comes back as [`Generation::features`]; and the facts the generated
//! crate exposes as static descriptors come back as [`TypeDescriptor`]s and
//! [`ModuleDescriptor`]s.

mod additions;
mod constructors;
mod declaration_facts;
mod declared;
mod declared_records;
mod descriptor;
mod deserialize;
mod documentation_table;
mod documents;
mod emit;
mod features;
mod generation;
mod list_semantics;
mod manifest;
mod model;
pub(crate) mod naming;
mod omissions;
mod output;
mod overlays;
mod placement;
mod report;
mod requirement_table;
mod resolution;
mod secret_fields;
mod settings_table;
mod source;
mod sources;
mod tables;
mod text_kinds;
mod typescript;
mod versions;

pub use additions::AdditionsError;
pub use declaration_facts::{
    Change, DeclarationFacts, DeclarationFactsError, Declarer, FieldRow, InputKind, InputRow,
    OmissionBasis, PackageManifestError, RevisionRow, TypeRow, GENERATOR_INPUT,
};
pub use declared::{DeclaredField, DeclaredSchema, DeclaredStruct, DeclaredTarget};
pub use descriptor::{
    FieldDescriptor, FieldTarget, ListSemantics, ModuleDescriptor, Multiplicity,
    ParseTypePathError, Presence, ScalarKind, TextKind, TypeDescriptor, TypeKind, TypePath,
};
pub use emit::{CRATE_DOC, CRATE_PRIVATE_HAND_WRITTEN_MODULES, HAND_WRITTEN_MODULES};
pub use generation::{
    FormatterError, Generation, GenerationError, BASELINE_FILE, MAX_MERGED_FEATURE_NAME_LEN,
    REQUIREMENTS_FILE, REQUIREMENT_CATEGORIES_FILE,
};
pub use list_semantics::{stated_sets, ListSemanticsError, StatedBy, StatedKey, StatedSet};
pub use manifest::{BEGIN as GENERATED_FEATURES_BEGIN, END as GENERATED_FEATURES_END};
pub use model::{SCRATCH_ORG_SETTINGS_FEATURE, XSI_VALUE_FIELDS};
pub use omissions::OmissionsError;
pub use output::OutputCrate;
pub use report::{
    CycleExclusion, DocumentType, RequirementsReport, SharedRustName, UnparsedChild,
    UnparsedReason, UnresolvedField, UnresolvedReason,
};
pub use settings_table::SettingsListingError;
pub use source::{
    DeclarationSource, PackageName, PackageNameError, RepositoryPath, RepositoryPathError,
    RepositoryPathFault, SourceFiles,
};
pub use sources::{DeclarationSources, DuplicatePackageError};
pub use text_kinds::{TextKindEntry, TextKindsError, TextKindsFile, TextKindsReadError};
pub use versions::SupportedVersionsError;
