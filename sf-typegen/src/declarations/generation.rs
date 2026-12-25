//! [`DeclarationSources::generate`] and its result, [`Generation`].

use super::declaration_facts::{DeclarationFacts, DeclarationFactsError};
use super::declared_records::declared_records;
use super::documentation_table;
use super::documents::{self, Documents};
use super::emit;
use super::features::{self, Features};
use super::list_semantics;
use super::manifest;
use super::model::{Model, Target, TypeId};
use super::overlays::{self, Documentation};
use super::requirement_table::RequirementTable;
use super::resolution::Program;
use super::settings_table::{SettingsListingError, SettingsTable};
use super::tables;
use super::text_kinds;
use super::versions::Versions;
use super::{
    AdditionsError, CycleExclusion, DeclarationSources, DocumentType, FieldDescriptor, FieldTarget,
    ModuleDescriptor, OmissionsError, OutputCrate, RequirementsReport, SharedRustName,
    SupportedVersionsError, TypeDescriptor, TypeKind, TypePath, UnparsedChild, UnresolvedField,
};
use crate::categorizer::CategorizerError;
use crate::sobjects::declared_record::DeclaredRecord;
use crate::sobjects::{DescribeSObject, SObjectApi};
use crate::type_requirements::{BaselineReadError, RequirementsReadError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The suffix of the sibling file that a file is written to before it replaces its target.
const TEMPORARY_SUFFIX: &str = ".sf-typegen-tmp";

fn io_error(path: &Path, source: std::io::Error) -> GenerationError {
    GenerationError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Whether `path` names the temporary file of a write to a module.
fn is_temporary(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(&format!(".rs{TEMPORARY_SUFFIX}")))
}

/// The error of a formatter of Rust text, as [`DeclarationSources::generate_formatted`] takes
/// it.
pub type FormatterError = Box<dyn std::error::Error + Send + Sync>;

/// Replaces the text of each file of `files` with what `format` returns for it.
///
/// The files are formatted in ascending order of path. The error is that of the first file
/// `format` refuses, or whose formatted text does not begin with the generated-file header as
/// its first line, which [`stale_files`] looks for.
fn format_files<F>(
    source_dir: &Path,
    files: BTreeMap<PathBuf, String>,
    format: &F,
) -> Result<BTreeMap<PathBuf, String>, GenerationError>
where
    F: Fn(&str) -> Result<String, FormatterError>,
{
    files
        .into_iter()
        .map(|(relative, text)| {
            let path = source_dir.join(&relative);
            match format(&text) {
                Ok(text) if emit::is_generated(text.as_bytes()) => Ok((relative, text)),
                Ok(_) => Err(GenerationError::FormattedWithoutHeader { path }),
                Err(source) => Err(GenerationError::Format { path, source }),
            }
        })
        .collect()
}

/// Writes `text` to `path`, creating its directory, unless `path` already holds exactly
/// `text`, and returns whether it wrote.
///
/// The text goes to a sibling temporary file, which replaces `path` by a rename. When the
/// process is interrupted, `path` holds the old text or the new text and never a part of
/// either. The file is not synced to the disk, so after a power loss `path` can hold neither.
/// A temporary file that an interrupted write left is replaced. A file whose text is unchanged
/// is not touched, so its modification time stays and a build that depends on it is not
/// repeated.
fn write(path: &Path, text: &str) -> Result<bool, GenerationError> {
    match std::fs::read(path) {
        Ok(existing) if existing == text.as_bytes() => return Ok(false),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(path, error)),
    }
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory).map_err(|e| io_error(directory, e))?;
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(TEMPORARY_SUFFIX);
    let temporary = path.with_file_name(name);
    replace_file(path, &temporary, text).map_err(|source| {
        // Best effort: the next run replaces or removes a temporary file that stays.
        let _ = std::fs::remove_file(&temporary);
        io_error(path, source)
    })?;
    Ok(true)
}

/// Checks that no path a generation writes passes through a symbolic link: not a component
/// of an emitted file's path below `source_dir`, not the file itself, and not `manifest`.
///
/// The existing components of each path are inspected without following links, so the
/// directories the write creates and the files it replaces are all inside `source_dir` by
/// their real location. Writes nothing.
///
/// # Errors
///
/// Returns [`GenerationError::SymbolicLink`] for the first link found and
/// [`GenerationError::Io`] when a component cannot be inspected.
fn reject_links<'a>(
    source_dir: &Path,
    emitted: impl IntoIterator<Item = &'a PathBuf>,
    manifest: Option<&Path>,
) -> Result<(), GenerationError> {
    let mut checked: BTreeSet<PathBuf> = BTreeSet::new();
    let mut paths: Vec<PathBuf> = Vec::new();
    for relative in emitted {
        let mut path = source_dir.to_path_buf();
        for component in relative.components() {
            path.push(component);
            paths.push(path.clone());
        }
    }
    paths.extend(manifest.map(Path::to_path_buf));
    for path in paths {
        if !checked.insert(path.clone()) {
            continue;
        }
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(GenerationError::SymbolicLink { path });
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(&path, error)),
        }
    }
    Ok(())
}

/// Writes `text` to the new file `temporary` and renames it to `path`.
fn replace_file(path: &Path, temporary: &Path, text: &str) -> std::io::Result<()> {
    match std::fs::remove_file(temporary) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)?;
    file.write_all(text.as_bytes())?;
    std::fs::rename(temporary, path)
}

/// The items written in place of each declared type that an object of
/// `ListedSObject::declared_type` has, from the object's committed describe.
fn declared_items(
    model: &Model,
    api_version: &str,
) -> Result<BTreeMap<TypeId, emit::DeclaredItems>, GenerationError> {
    let describe_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("describe");
    let io = |error: String| GenerationError::Io {
        path: describe_dir.clone(),
        source: std::io::Error::other(error),
    };
    let describes =
        crate::sobjects::committed_declared_describes().map_err(|e| io(e.to_string()))?;
    let refs: Vec<(SObjectApi, &DescribeSObject)> = describes
        .iter()
        .map(|(api, describe)| (*api, describe))
        .collect();
    let mut items = BTreeMap::new();
    for (id, record) in declared_records(model, &refs) {
        let Some((api, describe)) = refs
            .iter()
            .find(|(_, describe)| describe.name == record.api_name)
        else {
            continue;
        };
        let (text, secret) = crate::sobjects::declared_items(*api, describe, api_version, &record);
        let tokens: proc_macro2::TokenStream = text
            .parse()
            .map_err(|e: proc_macro2::LexError| io(format!("{}: {e}", record.api_name)))?;
        items.insert(id, emit::DeclaredItems { tokens, secret });
    }
    Ok(items)
}

