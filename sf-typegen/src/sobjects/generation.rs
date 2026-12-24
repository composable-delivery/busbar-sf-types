//! [`SObjectGeneration`]: from committed describe files to record modules.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::declared_record::DeclaredRecord;
use super::filter::check_committed;
use super::record_module::{string_literal, ObjectPlan};
use super::{
    tooling_conflicts, DescribeSObject, FilterError, InapplicableReason, SObjectApi, SObjectName,
    StatedList, ToolingConflict,
};
use crate::declarations::TypeDescriptor;

/// The crate the records are generated into, which decides their paths and the filter's
/// rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SObjectTarget {
    /// `busbar-sf-types` itself: items are named by `crate::` paths, every object must be in
    /// [`SOBJECTS`](crate::categories::SOBJECTS), and only standard schema is kept.
    BusbarSfTypes,
    /// A user's crate that depends on `busbar-sf-types`: items are named by
    /// `::busbar_sf_types::` paths, any object may be generated, and the org's custom and
    /// namespaced fields are kept, because the records are of the user's own org.
    DependentCrate,
}

/// Where a generation writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SObjectOutput {
    /// The directory that receives `<module>.rs` for each object, `mod.rs` and
    /// `object_table.rs`, such as `crates/sf-types/src/sobjects`.
    pub module_dir: PathBuf,
    /// The manifest whose `[features]` table receives one `sobject-<kebab name>` feature per
    /// object, rewritten with `toml_edit` so every other byte is kept; `None` writes no
    /// feature, for a user's crate that compiles every generated module.
    pub manifest: Option<PathBuf>,
}

/// The record modules generated from the describes of a set of objects.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::categories::SOBJECTS;
/// use sf_typegen::sobjects::{SObjectGeneration, SObjectName, SObjectOutput, SObjectTarget};
///
/// let generation = SObjectGeneration::read(
///     "sf-typegen/describe".as_ref(),
///     SOBJECTS
///         .iter()
///         .map(|listed| (listed.api, SObjectName::from_static(listed.api_name))),
///     SObjectTarget::BusbarSfTypes,
/// )?;
/// let written = generation.write(&SObjectOutput {
///     module_dir: "crates/sf-types/src/sobjects".into(),
///     manifest: Some("crates/sf-types/Cargo.toml".into()),
/// })?;
/// println!("{} objects", written.len());
/// # Ok::<(), sf_typegen::sobjects::SObjectGenerationError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SObjectGeneration {
    api_version: String,
    target: SObjectTarget,
    objects: Vec<(SObjectApi, DescribeSObject)>,
    /// The SHA-256 of the describe files read, as `SnapshotSource::input_sha256` states it.
    input_sha256: String,
    /// Every declared type of `busbar-sf-types`, for that target.
    declared_types: Vec<TypeDescriptor>,
    /// The declared type of each object read that has one (`ListedSObject::declared_type`).
    declared_records: Vec<DeclaredRecord>,
}