/// The entries of the inputs that a generated table leaves out, because they name nothing
/// generated.
#[derive(Debug, Default)]
struct Unlisted {
    /// The entries of the API version history.
    api_versions: Vec<String>,
    /// The names of the requirements and baseline files.
    requirements: Vec<String>,
    /// The entries of the schema additions and the omissions.
    declarations: Vec<String>,
    /// The documentation pages that no descriptor states.
    documentation_pages: Vec<String>,
}

/// What the generated tables state beside the types, and what they leave out.
#[derive(Debug, Default)]
struct Tabled {
    /// The entries the tables leave out.
    unlisted: Unlisted,
    /// What the declaration table states.
    declarations: DeclarationFacts,
}

/// The [`Generation`] of `model`, with what its tables state.
fn describe(
    model: &Model,
    features: &Features,
    documents: &Documents,
    files_written: Vec<PathBuf>,
    files_removed: Vec<PathBuf>,
    requirements: RequirementsReport,
    tabled: Tabled,
) -> Generation {
    let Tabled {
        unlisted,
        declarations,
    } = tabled;
    let path_of = |id: usize| {
        model.types.get(id).map(|t| TypePath {
            module: t.module.clone(),
            rust_name: t.rust_name.clone(),
        })
    };
    let mut unresolved = Vec::new();
    let mut modules = BTreeSet::new();
    let mut types = Vec::new();
    for id in emit::type_order(model) {
        let t = &model.types[id];
        let feature = features.of_category(&t.feature).to_owned();
        modules.insert(ModuleDescriptor {
            path: t.module.clone(),
            feature: feature.clone(),
        });
        let owner = t
            .salesforce_name
            .clone()
            .unwrap_or_else(|| t.rust_name.clone());
        let fields = model
            .fields(id)
            .iter()
            .map(|f| {
                let target = match &f.target {
                    Target::Type(target) => {
                        path_of(*target).map_or(FieldTarget::Untyped, FieldTarget::Type)
                    }
                    Target::Scalar(kind) => FieldTarget::Scalar(*kind),
                    Target::Untyped(reason, type_name) => {
                        unresolved.push(UnresolvedField {
                            owner: owner.clone(),
                            field: f.wire_name.clone(),
                            type_name: type_name.clone(),
                            reason: *reason,
                        });
                        FieldTarget::Untyped
                    }
                };
                FieldDescriptor {
                    rust_name: f.rust_name.clone(),
                    wire_name: f.serde_name(),
                    presence: f.presence,
                    multiplicity: f.multiplicity,
                    target,
                    list_semantics: list_semantics::of_field(&model.list_semantics, id, f),
                    text_kind: f.text_kind,
                }
            })
            .collect();
        types.push(TypeDescriptor {
            rust_name: t.rust_name.clone(),
            salesforce_name: t.salesforce_name.clone(),
            kind: t.kind,
            module: t.module.clone(),
            feature,
            bases: t.bases.iter().filter_map(|b| path_of(*b)).collect(),
            fields,
            registry_type_name: model
                .registry_type_name(id, &documents.types)
                .map(str::to_owned),
            settings_member: model.settings_member(id).map(str::to_owned),
        });
    }
    unresolved.sort_by(|a, b| (&a.owner, &a.field).cmp(&(&b.owner, &b.field)));
    let mut uncategorized_components: Vec<String> = types
        .iter()
        .filter(|t| {
            t.module == UNCATEGORIZED
                && matches!(t.kind, TypeKind::MetadataComponent | TypeKind::Settings)
        })
        .map(|t| {
            t.salesforce_name
                .clone()
                .unwrap_or_else(|| t.rust_name.clone())
        })
        .collect();
    uncategorized_components.sort();
    let mut modules_by_name: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for t in &types {
        modules_by_name
            .entry(t.rust_name.as_str())
            .or_default()
            .insert(t.module.as_str());
    }
    let shared_rust_names = modules_by_name
        .into_iter()
        .filter(|(_, modules)| modules.len() > 1)
        .map(|(rust_name, modules)| SharedRustName {
            rust_name: rust_name.to_owned(),
            modules: modules.into_iter().map(str::to_owned).collect(),
        })
        .collect();
    Generation {
        files_written,
        files_removed,
        features: features.table.clone(),
        unresolved,
        uncategorized_components,
        shared_rust_names,
        types,
        modules: modules.into_iter().collect(),
        requirements,
        document_types: documents.facts(model),
        unparsed_children: documents.unparsed.clone(),
        unlisted_api_versions: unlisted.api_versions,
        unlisted_requirements: unlisted.requirements,
        unlisted_declarations: unlisted.declarations,
        documentation_pages_of_no_type: unlisted.documentation_pages,
        declarations,
    }
}

/// The components of `model` whose feature would be a requirement category and that sit on a
/// reference between two features that enable each other: a component in one feature that
/// has a base or a field whose type is in the other, or the other way round.
fn cycle_culprits(model: &Model) -> Vec<CycleExclusion> {
    let is_component = |t: &super::model::GenType| {
        matches!(t.kind, TypeKind::MetadataComponent | TypeKind::Settings)
    };
    let mut culprits = Vec::new();
    for cycle in features::cyclic_features(model) {
        for from in &model.types {
            if !cycle.contains(&from.feature) {
                continue;
            }
            let mut targets: Vec<usize> = from.bases.clone();
            if let super::model::Body::Struct(fields) = &from.body {
                targets.extend(fields.iter().filter_map(|f| match f.target {
                    Target::Type(id) => Some(id),
                    _ => None,
                }));
            }
            for to in targets.into_iter().filter_map(|id| model.types.get(id)) {
                if to.feature == from.feature || !cycle.contains(&to.feature) {
                    continue;
                }
                for (this, other) in [(from, to), (to, from)] {
                    if let Some(component) =
                        this.salesforce_name.as_ref().filter(|_| is_component(this))
                    {
                        culprits.push(CycleExclusion {
                            component: component.clone(),
                            feature: this.feature.clone(),
                            other_feature: other.feature.clone(),
                        });
                    }
                }
            }
        }
    }
    culprits.sort();
    culprits.dedup_by(|a, b| a.component == b.component);
    culprits
}

/// The first bytes of the file at `path`, at most as many as [`emit::GENERATED_LINE_SCAN`]:
/// enough to tell whether its first line is the generated-file header, since a longer first
/// line cannot be it.
fn first_line_start(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut start = Vec::new();
    std::fs::File::open(path)?
        .take(emit::GENERATED_LINE_SCAN)
        .read_to_end(&mut start)?;
    Ok(start)
}

/// The generated files under `source_dir` that are not among `kept`, the paths relative to
/// `source_dir` that a generation writes, and the temporary files of an interrupted write, in
/// ascending order. Deletes nothing.
///
/// A symbolic link is never followed and never listed. A file is listed only when it is a
/// regular file with the extension `rs` and the generated-file header as its first line, or a
/// regular file whose name ends in `.rs` and [`TEMPORARY_SUFFIX`].
fn stale_files<'a>(
    source_dir: &Path,
    kept: impl IntoIterator<Item = &'a PathBuf>,
) -> Result<Vec<PathBuf>, GenerationError> {
    let kept: BTreeSet<&Path> = kept.into_iter().map(PathBuf::as_path).collect();
    let mut found = Vec::new();
    let mut directories = vec![source_dir.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(io_error(&directory, error)),
        };
        for entry in entries {
            let entry = entry.map_err(|e| io_error(&directory, e))?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| io_error(&path, e))?;
            if kind.is_dir() {
                directories.push(path);
            } else if kind.is_file() {
                let Ok(relative) = path.strip_prefix(source_dir) else {
                    continue;
                };
                if is_temporary(&path) {
                    found.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") && !kept.contains(relative) {
                    let start = first_line_start(&path).map_err(|e| io_error(&path, e))?;
                    if emit::is_generated(&start) {
                        found.push(path);
                    }
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Deletes `files`, which [`stale_files`] listed for `source_dir`, and every directory under
/// `source_dir` that this leaves empty, and returns `files`. A directory that was empty
/// before is not one of these.
fn remove_files(source_dir: &Path, files: Vec<PathBuf>) -> Result<Vec<PathBuf>, GenerationError> {
    for path in &files {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(path, error)),
        }
    }
    for path in &files {
        let mut parent = path.parent();
        while let Some(directory) = parent {
            let emptied = directory != source_dir
                && directory.starts_with(source_dir)
                && std::fs::read_dir(directory).is_ok_and(|mut entries| entries.next().is_none());
            if !emptied {
                break;
            }
            std::fs::remove_dir(directory).map_err(|e| io_error(directory, e))?;
            parent = directory.parent();
        }
    }
    Ok(files)
}

/// The module, and feature, of the components that match no category.
pub(super) const UNCATEGORIZED: &str = "uncategorized";

/// The default path, under the workspace, of the file of what each metadata type needs.
pub const REQUIREMENTS_FILE: &str = "sf-typegen/schema/type-requirements.json";

/// The default path, under the workspace, of the file of the types and settings that an org
/// with no added feature supports.
pub const BASELINE_FILE: &str = "sf-typegen/schema/baseline-types.json";

/// The default path, under the workspace, of the file of the scratch org features that place
/// no type in a category.
pub const REQUIREMENT_CATEGORIES_FILE: &str = "sf-typegen/schema/requirement-categories.toml";

/// The longest name, in characters, a merged feature may have.
///
/// A component of features that refer to each other in a cycle is merged into one feature
/// named by its members joined with `+`; a large component would give a name too long to
/// type or publish, so the generator refuses it instead.
pub const MAX_MERGED_FEATURE_NAME_LEN: usize = 64;

/// What one generation wrote, the `[features]` table, the fields it could not type, and the
/// facts it wrote as descriptors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Generation {
    /// Every file written, the manifest included when one was rewritten. A file whose text on
    /// disk already equals the generated text is not written and is not listed, so a run that
    /// changes nothing lists nothing.
    pub files_written: Vec<PathBuf>,
    /// Every generated file under the output's source directory that an earlier generation
    /// wrote and this one does not, deleted, in ascending order. A file is generated when its
    /// first line is the one every generated file starts with; a hand-written module is never
    /// removed.
    pub files_removed: Vec<PathBuf>,
    /// The generated crate's Cargo `[features]` table: each feature the generator owns,
    /// mapped to the features it enables.
    ///
    /// The generator owns every module feature, every alias of one, `api-versions`,
    /// `scratch-org-requirements`, `declaration-sources`, `documentation-links` and
    /// `all-types`; any other entry of the manifest's table (`default`, `schemars`, `full`, an
    /// aggregate such as `deployments`) is kept as it is and is not listed here. Ownership is by name: an
    /// existing entry whose name the generator computes is rewritten, whoever wrote it, so no
    /// computed name can collide with a kept entry. Types are first placed in
    /// modules by the rule under "Placement" on [`DeclarationSources::generate`]; the entries
    /// then follow these rules:
    ///
    /// 1. Each module has a feature: a category's module has the category's `feature`; the
    ///    `uncategorized` module has `uncategorized`; the shared module `common` has `common`;
    ///    a cross-category module (`cross_category::api_schema_types`) has the module's leaf
    ///    name (`api_schema_types`).
    /// 2. Feature `F` refers to feature `G` when a type in a module of `F` has a field of a
    ///    type, or a base, in a module of `G`. After placement, a category feature refers to
    ///    another only where a home of the one (a component or a root) reaches a home of the
    ///    other, directly (`ApexClass`'s `packageVersions` holds `PackageVersion`, so `apex`
    ///    refers to `packaging`) or through nested types; a cross-category feature refers to what its
    ///    fields hold; `common` refers to nothing. Every feature other than `common` also
    ///    refers to `common`.
    /// 3. A module feature enables the features it refers to, by their names after any
    ///    merging, in ascending order, itself excluded.
    /// 4. Merging is the fallback for a cycle that survives placement: the features of one
    ///    strongly connected component of that graph (`petgraph::algo::tarjan_scc`) with more
    ///    than one member become one feature, named by the members' names in ascending byte
    ///    order joined with `+` (`apex` and `flows` become `apex+flows`); every member's
    ///    modules are gated on it; and each member's old name stays as a feature that enables
    ///    only the merged one (`apex = ["apex+flows"]`), so no feature name disappears. A
    ///    merged name longer than [`MAX_MERGED_FEATURE_NAME_LEN`] characters stops the
    ///    generation with [`GenerationError::MergedFeatureNameTooLong`]. Cargo allows `+`
    ///    after a feature name's first character, and crates.io allows only ASCII letters,
    ///    digits, `_`, `-` and `+` (to be confirmed against the "Features" chapter of the
    ///    Cargo reference). On today's `@salesforce/types` and `@salesforce/packaging`
    ///    declarations the graph after placement is acyclic and nothing merges.
    /// 5. `api-versions` has no module and enables nothing: it compiles the generated
    ///    `version_table.rs` and the hand-written code that reads it.
    /// 6. `scratch-org-requirements` has no module and enables nothing: it compiles the
    ///    generated `requirement_table.rs` and the hand-written code that reads it.
    /// 7. `declaration-sources` has no module and enables nothing: it compiles the generated
    ///    `declaration_table.rs` and the hand-written code that reads it.
    /// 8. `documentation-links` has no module and enables nothing: it compiles the generated
    ///    `documentation_table.rs` and the hand-written code that reads it.
    /// 9. `all-types` enables every module feature after merging, and no other feature. The
    ///    manifest's hand-written `full` enables `all-types` with every other feature.
    pub features: BTreeMap<String, BTreeSet<String>>,
    /// Every field generated as `serde_json::Value`, with the reason, ordered by owner and
    /// field.
    pub unresolved: Vec<UnresolvedField>,
    /// The Salesforce name of every metadata component and settings type that matches no
    /// category, in ascending order: the components of the `uncategorized` module, for a
    /// maintainer to assign to a category.
    pub uncategorized_components: Vec<String>,
    /// Every Rust name that two or more generated types share, with their module paths, in
    /// ascending order of name: the types the generated `lib.rs` does not re-export at the
    /// crate root (see "Placement" on [`DeclarationSources::generate`]).
    pub shared_rust_names: Vec<SharedRustName>,
    /// The facts about every generated type, ordered by Salesforce name (types without one
    /// first), then module, then Rust name: the order of the generated crate's catalog.
    pub types: Vec<TypeDescriptor>,
    /// Every generated module, ordered by path.
    pub modules: Vec<ModuleDescriptor>,
    /// What the generator did with the scratch org requirements: whether it had a baseline,
    /// how many components are in a requirement category, the components the baseline returned
    /// to their name patterns, the assignments dropped for making two features depend on each
    /// other, and the merges with categories of
    /// [`CATEGORIES`](crate::categories::CATEGORIES). See
    /// [`DeclarationSources::with_requirements`].
    pub requirements: RequirementsReport,
    /// Every type made a document type for a child type of the registry, ordered by document
    /// name; empty without a registry. See [`DeclarationSources::with_registry`].
    pub document_types: Vec<DocumentType>,
    /// Every child type of the registry that has no document type, ordered by parent and name,
    /// each with the reason. See [`DeclarationSources::with_registry`].
    pub unparsed_children: Vec<UnparsedChild>,
    /// Every entry of the API version history that names nothing generated, which the
    /// generated version table therefore leaves out, in ascending order: a type as its name, a
    /// field as `Type: field` and an enum value as `Enum: value`. Empty without a history. See
    /// [`DeclarationSources::with_api_versions`].
    pub unlisted_api_versions: Vec<String>,
    /// Every name that the baseline file or the `types` of the requirements file lists and that
    /// is the Salesforce name of no generated component or settings type, which the generated
    /// requirement table therefore leaves out, in ascending order. Empty without both files.
    /// See [`DeclarationSources::with_requirements`] and
    /// [`DeclarationSources::with_baseline`].
    pub unlisted_requirements: Vec<String>,
    /// Every entry of the schema additions and the omissions that names no generated type,
    /// field or enum value, which the generated declaration table therefore leaves out, in
    /// ascending order: the input's name, a colon and the entry (a type as its name, a field
    /// as `Type.field`, an attribute as `Type.@attribute` and an enum value as
    /// `Enum: value`). Empty without both inputs.
    pub unlisted_declarations: Vec<String>,
    /// Every name of the documentation pages that is the Salesforce name of no generated type
    /// whose descriptor states a page, in ascending order. The generated documentation table
    /// holds these pages all the same, for a lookup by name; no descriptor leads to them.
    /// Empty without documentation pages. See
    /// [`DeclarationSources::with_documentation_pages`].
    pub documentation_pages_of_no_type: Vec<String>,
    /// Which input declared each generated type, field and enum value, as the generated
    /// declaration table states it.
    pub declarations: DeclarationFacts,
}