impl SObjectGeneration {
    /// Reads `describe_dir/api-version.txt` and, for each `(api, name)` of `objects`,
    /// `describe_dir/rest/<name>.json` or `describe_dir/tooling/<name>.json`, and checks each
    /// with the rules of [`filter`](super::filter) for `target`.
    ///
    /// Each name is an [`SObjectName`], so it is a plain identifier and never a path out of
    /// `describe_dir`. A pair given twice is read once.
    ///
    /// # Errors
    ///
    /// | Variant | Cause |
    /// |---|---|
    /// | [`Io`](SObjectGenerationError::Io) | a file cannot be read |
    /// | [`MissingDescribe`](SObjectGenerationError::MissingDescribe) | an object has no describe file |
    /// | [`Filter`](SObjectGenerationError::Filter) | a committed describe breaks a rule of [`filter`](super::filter): it was not filtered, or was edited by hand |
    /// | [`InapplicableListEntry`](SObjectGenerationError::InapplicableListEntry) | an entry of `SECRET_FIELDS`, `VALUE_TYPE_FIELDS` or `ORG_VALUED_PICKLISTS` names an object not in `SOBJECTS`, or names an object read here and applies to none of its fields |
    pub fn read(
        describe_dir: &Path,
        objects: impl IntoIterator<Item = (SObjectApi, SObjectName)>,
        target: SObjectTarget,
    ) -> Result<Self, SObjectGenerationError> {
        let version_path = describe_dir.join("api-version.txt");
        let version = read_text(&version_path)?;
        let mut wanted: Vec<(SObjectApi, SObjectName)> = objects.into_iter().collect();
        wanted.sort_by(|a, b| (a.0, a.1.as_str()).cmp(&(b.0, b.1.as_str())));
        wanted.dedup();
        let mut hashed: Vec<(String, Vec<u8>)> =
            vec![("api-version.txt".to_owned(), version.clone().into_bytes())];
        let mut read = Vec::with_capacity(wanted.len());
        for (api, name) in wanted {
            let relative = format!("{}/{}.json", api_folder(api), name.as_str());
            let path = describe_dir.join(&relative);
            if !path.is_file() {
                return Err(SObjectGenerationError::MissingDescribe {
                    api,
                    api_name: name.as_str().to_owned(),
                    describe_dir: describe_dir.to_path_buf(),
                });
            }
            let text = read_text(&path)?;
            let filter_error = |source: FilterError| SObjectGenerationError::Filter {
                path: path.clone(),
                source,
            };
            let describe: DescribeSObject = serde_json::from_str(&text).map_err(|error| {
                filter_error(FilterError::Parse {
                    line: error.line(),
                    column: error.column(),
                    category: error.classify().into(),
                })
            })?;
            check_committed(&describe, api, target).map_err(filter_error)?;
            hashed.push((relative, text.into_bytes()));
            read.push((api, describe));
        }
        check_stated_lists(&read)?;
        let (declared_types, declared_records) = declared_facts(&read, target)?;
        Ok(Self {
            api_version: version.trim().to_owned(),
            target,
            objects: read,
            input_sha256: input_sha256(&hashed),
            declared_types,
            declared_records,
        })
    }

    /// Returns the API version of the describes, such as `68.0`.
    #[must_use]
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the objects read, ordered by API, then API name.
    #[must_use]
    pub fn objects(&self) -> &[(SObjectApi, DescribeSObject)] {
        &self.objects
    }

    /// Returns the differences between each Tooling object's describe and the declared type
    /// of the same name that `busbar-sf-types` already has, such as `PackageInstallRequest`.
    ///
    /// The describe adds its facts to the declared type instead of generating a second one;
    /// see [`tooling_conflicts`](super::tooling_conflicts) for how each difference is settled.
    #[must_use]
    pub fn tooling_conflicts(&self) -> Vec<ToolingConflict> {
        self.objects
            .iter()
            .filter(|(api, _)| *api == SObjectApi::Tooling)
            .flat_map(|(_, describe)| {
                self.declared_types
                    .iter()
                    .filter(|declared| {
                        declared.kind == crate::declarations::TypeKind::ToolingRecord
                    })
                    .filter(|declared| {
                        declared.salesforce_name.as_deref() == Some(describe.name.as_str())
                    })
                    .flat_map(|declared| tooling_conflicts(describe, declared))
            })
            .collect()
    }