impl DeclarationSources {
    /// Generates the `busbar-sf-types` sources from these declarations into `output`.
    ///
    /// The generator parses every file of every source, resolves each referenced name as the
    /// [`DeclarationSources`] documentation describes, and merges each intersection's named
    /// bases into the struct (base members first, in operand order; a member declared twice
    /// appears once, at its first position, and is optional only if every declaration makes
    /// it optional). It places each type in a module by the rule below; writes each struct and
    /// enum with its descriptor and trait implementations beside it, the descriptor tables,
    /// `lib.rs` (which re-exports every type at the crate root) and the prelude; computes the
    /// `[features]` table by the rules of [`Generation::features`]; and, when `output` names
    /// a manifest, rewrites that table there.
    ///
    /// # Names
    ///
    /// A struct keeps its declared name; a field is its member name in snake case, with a
    /// `#[serde(rename)]` to the member name. An enum variant is its string literal in upper
    /// camel case: every character that cannot be in an identifier becomes `_` (parentheses
    /// are dropped), the text is split at each `_`, and each part gets a capital first letter
    /// and keeps the case of the rest (`delete-only` -> `DeleteOnly`, `LA_Chat` -> `LAChat`,
    /// `ios` -> `Ios`); an empty name or one starting with a digit takes a leading `_`, and
    /// `Self` becomes `SelfValue`. The empty literal is the variant `Empty`, and a literal with
    /// no letter or digit is the variant `Symbol`. Each variant whose name differs from
    /// its literal carries `#[serde(rename = "<literal>")]`, so the wire form is the literal.
    /// A literal listed twice gives one variant. When two literals give the same name, the
    /// first in declaration order keeps it and the next take `2`, `3`, … (`Foo`, `Foo2`). The
    /// first variant is the `Default`.
    ///
    /// After placement, two types that would have the same Rust name in one module are each
    /// moved to a child module named for the file that declares them, in snake case
    /// (`metadata::flows::flows_b::FlowShared`); two such types from one file take their
    /// namespaces' names as a prefix instead. The prefix is the full path of the enclosing
    /// namespaces, outermost first, each in upper camel case, placed directly before the
    /// type's own name with no separator (`ZzAlpha.ZzShared` -> `ZzAlphaZzShared`,
    /// `Outer.Inner.ZzShared` -> `OuterInnerZzShared`). The split does not change features: a child
    /// module is gated on its parent's feature.
    ///
    /// # Placement
    ///
    /// Types are placed by use, not by name: a module holds its components and the nested
    /// types and enums only they use, so a feature compiles what its components need. Every
    /// step works on sets and names, never on input order, so the result is deterministic.
    /// The members of a cycle of types that are not homes have the same sets below, so they
    /// share one module.
    ///
    /// 0. **Indexes.** A type named in [`INDEX_TYPES`](crate::categories::INDEX_TYPES) is an
    ///    index (kind [`TypeKind::Index`]): it lives in `cross_category::<index in snake case>`
    ///    behind a feature of that leaf name, which enables every feature its fields' types are
    ///    gated on, and only `all-types` enables it. Every step below ignores an index: it is not in
    ///    any walk, any *above* or *below*, or any type's set of referrers, so no type's module
    ///    depends on whether an index mentions it.
    /// 1. **Homes.** A metadata component, a settings type or a Tooling record is a *home*,
    ///    and so is a *root*: a type that is not a home, that no home's walk passes through,
    ///    and that no other such type refers to (of a cycle of such types, the member with the
    ///    smallest Salesforce name), such as `DeployResult`. A home's *category* is the one its
    ///    requirement gives it (see [`with_requirements`](DeclarationSources::with_requirements)),
    ///    else the one its name matches, else `uncategorized`; a home lives in its category's
    ///    module. The *walk*
    ///    from a type follows its field targets and bases, passing through types that are not
    ///    homes and stopping at, without entering, a home.
    /// 2. **Above and below.** For a type `T` that is not a home, *above* is the set of
    ///    categories of the homes whose walk passes through `T`, and *below* is the set of
    ///    categories of the homes at which `T`'s own walk stops. Since roots are homes, every
    ///    type that is neither a home nor an index has a category above.
    /// 3. **Types with homes below.** When *below* is not empty: if *above* and *below* share
    ///    a category, `T` lives in the module of the smallest such category; else, if *below*
    ///    holds one category, `T` lives in its module; else `T` gets a module of its own,
    ///    `cross_category::<T in snake case>` (for a cycle, the member with the smallest
    ///    Salesforce name), whose feature has the same leaf name. Each category above then
    ///    enables `T`'s feature, as a home holding a home would.
    /// 4. **The rest.** Every other type is placed after the types that refer to it (a cycle
    ///    as one): one module among those types, and `T` lives there; two or more, or
    ///    `common` among them, and `T` lives in `common`.
    ///
    /// So `cross_category::` holds only indexes and the types of step 3 whose *below* spans
    /// several categories, none of them above. A root holding a home of another category
    /// makes its category's feature enable that category, as a component holding a component
    /// does.
    ///
    /// On today's inputs, with the index `ApiSchemaTypes` ignored, the Metadata API requests
    /// and results are roots of the `metadata_api` category, and live in
    /// `metadata::metadata_api`: `DeployResult`, `AsyncResult`, `ReadResult`, `SaveResult`
    /// and the others. What only they reach lives there too: `DeployDetails`,
    /// `DeployMessage`, `RetrieveResult` and `FileProperties` (reached through
    /// `DeployDetails.retrieveResult`), `RunTestsResult` and its coverage types, `Error`, and
    /// `StatusCode`, which only these results hold. `FlowProcessType`, held by `Flow` and by
    /// `FlowCoverageResult`, has `flows` and `metadata_api` above and lives in `common`, so
    /// `metadata_api` does not enable `flows`. `ReadResult` holds the base `Metadata`, which
    /// many categories reach and which lives in `common`; every feature enables `common`, so
    /// `ReadResult` needs no module of its own. `RetrieveRequest` holds the component
    /// `Package`, so `metadata_api` enables that component's category.
    ///
    /// What placement guarantees, and what tests check on any input:
    ///
    /// - No type in `common` has a field or a base whose type is gated by a feature other than
    ///   `common`: a type in `common` has empty *below*, so it holds no home, and step 4 puts
    ///   every type it holds in `common` too.
    /// - A category feature enables another only when a home of the first, a component or a
    ///   root, reaches a home of the second by a walk; a cross-category feature is enabled
    ///   only by the categories above its type and enables only the categories below it,
    ///   `common` and other cross-category features. So the module graph has a cycle only
    ///   where homes of two categories reach each other, and then those features merge (rule
    ///   4 of [`Generation::features`]). A root can cause a merge: the root
    ///   `ApexResult = { obj: CustomObjectComp }` of `apex`, with
    ///   `CustomObjectComp = Metadata & { apex: ApexComp }`, makes `apex` enable `objects`
    ///   while `objects` enables `apex`, so the two become `apex+objects`. The committed
    ///   crate's test asserts that today's inputs produce no merged feature.
    /// - Only `all-types` enables the feature of an index.
    /// - Adding a field to an index, or removing one, moves no type.
    ///
    /// For two types `P` and `Q` that are not homes and refer to each other, `P` holding an
    /// apex component and `Q` a flows component, *below* is `{apex, flows}` for both: held
    /// only by an objects component they share `cross_category::p`, which enables `apex` and
    /// `flows`; held by an apex component they live in `metadata::apex`, and `apex` enables
    /// `flows`; held by an apex and a flows component they live in `metadata::apex`, `apex`
    /// and `flows` enable each other, and the two merge, because each category's components
    /// reach the other's.
    ///
    /// A type's module therefore changes when a component of another category starts to use
    /// it, to `common` or to a category below it. Its descriptor, found by Salesforce name,
    /// and its re-export at the crate root do not change; a Rust name that two types share is
    /// not re-exported and is listed in [`Generation::shared_rust_names`].
    ///
    /// # Errors
    ///
    /// Returns [`GenerationError`] for an ambiguous reference, an import or intersection base
    /// that does not resolve, an inline object type whose generated name is taken, a merged
    /// feature name over [`MAX_MERGED_FEATURE_NAME_LEN`] characters, an input that does not
    /// parse, a manifest that does not parse or whose markers or features are wrong, a symbolic
    /// link on the path of a file to write or at the manifest's path
    /// ([`GenerationError::SymbolicLink`]), or a failed read or write.
    ///
    /// Every file's content, the manifest's new text and the generated files to delete are
    /// computed before the first write. When an error comes from that computation, no file
    /// under the output directory and no manifest has been created, changed or removed. A
    /// failed write or deletion can leave some files written; each file is written whole, to a
    /// temporary file that replaces it by a rename, so none is left truncated.
    pub fn generate(&self, output: &OutputCrate) -> Result<Generation, GenerationError> {
        self.generate_formatted(output, |text| Ok(text.to_owned()))
    }

    /// Generates as [`generate`](Self::generate) does, with the text of every emitted Rust file
    /// passed through `format` first.
    ///
    /// `format` receives the emitted text of one file and returns the text to write. The
    /// comparison with the file on disk, and so the decision to write it, is made on the
    /// returned text, so a run whose formatted output equals the disk writes nothing. The first
    /// line of the returned text must be the generated-file header, which the removal of stale
    /// files looks for. The closure is called for every file, in ascending order of path,
    /// before any file is written.
    ///
    /// # Errors
    ///
    /// Returns [`GenerationError::Format`] for the first file, in ascending order of path, that
    /// `format` refuses, [`GenerationError::FormattedWithoutHeader`] for the first file whose
    /// returned text does not have the header as its first line, and the errors of
    /// [`generate`](Self::generate). Nothing is written then.
    pub fn generate_formatted<F>(
        &self,
        output: &OutputCrate,
        format: F,
    ) -> Result<Generation, GenerationError>
    where
        F: Fn(&str) -> Result<String, FormatterError>,
    {
        let overlays = overlays::read(self.overlays())?;
        let program = Program::read(self)?;
        let (mut model, cycle_exclusions) = self.build_model(&program)?;
        model.list_semantics =
            list_semantics::resolve(&model, self.registry(), self.registry_presets())?;
        if self.checks_categories() {
            tables::check_categories(&model)?;
        }
        if self.checks_overlays() {
            tables::check_overlays(&model, &overlays)?;
        }
        let features = Features::of(&model)?;
        let manifest = output
            .manifest()
            .map(|path| manifest::read(path).map(|text| (path, text)))
            .transpose()?;
        let api_version =
            crate::sobjects::committed_api_version().map_err(|e| GenerationError::Io {
                path: Path::new(env!("CARGO_MANIFEST_DIR")).join("describe/api-version.txt"),
                source: std::io::Error::other(e.to_string()),
            })?;
        let versions = Versions::new(self.api_versions(), &api_version)?.table(&model.types);
        let requirement_table = RequirementTable::of(
            self.requirements(),
            self.baseline(),
            self.registry(),
            &model.types,
        );
        let (declarations, unlisted_declarations) = DeclarationFacts::of(&model, self)?;
        let declared = declared_items(&model, &api_version)?;
        let documents = self
            .registry()
            .map(|registry| documents::resolve(&model, registry))
            .unwrap_or_default();
        let emitted = emit::files(
            &model,
            &features,
            Documentation {
                overlays: &overlays,
                pages: self.documentation_pages(),
            },
            &declared,
            &documents.types,
            &api_version,
            emit::Tables {
                versions: &versions,
                requirements: &requirement_table,
                declarations: &declarations,
                settings: &SettingsTable::of(&model, &features)?,
            },
        );
        let emitted = format_files(output.source_dir(), emitted, &format)?;
        let manifest = manifest
            .map(|(path, text)| {
                // A declared type that holds a secret makes its feature pull `secrecy`.
                let mut table = features.table.clone();
                for (id, items) in &declared {
                    if items.secret {
                        if let Some(t) = model.types.get(*id) {
                            table
                                .entry(features.of_category(&t.feature).to_owned())
                                .or_default()
                                .insert("dep:secrecy".to_owned());
                        }
                    }
                }
                manifest::with_features(path, &text, &table).map(|new_text| (path, new_text))
            })
            .transpose()?;
        reject_links(
            output.source_dir(),
            emitted.keys(),
            manifest.as_ref().map(|(path, _)| *path),
        )?;
        let stale = stale_files(output.source_dir(), emitted.keys())?;
        let mut files_written = Vec::new();
        for (relative, text) in &emitted {
            let path = output.source_dir().join(relative);
            if write(&path, text)? {
                files_written.push(path);
            }
        }
        if let Some((path, text)) = &manifest {
            if write(path, text)? {
                files_written.push(path.to_path_buf());
            }
        }
        let files_removed = remove_files(output.source_dir(), stale)?;
        let requirements = self.requirements_report(&model, cycle_exclusions);
        Ok(describe(
            &model,
            &features,
            &documents,
            files_written,
            files_removed,
            requirements,
            Tabled {
                unlisted: Unlisted {
                    api_versions: versions.lacking,
                    requirements: requirement_table.unlisted,
                    declarations: unlisted_declarations,
                    documentation_pages: documentation_table::pages_of_no_type(
                        &model,
                        self.documentation_pages(),
                    ),
                },
                declarations,
            },
        ))
    }