    /// Writes one module per object, `mod.rs`, `object_table.rs` and the features, and
    /// returns what it wrote, ordered as [`objects`](Self::objects).
    ///
    /// For each object the module holds the record, `<Object>Field`, one
    /// `<Object><Field>Value` enum per restricted picklist, `<Object>WithoutSecrets` when a
    /// field is secret, and `<OBJECT>_SOBJECT_DESCRIPTOR`, in the form of
    /// `busbar_sf_types::sobjects::permission_set_assignment`. Every file is formatted with
    /// `rustfmt`. The rules every object follows:
    ///
    /// | Rule | What is written |
    /// |---|---|
    /// | `New<Object>` | only when the describe's object `createable` is `true`; `Organization` and `SubscriberPackageVersion` get none. `ScratchOrgInfo` (18 createable fields) gets one |
    /// | descriptors | built with `SObjectDescriptor::new`, `SObjectFieldDescriptor::new`, `ChildRelationship::new` and their `with_` methods, never a struct literal, so the same text compiles in a dependent crate; a fact with its empty value is not written |
    /// | names | the record descriptor static is `<OBJECT>_SOBJECT_DESCRIPTOR`, `pub`; a name already used in the module is [`NameCollision`](SObjectGenerationError::NameCollision) |
    /// | declared type (`ListedSObject::declared_type`) | no struct and no value enum here: `pub use` of the declared struct, then `<Object>Field`, `New<Object>`, the static and `impl Record`, behind `sobject-<kebab> = [<declared feature>]`; the declarations generator writes the struct from the same describe |
    /// | field enum | `impl RecordField` names its record: `type Record = <Object>;` |
    /// | picklists | a closed `<Object><Field>Value: ListedValue` (no `Unrecognized`); `New<Object>` holds it, the record holds `Picklist<…>` |
    /// | value types | a [`VALUE_TYPE_FIELDS`](super::VALUE_TYPE_FIELDS) entry's type where its scope says; the object's feature turns on the type's feature |
    /// | derives | `PartialEq`, `Eq`, `Hash` as far as [`RustType::equality`](super::RustType::equality) allows, on the record, `…WithoutSecrets` and `New<Object>` |
    /// | relationships | `references::*` and `children::*`, as `busbar_sf_types::sobjects::{Reference, Children}` state |
    /// | facts | every capability fact is the snapshot's, so a field the snapshot's user could not create is absent from `New<Object>` and an `Option` on the record |
    ///
    /// | Field | In the record | In `New<Object>` |
    /// |---|---|---|
    /// | secret, createable | `Option<SecretString>` | left out; listed in `SUPPLIED_AT_SEND`, descriptor `supplied_at_send: true` |
    /// | secret, not createable | `Option<SecretString>` | left out, as every field that is not createable |
    /// | `datetime` | `Option<DateTime>` | `DateTime`, an `Option` unless required |
    ///
    /// So no `New<Object>` holds a secret, and each is `Serialize`, `Deserialize`, `Debug`
    /// and `JsonSchema`.
    ///
    /// # Errors
    ///
    /// [`Io`](SObjectGenerationError::Io) when a file cannot be written,
    /// [`Manifest`](SObjectGenerationError::Manifest) when the manifest does not parse, and
    /// [`NameCollision`](SObjectGenerationError::NameCollision), before anything is written,
    /// when two generated items in one module, or two descriptor statics, would receive the
    /// same Rust name under the naming rules.
    pub fn write(
        &self,
        output: &SObjectOutput,
    ) -> Result<Vec<GeneratedObject>, SObjectGenerationError> {
        let mut plans: Vec<ObjectPlan<'_>> = self
            .objects
            .iter()
            .map(|(api, describe)| {
                let declared = self
                    .declared_records
                    .iter()
                    .find(|record| record.api_name == describe.name);
                ObjectPlan::new(*api, describe, self.target, &self.api_version, declared)
            })
            .collect();
        let peers: Vec<_> = plans.iter().map(ObjectPlan::peer).collect();
        for plan in &mut plans {
            plan.peers.clone_from(&peers);
        }
        check_names(&plans, &self.declared_types)?;
        let gated = output.manifest.is_some();
        let mut written = Vec::new();
        for plan in &plans {
            let path = output.module_dir.join(format!("{}.rs", plan.module));
            write_text(&path, &plan.module_text())?;
            written.push(path);
        }
        let mod_path = output.module_dir.join("mod.rs");
        let existing = match std::fs::read_to_string(&mod_path) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => {
                return Err(SObjectGenerationError::Io {
                    path: mod_path,
                    source,
                })
            }
        };
        write_text(
            &mod_path,
            &mod_rs(existing.as_deref(), &module_lines(&plans, gated)),
        )?;
        written.push(mod_path);
        if self.target == SObjectTarget::BusbarSfTypes {
            let table = output.module_dir.join("object_table.rs");
            write_text(
                &table,
                &object_table(&plans, &self.api_version, &self.input_sha256),
            )?;
            written.push(table);
        }
        rustfmt(&written)?;
        if let Some(manifest) = &output.manifest {
            let text = read_text(manifest)?;
            let document: toml_edit::DocumentMut =
                text.parse()
                    .map_err(|source| SObjectGenerationError::Manifest {
                        path: manifest.clone(),
                        source,
                    })?;
            write_text(manifest, &with_object_features(document, &plans))?;
        }
        Ok(plans
            .iter()
            .map(|plan| GeneratedObject {
                api: plan.api,
                api_name: plan.describe.name.clone(),
                module: plan.module_path(),
                feature: plan.feature.clone(),
                fields: plan.fields.len(),
                picklist_enums: plan.picklist_enums(),
                secret_fields: plan.secret_fields(),
            })
            .collect())
    }
}