    /// The model of `program`, placed by the categories of [`categorizer`](Self::categorizer)
    /// less the requirement categories that would make two Cargo features depend on each other,
    /// and those exclusions.
    pub(super) fn build_model(
        &self,
        program: &Program,
    ) -> Result<(Model, Vec<CycleExclusion>), GenerationError> {
        let mut categorizer = self.categorizer()?;
        let mut excluded: BTreeMap<String, CycleExclusion> = BTreeMap::new();
        loop {
            let mut model = Model::build(program, categorizer.clone(), self.registry())?;
            let culprits = cycle_culprits(&model);
            let names: BTreeSet<String> = culprits
                .into_iter()
                .filter(|culprit| categorizer.is_assigned(&culprit.component))
                .map(|culprit| {
                    let name = culprit.component.clone();
                    excluded.entry(name.clone()).or_insert(culprit);
                    name
                })
                .collect();
            if names.is_empty() {
                text_kinds::apply(&mut model, self.text_kinds(), self.documentation_pages())?;
                return Ok((model, excluded.into_values().collect()));
            }
            categorizer = categorizer.without(&names);
        }
    }

    /// The report of what `model`'s categorizer did with the requirements.
    fn requirements_report(
        &self,
        model: &Model,
        cycle_exclusions: Vec<CycleExclusion>,
    ) -> RequirementsReport {
        let gated_components = model
            .types
            .iter()
            .filter(|t| matches!(t.kind, TypeKind::MetadataComponent | TypeKind::Settings))
            .filter(|t| {
                t.salesforce_name
                    .as_deref()
                    .is_some_and(|name| model.categorizer.is_assigned(name))
            })
            .count();
        RequirementsReport {
            requirements_given: self.has_requirements(),
            baseline_given: model.categorizer.baseline_given(),
            gated_components,
            baseline_listed: model.categorizer.baseline_listed().to_vec(),
            cycle_exclusions,
            merges: model.categorizer.merges(),
        }
    }

    /// Returns each `[[correction]]` of the omissions that changes nothing of the element the
    /// source declares but its optionality, as the name of the type and the name of the
    /// element, and writes nothing.
    ///
    /// Such a correction keeps the type and the list shape the source declares for an element
    /// it declares required, and makes the element optional. The declared type is compared as
    /// the generator resolves it, not as text: a `number` that an addition makes an `int` is
    /// kept by `type = "int"`. The evidence of such a correction is a document that omits the
    /// element, where the evidence of every other correction is a document that holds it.
    ///
    /// # Errors
    ///
    /// Returns the error [`generate`](Self::generate) returns for sources it cannot read or
    /// merge.
    pub fn corrections_that_only_make_optional(
        &self,
    ) -> Result<BTreeSet<(String, String)>, GenerationError> {
        Ok(Program::read(self)?.made_optional)
    }