/// Refuses the first entry of [`SECRET_FIELDS`](super::SECRET_FIELDS),
/// [`VALUE_TYPE_FIELDS`](super::VALUE_TYPE_FIELDS) or
/// [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS) that applies to no field of `read`:
/// an object not in `SOBJECTS` always, any other reason only for an object `read` holds.
fn check_stated_lists(
    read: &[(SObjectApi, DescribeSObject)],
) -> Result<(), SObjectGenerationError> {
    use super::{
        DescribeField, DescribeFieldType, InapplicableReason as Reason, StatedList, ValueType,
        ValueTypeScope,
    };
    type Fits = Box<dyn Fn(&DescribeSObject, &DescribeField) -> Option<Reason>>;
    let secrets = super::SECRET_FIELDS.iter().map(|entry| {
        let fits: Fits = Box::new(|_, _| None);
        (StatedList::SecretFields, entry.object, entry.field, fits)
    });
    let values = super::VALUE_TYPE_FIELDS.iter().map(|entry| {
        let (value_type, scope) = (entry.value_type, entry.scope);
        let fits: Fits = Box::new(move |describe, field| {
            let accepted = match value_type {
                ValueType::DurationDays => matches!(
                    field.field_type,
                    DescribeFieldType::Int | DescribeFieldType::Double
                ),
                _ => matches!(
                    field.field_type,
                    DescribeFieldType::String
                        | DescribeFieldType::Email
                        | DescribeFieldType::Url
                        | DescribeFieldType::TextArea
                ),
            };
            if !accepted {
                Some(Reason::DescribeTypeNotAccepted)
            } else if scope == ValueTypeScope::NewOnly && !(describe.createable && field.createable)
            {
                Some(Reason::NotCreateable)
            } else {
                None
            }
        });
        (StatedList::ValueTypeFields, entry.object, entry.field, fits)
    });
    let picklists = super::ORG_VALUED_PICKLISTS.iter().map(|entry| {
        let fits: Fits = Box::new(|_, field| {
            let picklist = matches!(
                field.field_type,
                DescribeFieldType::Picklist | DescribeFieldType::MultiPicklist
            );
            (!(picklist && field.restricted_picklist)).then_some(Reason::NotRestrictedPicklist)
        });
        (
            StatedList::OrgValuedPicklists,
            entry.object,
            entry.field,
            fits,
        )
    });
    for (list, object, field_name, fits) in secrets.chain(values).chain(picklists) {
        let refuse = |reason| SObjectGenerationError::InapplicableListEntry {
            list,
            object: object.to_owned(),
            field: field_name.to_owned(),
            reason,
        };
        if !crate::categories::SOBJECTS
            .iter()
            .any(|listed| listed.api_name == object)
        {
            return Err(refuse(Reason::UnlistedObject));
        }
        let Some((_, describe)) = read.iter().find(|(_, describe)| describe.name == object) else {
            continue;
        };
        let Some(field) = describe
            .fields
            .iter()
            .find(|field| field.name == field_name)
        else {
            return Err(refuse(Reason::FieldNotDescribed));
        };
        if let Some(reason) = fits(describe, field) {
            return Err(refuse(reason));
        }
    }
    Ok(())
}

/// Every declared type of the workspace `sf-typegen` was built in, and the declared type of
/// each object of `objects` that has one; none for a user's crate, which declares none, or
/// when the workspace's declarations are not installed.
fn declared_facts(
    objects: &[(SObjectApi, DescribeSObject)],
    target: SObjectTarget,
) -> Result<(Vec<TypeDescriptor>, Vec<DeclaredRecord>), SObjectGenerationError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or(Path::new("."));
    let installed = root.join("node_modules/@salesforce/types/lib").is_dir();
    if target != SObjectTarget::BusbarSfTypes || !installed {
        return Ok((Vec::new(), Vec::new()));
    }
    let io = |error: crate::declarations::GenerationError| SObjectGenerationError::Io {
        path: root.join("node_modules"),
        source: std::io::Error::other(error.to_string()),
    };
    let describes: Vec<(SObjectApi, &DescribeSObject)> = objects
        .iter()
        .map(|(api, describe)| (*api, describe))
        .collect();
    crate::declarations::DeclarationSources::of_workspace(root)
        .and_then(|sources| sources.declared_facts(&describes))
        .map_err(io)
}

/// Refuses `plans` when two items of one module, or two descriptor statics, would have the
/// same name.
fn check_names(
    plans: &[ObjectPlan<'_>],
    declared: &[TypeDescriptor],
) -> Result<(), SObjectGenerationError> {
    let collision = |module: &str, name: &str| SObjectGenerationError::NameCollision {
        module: module.to_owned(),
        name: name.to_owned(),
    };
    let mut modules = std::collections::BTreeSet::new();
    let mut statics: std::collections::BTreeMap<String, String> = declared
        .iter()
        .map(|t| {
            (
                format!(
                    "{}_DESCRIPTOR",
                    crate::declarations::naming::screaming_snake_case(&t.rust_name)
                ),
                t.module.clone(),
            )
        })
        .collect();
    for plan in plans {
        let module = plan.module_path();
        if !modules.insert(module.clone()) {
            return Err(collision("sobjects", &plan.module));
        }
        let (own, beside) = plan.item_names();
        let mut seen = std::collections::BTreeSet::new();
        for name in &own {
            if !seen.insert(name.as_str()) {
                return Err(collision(&module, name));
            }
        }
        if let Some(record) = plan.declared {
            let mut taken: std::collections::BTreeSet<&str> = declared
                .iter()
                .filter(|t| t.module == record.module && t.rust_name != record.rust_name)
                .map(|t| t.rust_name.as_str())
                .collect();
            for name in &beside {
                if !taken.insert(name.as_str()) || own.contains(name) {
                    return Err(collision(&record.module, name));
                }
            }
        }
        let name = plan.descriptor_name();
        if let Some(other) = statics.insert(name.clone(), module.clone()) {
            return Err(collision(&other, &name));
        }
    }
    Ok(())
}

/// The committed describes, in `sf-typegen/describe`, of the objects of
/// `ListedSObject::declared_type`; an object whose describe is not committed is left out.
pub(crate) fn committed_declared_describes(
) -> Result<Vec<(SObjectApi, DescribeSObject)>, SObjectGenerationError> {
    let describe_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("describe");
    let mut found = Vec::new();
    for listed in crate::categories::SOBJECTS {
        if listed.declared_type.is_none() {
            continue;
        }
        let path = describe_dir.join(format!(
            "{}/{}.json",
            api_folder(listed.api),
            listed.api_name
        ));
        if !path.is_file() {
            continue;
        }
        let text = read_text(&path)?;
        let filter_error = |source: FilterError| SObjectGenerationError::Filter {
            path: path.clone(),
            source,
        };
        let describe: DescribeSObject = serde_json::from_str(&text).map_err(|error| {
            filter_error(FilterError::Parse {
                line: error.line(),
                column: error.column(),
                category: error.classify().into(),
            })
        })?;
        check_committed(&describe, listed.api, SObjectTarget::BusbarSfTypes)
            .map_err(filter_error)?;
        found.push((listed.api, describe));
    }
    Ok(found)
}

/// The API version in `sf-typegen/describe/api-version.txt`, without surrounding whitespace.
pub(crate) fn committed_api_version() -> Result<String, SObjectGenerationError> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("describe")
        .join("api-version.txt");
    Ok(read_text(&path)?.trim().to_owned())
}

/// The text of the items the declarations generator writes for `record` in its declared
/// module, from `describe`, and whether the struct holds a secret.
pub(crate) fn declared_items(
    api: SObjectApi,
    describe: &DescribeSObject,
    api_version: &str,
    record: &DeclaredRecord,
) -> (String, bool) {
    let plan = ObjectPlan::new(
        api,
        describe,
        SObjectTarget::BusbarSfTypes,
        api_version,
        Some(record),
    );
    (plan.declared_items_text(), plan.has_secret())
}