    /// Returns the descriptor of every type [`generate`](Self::generate) would write and the
    /// declared type of each object of `describes` that has one, and writes nothing.
    pub(crate) fn declared_facts(
        &self,
        describes: &[(SObjectApi, &DescribeSObject)],
    ) -> Result<(Vec<TypeDescriptor>, Vec<DeclaredRecord>), GenerationError> {
        let program = Program::read(self)?;
        let (mut model, _) = self.build_model(&program)?;
        model.list_semantics =
            list_semantics::resolve(&model, self.registry(), self.registry_presets())?;
        let features = Features::of(&model)?;
        let records = declared_records(&model, describes)
            .into_iter()
            .map(|(_, record)| record)
            .collect();
        let documents = Documents::default();
        Ok((
            describe(
                &model,
                &features,
                &documents,
                Vec::new(),
                Vec::new(),
                RequirementsReport::default(),
                Tabled::default(),
            )
            .types,
            records,
        ))
    }

    /// The declarations `generate_from_typescript` reads by default, under the workspace
    /// directory `root`: `@salesforce/types`' `metadata.d.ts`, `@salesforce/packaging`'s
    /// interfaces and `sf-typegen/declarations`.
    pub(crate) fn of_workspace(root: &Path) -> Result<Self, GenerationError> {
        let package = |name: &str| {
            super::PackageName::new(name).map_err(|error| GenerationError::Io {
                path: root.to_path_buf(),
                source: std::io::Error::other(error.to_string()),
            })
        };
        let types_root = root.join("node_modules/@salesforce/types/lib");
        let mut sources = vec![
            super::DeclarationSource::listed(
                package("@salesforce/types")?,
                &types_root,
                [PathBuf::from("metadata.d.ts")],
            )
            .with_export("metadata", "metadata.d.ts"),
            super::DeclarationSource::all_under_root(
                package("@salesforce/packaging")?,
                root.join("node_modules/@salesforce/packaging/lib/interfaces"),
            ),
        ];
        let invalid = |error: &dyn std::fmt::Display| GenerationError::Io {
            path: root.to_path_buf(),
            source: std::io::Error::other(error.to_string()),
        };
        let declarations = root.join(WORKSPACE_DECLARATIONS);
        if declarations.is_dir() {
            let path = super::RepositoryPath::new(WORKSPACE_DECLARATIONS)
                .map_err(|error| invalid(&error))?;
            sources.push(
                super::DeclarationSource::declaration_directory(declarations, path)
                    .map_err(|error| invalid(&error))?,
            );
        }
        DeclarationSources::new(sources)
            .map_err(|error| GenerationError::Io {
                path: root.to_path_buf(),
                source: std::io::Error::other(error.to_string()),
            })?
            .with_requirement_files(
                &root.join(REQUIREMENTS_FILE),
                &root.join(REQUIREMENT_CATEGORIES_FILE),
                &root.join(BASELINE_FILE),
            )
    }
}

/// The directory of the workspace's own declarations, as a path under the workspace root.
const WORKSPACE_DECLARATIONS: &str = "sf-typegen/declarations";

/// Why a generation stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GenerationError {
    /// A field names a type that two global scripts declare, and TypeScript's scoping rule
    /// picks neither (no `import` in the referencing file and no declaration of its own).
    #[error("{owner}.{field} names `{type_name}`, which is declared in each of {declared_in:?}")]
    AmbiguousReference {
        /// The type that declares the field.
        owner: String,
        /// The field.
        field: String,
        /// The ambiguous name.
        type_name: String,
        /// Every input file that declares the name.
        declared_in: Vec<PathBuf>,
    },
    /// An intersection or `extends` clause names a base that resolves to no declaration.
    #[error("{owner} is an intersection with `{base}`, which no input file declares")]
    UnresolvedBase {
        /// The intersection type.
        owner: String,
        /// The base it names.
        base: String,
    },
    /// An `import` names a module that belongs to the inputs (a relative path, or a package
    /// among the sources) but that no input file is, by TypeScript's file lookup.
    #[error("{} imports `{specifier}`, which resolves to no input file", file.display())]
    UnresolvedImport {
        /// The importing file.
        file: PathBuf,
        /// The module specifier as written.
        specifier: String,
    },
    /// An `import` names a declaration that the imported file neither declares nor
    /// re-exports.
    #[error("{} imports `{name}` from `{specifier}`, which does not export it", file.display())]
    NotExported {
        /// The importing file.
        file: PathBuf,
        /// The module specifier as written.
        specifier: String,
        /// The imported name.
        name: String,
    },
    /// The struct generated for an inline object type would take the name of a declared type.
    #[error("{owner}.{field} is an inline object type, and its struct name `{name}` is taken")]
    InlineObjectNameTaken {
        /// The type that declares the field.
        owner: String,
        /// The field whose type is the inline object type.
        field: String,
        /// The struct name, the owner's name followed by the field's name in Pascal case.
        name: String,
    },
    /// Two generated types have the name of one TypeScript declaration, so a
    /// [`DeclaredSchema`](super::DeclaredSchema) cannot hold both under it.
    #[error("two generated types have the name `{name}`")]
    DuplicateDeclaredName {
        /// The name.
        name: String,
    },
    /// A field of a generated type holds a generated type that the model does not have.
    #[error("{owner}.{field} holds a type that is not among the generated types")]
    FieldTypeNotGenerated {
        /// The type that declares the field.
        owner: String,
        /// The field's wire name.
        field: String,
    },
    /// A base of a generated type is not a generated type with a TypeScript name.
    #[error("{owner} has a base that is not a generated type with a declared name")]
    BaseNotDeclared {
        /// The type that has the base.
        owner: String,
    },
    /// The baseline file is not a baseline file.
    #[error("{} is not a baseline types file", path.display())]
    Baseline {
        /// The baseline file.
        path: PathBuf,
        /// The reader's error.
        #[source]
        source: BaselineReadError,
    },
    /// The manifest does not have the two marker comments around its generated features.
    #[error(
        "{} must have the line `{}` and, after it, the line `{}`, each once",
        path.display(),
        manifest::BEGIN,
        manifest::END
    )]
    ManifestMarkers {
        /// The manifest.
        path: PathBuf,
    },
    /// A generated feature, or a feature it enables, has a name outside `A-Z`, `a-z`, `0-9`,
    /// `_`, `-` and `+`, which cannot be written into the manifest as it is.
    #[error("{}: `{name}` is not a feature name", path.display())]
    InvalidFeatureName {
        /// The manifest.
        path: PathBuf,
        /// The name.
        name: String,
    },
    /// The lines between the markers are not in the `[features]` table of the manifest, so a
    /// generated feature would be a key of another table.
    #[error("{}: the generated feature `{feature}` is not in the `[features]` table; put both markers inside it", path.display())]
    FeatureOutsideFeaturesTable {
        /// The manifest.
        path: PathBuf,
        /// A generated feature that the table does not have as generated.
        feature: String,
    },
    /// A feature that the manifest keeps by hand enables a feature the manifest does not define.
    #[error("{}: the feature `{feature}` enables `{enables}`, which no feature of the manifest defines", path.display())]
    UnknownFeature {
        /// The manifest.
        path: PathBuf,
        /// The hand-kept feature.
        feature: String,
        /// The feature it enables that does not exist.
        enables: String,
    },
    /// A generated feature enables `dep:<dependency>`, and the manifest has no optional
    /// dependency of that name, so Cargo would refuse the manifest.
    #[error("{}: the generated feature `{feature}` enables `dep:{dependency}`, and the manifest has no optional dependency `{dependency}`", path.display())]
    UnknownDependency {
        /// The manifest.
        path: PathBuf,
        /// The generated feature.
        feature: String,
        /// The dependency it enables.
        dependency: String,
    },
    /// The requirements file is not a requirements file.
    #[error("{} is not a type requirements file", path.display())]
    Requirements {
        /// The requirements file.
        path: PathBuf,
        /// The reader's error.
        #[source]
        source: RequirementsReadError,
    },
    /// The file of ignored features is not one.
    #[error("{} is not a requirement categories file", path.display())]
    IgnoredFeatures {
        /// The file.
        path: PathBuf,
        /// The reader's error.
        #[source]
        source: CategorizerError,
    },
    /// The requirements do not give categories.
    #[error(transparent)]
    Categories(#[from] CategorizerError),
    /// The schema additions do not apply to the declarations.
    #[error(transparent)]
    Additions(#[from] AdditionsError),
    /// The omissions do not apply to the declarations and the additions.
    #[error(transparent)]
    Omissions(#[from] OmissionsError),
    /// The input that declared a type, a field or an enum value cannot be stated.
    #[error(transparent)]
    DeclarationFacts(#[from] DeclarationFactsError),
    /// The settings types cannot be listed.
    #[error(transparent)]
    SettingsListing(#[from] SettingsListingError),
    /// A child type of the registry or of a preset states a set that the declarations do not
    /// hold, or two statements give one list different keys.
    #[error(transparent)]
    ListSemantics(#[from] list_semantics::ListSemanticsError),
    /// An entry of the text kinds names no string field of the declarations, or a page of a
    /// type that has no reference page.
    #[error(transparent)]
    TextKinds(#[from] text_kinds::TextKindsError),
    /// The API version history does not apply to the generation.
    #[error(transparent)]
    ApiVersions(#[from] SupportedVersionsError),
    /// A metadata component or settings type is claimed by no category, and the generation
    /// checks the categories ([`DeclarationSources::with_checked_categories`]).
    #[error("no category claims the components {names:?}; add each to a category of the categories table")]
    UncategorizedComponents {
        /// The Salesforce names, in ascending order.
        names: Vec<String>,
    },
    /// An entry of the documentation overlays names a type the generation does not write, or a
    /// member that the type does not have, and the generation checks the overlays
    /// ([`DeclarationSources::with_checked_overlays`]).
    #[error(
        "the overlays have entries that match no generated type or field: {entries:?}; remove them"
    )]
    UnmatchedOverlays {
        /// Each entry as `Type` or `Type.member`, in ascending order.
        entries: Vec<String>,
    },
    /// A type name listed by a category names no declared type, and the generation checks the
    /// categories ([`DeclarationSources::with_checked_categories`]).
    #[error("the categories list types that no declaration declares: {entries:?}; remove them")]
    UnmatchedCategoryEntries {
        /// Each entry as `category: Type`, in ascending order.
        entries: Vec<String>,
    },
    /// The features of one strongly connected component would merge into a feature whose name
    /// is longer than [`MAX_MERGED_FEATURE_NAME_LEN`] characters.
    #[error(
        "merging the features {members:?} gives the name `{name}`, longer than {MAX_MERGED_FEATURE_NAME_LEN} characters"
    )]
    MergedFeatureNameTooLong {
        /// The merged name, the members joined with `+`.
        name: String,
        /// The member features, in ascending order.
        members: Vec<String>,
    },
    /// An input file is not valid TypeScript.
    #[error("{} is not valid TypeScript: {message}", file.display())]
    Parse {
        /// The input file.
        file: PathBuf,
        /// The parser's diagnostic.
        message: String,
    },
    /// The manifest is not valid TOML.
    #[error("{} is not valid TOML", path.display())]
    Manifest {
        /// The manifest.
        path: PathBuf,
        /// The TOML parser's error.
        #[source]
        source: toml_edit::TomlError,
    },
    /// The documentation overlays are not TOML of the form
    /// [`DeclarationSources::with_overlays`] describes.
    #[error("{} is not a documentation overlay file", path.display())]
    Overlays {
        /// The overlay file.
        path: PathBuf,
        /// The TOML reader's error.
        #[source]
        source: toml_edit::de::Error,
    },
    /// A symbolic link lies on the path of a file the generation would write, or at the
    /// manifest's path, so a write would reach a place outside the output directory or replace
    /// the link.
    #[error("{} is a symbolic link; the generator writes only to real paths", path.display())]
    SymbolicLink {
        /// The first symbolic link on the path, from the output directory down.
        path: PathBuf,
    },
    /// The formatter given to [`DeclarationSources::generate_formatted`] refused a file.
    #[error("cannot format {}", path.display())]
    Format {
        /// The file that would have been written.
        path: PathBuf,
        /// The formatter's error.
        #[source]
        source: FormatterError,
    },
    /// The formatter given to [`DeclarationSources::generate_formatted`] returned text whose
    /// first line is not the generated-file header, so a later run would not recognise the file
    /// as generated and would never remove it.
    #[error("the formatted text of {} does not begin with the generated-file header", path.display())]
    FormattedWithoutHeader {
        /// The file that would have been written.
        path: PathBuf,
    },
    /// Reading an input or writing an output failed.
    #[error("cannot access {}", path.display())]
    Io {
        /// The file or directory.
        path: PathBuf,
        /// The operating system's error.
        #[source]
        source: std::io::Error,
    },
}