/// The folder of `describe/` that holds the describes of `api`.
pub(super) fn api_folder(api: SObjectApi) -> &'static str {
    match api {
        SObjectApi::Rest => "rest",
        SObjectApi::Tooling => "tooling",
    }
}

fn read_text(path: &Path) -> Result<String, SObjectGenerationError> {
    std::fs::read_to_string(path).map_err(|source| SObjectGenerationError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn write_text(path: &Path, text: &str) -> Result<(), SObjectGenerationError> {
    let io = |source| SObjectGenerationError::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    std::fs::write(path, text).map_err(io)
}

/// The lower-case hex SHA-256 over each `(path, contents)` in order: the path's bytes, a
/// zero byte, the contents, a zero byte.
fn input_sha256(files: &[(String, Vec<u8>)]) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    for (path, contents) in files {
        hasher.update(path.as_bytes());
        hasher.update([0]);
        hasher.update(contents);
        hasher.update([0]);
    }
    hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The `mod` lines of the generated modules, each gated on its feature when `gated`.
fn module_lines(plans: &[ObjectPlan<'_>], gated: bool) -> Vec<String> {
    plans
        .iter()
        .flat_map(|plan| {
            let line = format!("pub mod {};", plan.module);
            if gated {
                vec![format!("#[cfg(feature = \"{}\")]", plan.feature), line]
            } else {
                vec![line]
            }
        })
        .collect()
}

/// `mod.rs` with `lines` in place of the generated `mod` lines of `existing`.
///
/// A generated line is a `#[cfg(feature = "sobject-…")]` and the `pub mod` after it; the
/// new lines go where the first of them was, or before the first `pub use`, so every
/// hand-written line of the vocabulary is kept.
fn mod_rs(existing: Option<&str>, lines: &[String]) -> String {
    let Some(existing) = existing else {
        let mut text = String::from("//! The generated records.\n\n");
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        return text;
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut insert_at = None;
    let mut source = existing.lines().peekable();
    while let Some(line) = source.next() {
        let generated_cfg = line.starts_with("#[cfg(feature = \"sobject-")
            && source
                .peek()
                .is_some_and(|next| next.starts_with("pub mod "));
        if generated_cfg {
            insert_at.get_or_insert(kept.len());
            source.next();
            continue;
        }
        kept.push(line);
    }
    let at = insert_at
        .or_else(|| kept.iter().position(|line| line.starts_with("pub use ")))
        .unwrap_or(kept.len());
    let mut text = String::new();
    for (index, line) in kept.iter().enumerate() {
        if index == at {
            for generated in lines {
                text.push_str(generated);
                text.push('\n');
            }
            if !lines.is_empty() && insert_at.is_none() {
                text.push('\n');
            }
        }
        text.push_str(line);
        text.push('\n');
    }
    if at >= kept.len() {
        for generated in lines {
            text.push_str(generated);
            text.push('\n');
        }
    }
    text
}

/// The text of `object_table.rs`.
fn object_table(plans: &[ObjectPlan<'_>], api_version: &str, input_sha256: &str) -> String {
    let mut text = String::from(
        "//! The table behind [`catalog`](super::catalog): every object's descriptor, each gated \
         on its\n//! feature, and the describe they came from.\n//!\n//! `sf-typegen` writes \
         this file.\n\nuse super::{SObjectCatalog, SObjectDescriptor, SnapshotSource};\n\n\
         /// Every object's descriptor, ordered by API, then API name, each present when its \
         feature\n/// is on.\nstatic OBJECTS: &[&SObjectDescriptor] = &[\n",
    );
    for plan in plans {
        let _ = write!(
            text,
            "    #[cfg(feature = \"{}\")]\n    &super::{}::{},\n",
            plan.feature,
            plan.module,
            plan.descriptor_name()
        );
    }
    let _ = write!(
        text,
        "];\n\n/// The describe the descriptors were generated from.\nstatic SOURCE: SnapshotSource \
         = SnapshotSource {{\n    api_version: {},\n    input_sha256: {},\n}};\n\n/// The \
         catalog [`catalog`](super::catalog) returns.\npub(super) const CATALOG: SObjectCatalog \
         = SObjectCatalog {{\n    objects: OBJECTS,\n    source: &SOURCE,\n}};\n",
        string_literal(api_version),
        string_literal(input_sha256)
    );
    text
}

/// Formats `files` with `rustfmt`.
fn rustfmt(files: &[PathBuf]) -> Result<(), SObjectGenerationError> {
    let Some(first) = files.first() else {
        return Ok(());
    };
    let failed = |source| SObjectGenerationError::Io {
        path: first.clone(),
        source,
    };
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2021"])
        .args(files)
        .status()
        .map_err(failed)?;
    if status.success() {
        Ok(())
    } else {
        Err(failed(std::io::Error::other(format!(
            "rustfmt failed: {status}"
        ))))
    }
}

/// `document` with one `sobject-<kebab name>` feature per object of `plans`, every other
/// `sobject-` feature removed, and every dependency the records name: one the manifest lacks
/// is added as optional, and an optional one is enabled by the feature that compiles the code
/// naming it (the declared feature for a declared type's struct). A manifest that has
/// `all-sobjects` gets it set to the `sobject-` features it then has.
fn with_object_features(mut document: toml_edit::DocumentMut, plans: &[ObjectPlan<'_>]) -> String {
    use toml_edit::{Array, Item, Table};
    let mut needed = std::collections::BTreeSet::new();
    for plan in plans {
        needed.extend(plan.dependencies());
    }
    if !document.contains_table("dependencies") {
        document.insert("dependencies", Item::Table(Table::new()));
    }
    let mut optional = std::collections::BTreeSet::new();
    if let Some(dependencies) = document
        .get_mut("dependencies")
        .and_then(Item::as_table_like_mut)
    {
        for dependency in &needed {
            if let Some(existing) = dependencies.get(dependency.name()) {
                let is_optional = existing
                    .as_table_like()
                    .and_then(|table| table.get("optional"))
                    .and_then(Item::as_bool)
                    .unwrap_or(false);
                if is_optional {
                    optional.insert(*dependency);
                }
                continue;
            }
            let (version, features) = dependency.requirement();
            let mut entry = toml_edit::InlineTable::new();
            entry.insert("version", version.into());
            entry.insert("optional", true.into());
            if !features.is_empty() {
                let list: Array = features.iter().copied().collect();
                entry.insert("features", list.into());
            }
            dependencies.insert(dependency.name(), Item::Value(entry.into()));
            optional.insert(*dependency);
        }
    }
    let enables = |plan: &ObjectPlan<'_>| -> Vec<String> {
        let prefix = match plan.target {
            SObjectTarget::BusbarSfTypes => "",
            SObjectTarget::DependentCrate => "busbar-sf-types/",
        };
        let values = plan
            .value_features()
            .into_iter()
            .map(|feature| format!("{prefix}{feature}"));
        plan.dependencies()
            .iter()
            .filter(|dependency| optional.contains(*dependency))
            .map(|dependency| format!("dep:{}", dependency.name()))
            .chain(values)
            .collect()
    };
    if !document.contains_table("features") {
        document.insert("features", Item::Table(Table::new()));
    }
    if let Some(features) = document.get_mut("features").and_then(Item::as_table_mut) {
        let generated: Vec<&str> = plans.iter().map(|plan| plan.feature.as_str()).collect();
        let stale: Vec<String> = features
            .iter()
            .map(|(name, _)| name.to_owned())
            .filter(|name| name.starts_with("sobject-") && !generated.contains(&name.as_str()))
            .collect();
        for name in stale {
            features.remove(&name);
        }
        for plan in plans {
            let enabled: Array = match plan.declared {
                Some(declared) => {
                    let mut declared_enables: Vec<String> = features
                        .get(&declared.feature)
                        .and_then(Item::as_array)
                        .map(|existing| {
                            existing
                                .iter()
                                .filter_map(|v| v.as_str().map(str::to_owned))
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut changed = false;
                    for dependency in enables(plan) {
                        if !declared_enables.contains(&dependency) {
                            declared_enables.push(dependency);
                            changed = true;
                        }
                    }
                    if changed {
                        let list: Array = declared_enables.iter().map(String::as_str).collect();
                        set_feature(features, &declared.feature, list);
                    }
                    std::iter::once(declared.feature.as_str()).collect()
                }
                None => enables(plan).iter().map(String::as_str).collect(),
            };
            set_feature(features, &plan.feature, enabled);
        }
        set_all_sobjects(features);
    }
    document.to_string()
}

/// Sets `all-sobjects`, where `features` has it, to the `sobject-` features of `features`,
/// keeping an entry that already lists exactly those.
fn set_all_sobjects(features: &mut toml_edit::Table) {
    const ALL_SOBJECTS: &str = "all-sobjects";
    let Some(listed) = features
        .get(ALL_SOBJECTS)
        .and_then(toml_edit::Item::as_array)
    else {
        return;
    };
    let listed: std::collections::BTreeSet<&str> =
        listed.iter().filter_map(|v| v.as_str()).collect();
    let sobjects: std::collections::BTreeSet<&str> = features
        .iter()
        .map(|(name, _)| name)
        .filter(|name| name.starts_with("sobject-"))
        .collect();
    if listed != sobjects {
        let list: toml_edit::Array = sobjects.into_iter().collect();
        set_feature(features, ALL_SOBJECTS, list);
    }
}

/// Sets the feature `name` of `features` to `enabled`, keeping an entry that already holds
/// that list byte for byte.
fn set_feature(features: &mut toml_edit::Table, name: &str, enabled: toml_edit::Array) {
    let unchanged = features
        .get(name)
        .and_then(toml_edit::Item::as_array)
        .is_some_and(|existing| existing.to_string().trim() == enabled.to_string().trim());
    if !unchanged {
        match features
            .get_mut(name)
            .and_then(toml_edit::Item::as_value_mut)
        {
            Some(value) => {
                let decor = value.decor().clone();
                *value = enabled.into();
                *value.decor_mut() = decor;
            }
            None => {
                features.insert(name, toml_edit::value(enabled));
            }
        }
    }
}

/// One object a generation wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedObject {
    /// The API the object is of.
    pub api: SObjectApi,
    /// The object's API name.
    pub api_name: String,
    /// The module's path inside the crate, such as `sobjects::permission_set_assignment`.
    pub module: String,
    /// The feature, such as `sobject-permission-set-assignment`.
    pub feature: String,
    /// The number of fields.
    pub fields: usize,
    /// The number of restricted picklist enums.
    pub picklist_enums: usize,
    /// The number of secret fields.
    pub secret_fields: usize,
}

/// Why a generation stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SObjectGenerationError {
    /// A file cannot be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// An object has no describe file.
    #[error("no describe of {api_name} ({api:?}) in {}", describe_dir.display())]
    MissingDescribe {
        /// The API of the object.
        api: SObjectApi,
        /// The object's API name.
        api_name: String,
        /// The directory read.
        describe_dir: PathBuf,
    },
    /// A committed describe breaks a rule of [`filter`](super::filter).
    #[error("{}: {source}", path.display())]
    Filter {
        /// The describe file.
        path: PathBuf,
        /// The rule broken.
        #[source]
        source: FilterError,
    },
    /// Two generated items of one module would have the same name, such as a record's
    /// `<OBJECT>_SOBJECT_DESCRIPTOR` and the `TypeDescriptor` static of a declared type
    /// whose name ends in `SObject`.
    #[error("{module}: two items are named {name}")]
    NameCollision {
        /// The module, such as `packaging::packages`.
        module: String,
        /// The name both items would have.
        name: String,
    },
    /// An entry of a list keyed by object and field ([`StatedList`]) applies to no generated
    /// field. [`read`](SObjectGeneration::read) returns it before anything is written.
    ///
    /// An entry whose object is listed in `SOBJECTS` but not read by this run is not an
    /// error: the run that reads the object checks it. Only an object absent from `SOBJECTS`
    /// is [`InapplicableReason::UnlistedObject`] in every run.
    #[error("{list} entry {object}.{field} applies to no generated field: {reason}")]
    InapplicableListEntry {
        /// The list that holds the entry.
        list: StatedList,
        /// The entry's object API name.
        object: String,
        /// The entry's field API name.
        field: String,
        /// Why it applies to nothing.
        reason: InapplicableReason,
    },
    /// The manifest does not parse as TOML.
    #[error("{}: {source}", path.display())]
    Manifest {
        /// The manifest.
        path: PathBuf,
        /// The TOML error.
        #[source]
        source: toml_edit::TomlError,
    },
}
