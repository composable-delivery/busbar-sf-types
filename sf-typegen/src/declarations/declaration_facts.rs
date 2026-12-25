//! [`DeclarationFacts`]: which input declared each generated type, field and enum value, and
//! each later revision of a field, as the generated `declaration_table.rs` states it.

use super::model::{Body, Model, Origin, TypeId};
use super::{DeclarationSource, DeclarationSources, RepositoryPath, XSI_VALUE_FIELDS};
use crate::schema_additions::{Omissions, SchemaAdditions, RETRIEVE_EVIDENCE};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

/// The name of the generator as an input: its package name.
pub const GENERATOR_INPUT: &str = env!("CARGO_PKG_NAME");

/// What an input of a generation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum InputKind {
    /// An npm package of TypeScript declarations.
    Package,
    /// A directory of TypeScript declarations in the generator's repository.
    DeclarationDirectory,
    /// The schema additions.
    WsdlAdditions,
    /// The omissions.
    Omissions,
    /// The text kinds.
    TextKinds,
    /// The generator.
    Generator,
}

impl fmt::Display for InputKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Package => "a package",
            Self::DeclarationDirectory => "a directory of declarations",
            Self::WsdlAdditions => "the schema additions",
            Self::Omissions => "the omissions",
            Self::TextKinds => "the text kinds",
            Self::Generator => "the generator",
        })
    }
}

/// One input of a generation that declares types, fields or enum values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRow {
    /// What the input is.
    pub kind: InputKind,
    /// The package name, for a package and the generator; for a directory of declarations,
    /// the schema additions and the omissions, the [`RepositoryPath`] the sources state.
    pub name: String,
    /// The version that the `package.json` stated for a package gives it; `None` for a
    /// package with no `package.json` stated, and for every other input.
    pub version: Option<String>,
}

/// What an entry of the omissions states it rests on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OmissionBasis {
    /// `evidence = "retrieve"`: a document of the retrieved fixtures holds it.
    Retrieve,
    /// An `evidence` that is an `https` URL.
    EvidenceUrl(String),
    /// The `reference` of a correction that states no evidence: an `https` URL.
    ReferenceUrl(String),
}

/// The input that declared a type, a field or an enum value, or that revised a field.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Declarer {
    /// The index of the input in [`DeclarationFacts::inputs`].
    pub input: usize,
    /// What the entry rests on, for an entry of the omissions; `None` for every other input.
    pub basis: Option<OmissionBasis>,
}

/// What a revision of a field changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// A `number` was given its XML Schema kind.
    NumericKind,
    /// One value was made a list.
    List,
    /// The type, the presence and the list shape were replaced.
    Corrected,
    /// A field declared `any` was made an `XsiValue`.
    XsiValue,
    /// A string field was given the kind of its text.
    TextKind,
}

/// One revision of a field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionRow {
    /// The input that revised the field.
    pub by: Declarer,
    /// What it changed.
    pub change: Change,
}

/// The declaration of one field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldRow {
    /// The input that declared the field.
    pub declared_by: Declarer,
    /// Each revision of the field, in the order the generator applies them: the numeric kinds
    /// and the lists of the schema additions, the corrections of the omissions,
    /// [`XSI_VALUE_FIELDS`], then the text kinds.
    pub revised_by: Vec<RevisionRow>,
}

/// The declaration of one generated type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeRow {
    /// The module path.
    pub module: String,
    /// The Rust name.
    pub rust_name: String,
    /// The Salesforce name, `None` for an inline type and the scratch-org settings container.
    pub salesforce_name: Option<String>,
    /// The input that declared the type.
    pub declared_by: Declarer,
    /// Each field, by the name serde gives it, that another input than the type's declared
    /// or that an input revised. A field that is not here was declared by the type's input and
    /// never revised.
    pub fields: BTreeMap<String, FieldRow>,
    /// Each enum value that another input than the type's declared. A value that is not here
    /// was declared by the type's input.
    pub values: BTreeMap<String, Declarer>,
}

/// Which input declared each generated type, field and enum value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationFacts {
    /// Every input of the generation, in the order it merges them: each source in the order
    /// given, the schema additions, the omissions and the text kinds when the sources have
    /// them with an entry, then the generator.
    pub inputs: Vec<InputRow>,
    /// Every generated type, in ascending order of module and Rust name.
    pub types: Vec<TypeRow>,
}

/// Why the declaration facts of a generation could not be stated.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DeclarationFactsError {
    /// A type is declared in a file that no source's root holds and no merge wrote, so no
    /// input is known to declare it.
    #[error("no input declares `{name}`, which {} declares", declaring_file(file.as_deref()))]
    UnattributedType {
        /// The declared name.
        name: String,
        /// The file that declares it, or `None` when the declaration names a file that is not
        /// among those read.
        file: Option<PathBuf>,
    },
    /// The schema additions, the omissions or the text kinds have an entry, and the sources do
    /// not state the
    /// path the file was read from, which the facts name the input by.
    #[error("the sources have {input} with an entry and do not state the path of the file")]
    UnstatedPath {
        /// The input.
        input: InputKind,
    },
    /// A generated type has the schema additions or the omissions as its origin, or a field
    /// with a text kind, and the sources have no such input with an entry.
    #[error("{input} declare or revise the generated type `{rust_name}`, and the sources have no such input with an entry")]
    NoInput {
        /// The Rust name of the type.
        rust_name: String,
        /// The input.
        input: InputKind,
    },
    /// A generated type was merged from the omissions, and no `[[type]]` or `[[enum]]` of the
    /// omissions has its name.
    #[error("the omissions declare the generated type `{rust_name}` and have no entry for it")]
    NoOmissionsEntry {
        /// The Rust name of the type.
        rust_name: String,
    },
    /// An entry of the omissions rests on something other than the retrieve, an `https` URL
    /// as its evidence, or an `https` URL as the reference of a correction with no evidence.
    #[error("{entry} states the evidence {evidence:?} and the reference {reference:?}: an evidence is `{RETRIEVE_EVIDENCE}` or an https URL, and a reference is an https URL beside no evidence")]
    OmissionBasis {
        /// The entry, as the omissions name it in errors.
        entry: String,
        /// Its evidence.
        evidence: String,
        /// Its reference; empty for an entry that is no correction.
        reference: String,
    },
    /// An entry of the schema additions or the omissions names a field or a value of a type
    /// by a Salesforce name that two generated types have, so the entry cannot be attributed
    /// to one of them.
    #[error("{input} names `{name}`, the Salesforce name of {count} generated types")]
    SharedName {
        /// The input's name.
        input: String,
        /// The Salesforce name.
        name: String,
        /// How many generated types have it.
        count: usize,
    },
    /// The `package.json` stated for a package does not give the package's version.
    #[error("cannot read the version of `{package}` from {}", path.display())]
    PackageManifest {
        /// The package.
        package: String,
        /// The `package.json`.
        path: PathBuf,
        /// What is wrong with it.
        #[source]
        source: PackageManifestError,
    },
}

/// The file that declares an unattributed type, as its error names it.
fn declaring_file(file: Option<&Path>) -> String {
    match file {
        Some(file) => file.display().to_string(),
        None => "a file that is not among those read".to_owned(),
    }
}

/// What is wrong with the `package.json` stated for a package.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PackageManifestError {
    /// The file is missing or cannot be read.
    #[error("the file cannot be read")]
    Read(#[source] std::io::Error),
    /// The file is not a JSON object.
    #[error("the file is not a package manifest")]
    Parse(#[source] serde_json::Error),
    /// The file names another package, or none.
    #[error("the file names {}", name.as_deref().map_or("no package".to_owned(), |name| format!("the package `{name}`")))]
    OtherPackage {
        /// The `name` of the file, when it has one.
        name: Option<String>,
    },
    /// The file names the package and has no `version` that is a string.
    #[error("the file names the package and states no version as a string")]
    NoVersion,
    /// The root of the declarations that were read cannot be resolved to compare it with the
    /// directory of the file.
    #[error("the root {} of the declarations cannot be resolved", root.display())]
    UnresolvedRoot {
        /// The root of the source.
        root: PathBuf,
        /// Why it cannot be resolved.
        #[source]
        source: std::io::Error,
    },
    /// The declarations that were read are not in the directory of the file, so the file is
    /// the manifest of another copy of the package, whose version may differ.
    #[error(
        "the declarations were read from {}, which is not in the directory of the file",
        root.display()
    )]
    OtherDirectory {
        /// The root of the source.
        root: PathBuf,
    },
}

/// The version that the file `manifest`, the `package.json` of `package`, states for the
/// declarations read from under `root`.
///
/// Exactly that file is read. A file that is missing, cannot be read or parsed, names another
/// package or states no version as a string is an error, and so is one whose directory does
/// not hold `root`: the version is that of the files that were read. The two are compared
/// with their symbolic links resolved.
fn package_version(
    manifest: &Path,
    package: &str,
    root: &Path,
) -> Result<String, DeclarationFactsError> {
    let refuse = |source| DeclarationFactsError::PackageManifest {
        package: package.to_owned(),
        path: manifest.to_path_buf(),
        source,
    };
    let text = std::fs::read_to_string(manifest)
        .map_err(|error| refuse(PackageManifestError::Read(error)))?;
    let file = manifest
        .canonicalize()
        .map_err(|error| refuse(PackageManifestError::Read(error)))?;
    let resolved = root.canonicalize().map_err(|source| {
        refuse(PackageManifestError::UnresolvedRoot {
            root: root.to_path_buf(),
            source,
        })
    })?;
    if !file
        .parent()
        .is_some_and(|directory| resolved.starts_with(directory))
    {
        return Err(refuse(PackageManifestError::OtherDirectory {
            root: root.to_path_buf(),
        }));
    }
    let stated: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|error| refuse(PackageManifestError::Parse(error)))?;
    let name = stated.get("name").and_then(serde_json::Value::as_str);
    if name != Some(package) {
        return Err(refuse(PackageManifestError::OtherPackage {
            name: name.map(str::to_owned),
        }));
    }
    match stated.get("version") {
        Some(serde_json::Value::String(version)) => Ok(version.clone()),
        _ => Err(refuse(PackageManifestError::NoVersion)),
    }
}

/// The input that the source `source` is: the directory of the repository it is stated to be,
/// or else its package, with the version of the `package.json` stated for it.
fn source_input(source: &DeclarationSource) -> Result<InputRow, DeclarationFactsError> {
    if let Some(directory) = source.repository_directory() {
        return Ok(InputRow {
            kind: InputKind::DeclarationDirectory,
            name: directory.as_str().to_owned(),
            version: None,
        });
    }
    let name = source.package().as_str();
    Ok(InputRow {
        kind: InputKind::Package,
        name: name.to_owned(),
        version: source
            .manifest()
            .map(|manifest| package_version(manifest, name, source.root()))
            .transpose()?,
    })
}

/// Whether `additions` declare or revise anything.
fn has_entries(additions: &SchemaAdditions) -> bool {
    !(additions.types.is_empty()
        && additions.elements.is_empty()
        && additions.enums.is_empty()
        && additions.enum_values.is_empty()
        && additions.numbers.is_empty()
        && additions.lists.is_empty())
}

/// Whether `text` is an `https` URL without white space.
fn is_https_url(text: &str) -> bool {
    text.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !text.contains(char::is_whitespace))
}

/// What the entry `entry` of the omissions rests on, from its `evidence` and its `reference`.
/// An entry that is no correction has the empty `reference`.
fn omission_basis(
    entry: String,
    evidence: &str,
    reference: &str,
) -> Result<OmissionBasis, DeclarationFactsError> {
    match (evidence, reference) {
        (RETRIEVE_EVIDENCE, "") => Ok(OmissionBasis::Retrieve),
        (url, "") if is_https_url(url) => Ok(OmissionBasis::EvidenceUrl(url.to_owned())),
        ("", url) if is_https_url(url) => Ok(OmissionBasis::ReferenceUrl(url.to_owned())),
        _ => Err(DeclarationFactsError::OmissionBasis {
            entry,
            evidence: evidence.to_owned(),
            reference: reference.to_owned(),
        }),
    }
}

/// A file of entries that is an input: the schema additions, the omissions or the text kinds,
/// when the sources have them with an entry.
struct FileInput<'i, T> {
    /// The index of the file among the inputs.
    index: usize,
    /// The path the sources state the file was read from.
    path: &'i RepositoryPath,
    /// The entries of the file.
    entries: &'i T,
}

impl<'i, T> FileInput<'i, T> {
    /// The file `entries` as the next of `inputs`, of the kind `kind` and named by `path`,
    /// which it adds to them. `None` for a file that is not given or has no entry: it
    /// declares nothing and is no input.
    ///
    /// # Errors
    ///
    /// Returns [`DeclarationFactsError::UnstatedPath`] for a file with an entry and no path.
    fn listed(
        inputs: &mut Vec<InputRow>,
        kind: InputKind,
        entries: Option<&'i T>,
        path: Option<&'i RepositoryPath>,
    ) -> Result<Option<Self>, DeclarationFactsError> {
        let Some(entries) = entries else {
            return Ok(None);
        };
        let path = path.ok_or(DeclarationFactsError::UnstatedPath { input: kind })?;
        let index = inputs.len();
        inputs.push(InputRow {
            kind,
            name: path.as_str().to_owned(),
            version: None,
        });
        Ok(Some(Self {
            index,
            path,
            entries,
        }))
    }
}

/// The inputs a declaration is looked up in.
struct Inputs<'i> {
    /// The schema additions, when they are an input.
    additions: Option<FileInput<'i, SchemaAdditions>>,
    /// The omissions, when they are an input.
    omissions: Option<FileInput<'i, Omissions>>,
    /// The index of the text kinds among the inputs, when they are an input.
    text_kinds_input: Option<usize>,
    /// The index of the generator among the inputs.
    generator_input: usize,
    /// The generated types of each Salesforce name.
    named: BTreeMap<&'i str, Vec<TypeId>>,
}

impl DeclarationFacts {
    /// The facts of the types of `model`, from the inputs of `sources`, and the entries of
    /// the schema additions and the omissions that name no generated type, field or enum
    /// value, which the facts therefore leave out: each as the input's name, a colon and the
    /// entry (a type as its name, a field as `Type.field`, an attribute as `Type.@attribute`
    /// and an enum value as `Enum: value`), in ascending order.
    ///
    /// # Errors
    ///
    /// Returns [`DeclarationFactsError`] for a `package.json` that does not state a
    /// package's version, schema additions, omissions or text kinds with an entry and no path,
    /// an entry
    /// of the omissions that rests on nothing the facts can state, a type whose origin is an
    /// input the sources do not have, a type the omissions declare without an entry, and an
    /// entry that names a field or a value by a Salesforce name two generated types have.
    pub(super) fn of(
        model: &Model,
        sources: &DeclarationSources,
    ) -> Result<(Self, Vec<String>), DeclarationFactsError> {
        // The sources come first and in their order, so the place of a source among them is
        // the index of its input.
        let mut inputs = sources
            .iter()
            .map(source_input)
            .collect::<Result<Vec<InputRow>, _>>()?;
        let empty_omissions = Omissions::default();
        let additions = FileInput::listed(
            &mut inputs,
            InputKind::WsdlAdditions,
            sources
                .additions()
                .filter(|additions| has_entries(additions)),
            sources.additions_path(),
        )?;
        let omissions = FileInput::listed(
            &mut inputs,
            InputKind::Omissions,
            sources
                .omissions()
                .filter(|omissions| **omissions != empty_omissions),
            sources.omissions_path(),
        )?;
        let text_kinds_input = FileInput::listed(
            &mut inputs,
            InputKind::TextKinds,
            sources
                .text_kinds()
                .filter(|kinds| !kinds.fields().is_empty()),
            sources.text_kinds_path(),
        )?
        .map(|file| file.index);
        let generator_input = inputs.len();
        inputs.push(InputRow {
            kind: InputKind::Generator,
            name: GENERATOR_INPUT.to_owned(),
            version: None,
        });
        let mut named: BTreeMap<&str, Vec<TypeId>> = BTreeMap::new();
        for (id, t) in model.types.iter().enumerate() {
            if let Some(name) = t.salesforce_name.as_deref() {
                named.entry(name).or_default().push(id);
            }
        }
        let lookup = Inputs {
            additions,
            omissions,
            text_kinds_input,
            generator_input,
            named,
        };
        lookup.check_bases()?;
        lookup.check_names()?;
        let mut types = (0..model.types.len())
            .map(|id| lookup.type_row(model, id))
            .collect::<Result<Vec<TypeRow>, _>>()?;
        types.sort_by(|a, b| (&a.module, &a.rust_name).cmp(&(&b.module, &b.rust_name)));
        Ok((Self { inputs, types }, lookup.unlisted(model)))
    }

    /// The declarer of the types the generated table has no row for: the declarer of the most
    /// types among those that rest on no entry of the omissions, the one of the lowest input
    /// among equals. `None` without such a type.
    #[must_use]
    pub fn default_declarer(&self) -> Option<Declarer> {
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
        for row in &self.types {
            if row.declared_by.basis.is_none() {
                *counts.entry(row.declared_by.input).or_default() += 1;
            }
        }
        let most = counts.values().copied().max()?;
        let input = counts.iter().find(|(_, count)| **count == most)?.0;
        Some(Declarer {
            input: *input,
            basis: None,
        })
    }
}

impl Inputs<'_> {
    /// The declarer that is the input `input` alone.
    fn input(input: usize) -> Declarer {
        Declarer { input, basis: None }
    }

    /// The declarer that is the entry `entry` of the omissions `omissions`.
    fn omitted(
        omissions: &FileInput<'_, Omissions>,
        entry: String,
        evidence: &str,
        reference: &str,
    ) -> Result<Declarer, DeclarationFactsError> {
        Ok(Declarer {
            input: omissions.index,
            basis: Some(omission_basis(entry, evidence, reference)?),
        })
    }

    /// Checks that every entry of the omissions rests on something the facts can state,
    /// whether or not the entry names something generated.
    fn check_bases(&self) -> Result<(), DeclarationFactsError> {
        let Some(omissions) = self.omissions.as_ref().map(|input| input.entries) else {
            return Ok(());
        };
        let evidenced = omissions
            .types
            .iter()
            .map(|e| (e.entry(), &e.evidence))
            .chain(omissions.elements.iter().map(|e| (e.entry(), &e.evidence)))
            .chain(omissions.enums.iter().map(|e| (e.entry(), &e.evidence)))
            .chain(
                omissions
                    .enum_values
                    .iter()
                    .map(|e| (e.entry(), &e.evidence)),
            )
            .chain(
                omissions
                    .attributes
                    .iter()
                    .map(|e| (e.entry(), &e.evidence)),
            )
            .chain(
                omissions
                    .settings_members
                    .iter()
                    .map(|e| (e.entry(), &e.evidence)),
            );
        for (entry, evidence) in evidenced {
            omission_basis(entry, evidence, "")?;
        }
        for correction in &omissions.corrections {
            omission_basis(
                correction.entry(),
                &correction.evidence,
                &correction.reference,
            )?;
        }
        Ok(())
    }

    /// Checks that each name under which the inputs state a field or an enum value is the
    /// Salesforce name of at most one generated type.
    fn check_names(&self) -> Result<(), DeclarationFactsError> {
        let from_additions = self.additions.iter().flat_map(|input| {
            let additions = input.entries;
            additions
                .elements
                .keys()
                .chain(additions.numbers.keys())
                .chain(additions.lists.keys())
                .chain(additions.enum_values.keys())
                .map(|name| (input.path.as_str(), name.as_str()))
        });
        let from_omissions = self.omissions.iter().flat_map(|input| {
            let omissions = input.entries;
            omissions
                .elements
                .iter()
                .map(|e| &e.on)
                .chain(omissions.corrections.iter().map(|e| &e.on))
                .chain(omissions.attributes.iter().map(|e| &e.on))
                .chain(omissions.enum_values.iter().map(|e| &e.enum_name))
                .map(|name| (input.path.as_str(), name.as_str()))
        });
        let xsi = XSI_VALUE_FIELDS
            .iter()
            .map(|(name, _)| (GENERATOR_INPUT, *name));
        for (input, name) in from_additions.chain(from_omissions).chain(xsi) {
            let count = self.named.get(name).map_or(0, Vec::len);
            if count > 1 {
                return Err(DeclarationFactsError::SharedName {
                    input: input.to_owned(),
                    name: name.to_owned(),
                    count,
                });
            }
        }
        Ok(())
    }

    /// The declaration of the type `id` and of its fields and values.
    fn type_row(&self, model: &Model, id: TypeId) -> Result<TypeRow, DeclarationFactsError> {
        let t = &model.types[id];
        let declared_by = self.type_declarer(model, id)?;
        let mut fields = BTreeMap::new();
        for field in model.fields(id) {
            let serde_name = field.serde_name();
            let owner = declaring_type(model, id, &serde_name);
            let declared =
                match self.own_field_declarer(model, owner, &field.wire_name, field.attribute)? {
                    Some(declarer) => declarer,
                    None if owner == id => declared_by.clone(),
                    None => self.type_declarer(model, owner)?,
                };
            let mut holders: Vec<&str> = Vec::new();
            for holder in [id, owner] {
                if let Some(name) = model.types[holder].salesforce_name.as_deref() {
                    if !holders.contains(&name) {
                        holders.push(name);
                    }
                }
            }
            let mut revised_by = Vec::new();
            for name in holders {
                revised_by.extend(self.revisions(name, &field.wire_name, field.attribute)?);
            }
            // Read from the model, not looked up by name: the generator gave the kind to
            // exactly the fields that have one.
            if field.text_kind.is_some() {
                let input =
                    self.text_kinds_input
                        .ok_or_else(|| DeclarationFactsError::NoInput {
                            rust_name: t.rust_name.clone(),
                            input: InputKind::TextKinds,
                        })?;
                revised_by.push(RevisionRow {
                    by: Self::input(input),
                    change: Change::TextKind,
                });
            }
            if declared != declared_by || !revised_by.is_empty() {
                fields.insert(
                    serde_name,
                    FieldRow {
                        declared_by: declared,
                        revised_by,
                    },
                );
            }
        }
        let mut values = BTreeMap::new();
        if let (Body::Enum(variants), Some(name)) = (&t.body, t.salesforce_name.as_deref()) {
            for (_, value) in variants {
                if let Some(by) = self.value_declarer(name, value)? {
                    if by != declared_by {
                        values.insert(value.clone(), by);
                    }
                }
            }
        }
        Ok(TypeRow {
            module: t.module.clone(),
            rust_name: t.rust_name.clone(),
            salesforce_name: t.salesforce_name.clone(),
            declared_by,
            fields,
            values,
        })
    }

    /// The input that declared the type `id`, by its [`Origin`].
    fn type_declarer(&self, model: &Model, id: TypeId) -> Result<Declarer, DeclarationFactsError> {
        let t = &model.types[id];
        let no_entry = || DeclarationFactsError::NoOmissionsEntry {
            rust_name: t.rust_name.clone(),
        };
        let no_input = |input| DeclarationFactsError::NoInput {
            rust_name: t.rust_name.clone(),
            input,
        };
        match &t.origin {
            Origin::Source(source) => Ok(Self::input(*source)),
            Origin::Additions => {
                let additions = self.additions.as_ref();
                let additions = additions.ok_or_else(|| no_input(InputKind::WsdlAdditions))?;
                Ok(Self::input(additions.index))
            }
            Origin::Omissions => {
                let omissions = self.omissions.as_ref();
                let omissions = omissions.ok_or_else(|| no_input(InputKind::Omissions))?;
                let name = t.salesforce_name.as_deref().ok_or_else(no_entry)?;
                if let Some(entry) = omissions.entries.types.iter().find(|e| e.name == name) {
                    return Self::omitted(omissions, entry.entry(), &entry.evidence, "");
                }
                let entry = omissions.entries.enums.iter().find(|e| e.name == name);
                let entry = entry.ok_or_else(no_entry)?;
                Self::omitted(omissions, entry.entry(), &entry.evidence, "")
            }
            Origin::Generator => Ok(Self::input(self.generator_input)),
        }
    }

    /// The input that declared the field `wire_name` of the type `id` among the type's own
    /// fields, where an entry of the omissions or the schema additions names it; `None` for a
    /// field the type's own input declared.
    fn own_field_declarer(
        &self,
        model: &Model,
        id: TypeId,
        wire_name: &str,
        attribute: bool,
    ) -> Result<Option<Declarer>, DeclarationFactsError> {
        let Some(name) = model.types[id].salesforce_name.as_deref() else {
            return Ok(None);
        };
        if let Some(omissions) = &self.omissions {
            if attribute {
                let entry = omissions
                    .entries
                    .attributes
                    .iter()
                    .find(|e| e.on == name && e.name == wire_name);
                return entry
                    .map(|entry| Self::omitted(omissions, entry.entry(), &entry.evidence, ""))
                    .transpose();
            }
            let entry = omissions
                .entries
                .elements
                .iter()
                .find(|e| e.on == name && e.name == wire_name);
            if let Some(entry) = entry {
                return Self::omitted(omissions, entry.entry(), &entry.evidence, "").map(Some);
            }
        }
        if attribute {
            return Ok(None);
        }
        Ok(self
            .additions
            .as_ref()
            .filter(|additions| {
                additions
                    .entries
                    .elements
                    .get(name)
                    .is_some_and(|elements| elements.iter().any(|e| e.name == wire_name))
            })
            .map(|additions| Self::input(additions.index)))
    }

    /// The revisions the inputs make to the element `wire_name` of the type named `name`.
    fn revisions(
        &self,
        name: &str,
        wire_name: &str,
        attribute: bool,
    ) -> Result<Vec<RevisionRow>, DeclarationFactsError> {
        let mut revisions = Vec::new();
        if attribute {
            return Ok(revisions);
        }
        if let Some(additions) = &self.additions {
            let by_additions = |change| RevisionRow {
                by: Self::input(additions.index),
                change,
            };
            if additions
                .entries
                .numbers
                .get(name)
                .is_some_and(|numbers| numbers.contains_key(wire_name))
            {
                revisions.push(by_additions(Change::NumericKind));
            }
            if additions
                .entries
                .lists
                .get(name)
                .is_some_and(|lists| lists.contains(wire_name))
            {
                revisions.push(by_additions(Change::List));
            }
        }
        if let Some(omissions) = &self.omissions {
            for correction in &omissions.entries.corrections {
                if correction.on == name && correction.name == wire_name {
                    revisions.push(RevisionRow {
                        by: Self::omitted(
                            omissions,
                            correction.entry(),
                            &correction.evidence,
                            &correction.reference,
                        )?,
                        change: Change::Corrected,
                    });
                }
            }
        }
        if XSI_VALUE_FIELDS.contains(&(name, wire_name)) {
            revisions.push(RevisionRow {
                by: Self::input(self.generator_input),
                change: Change::XsiValue,
            });
        }
        Ok(revisions)
    }

    /// The input that declared the value `value` of the enum named `name`, where an entry of
    /// the omissions or the schema additions names it. An enum that a package declares as a
    /// string takes its values from the `enums` of the additions or the omissions.
    fn value_declarer(
        &self,
        name: &str,
        value: &str,
    ) -> Result<Option<Declarer>, DeclarationFactsError> {
        if let Some(omissions) = &self.omissions {
            let entry = omissions
                .entries
                .enum_values
                .iter()
                .find(|e| e.enum_name == name && e.value == value);
            if let Some(entry) = entry {
                return Self::omitted(omissions, entry.entry(), &entry.evidence, "").map(Some);
            }
            let entry = omissions
                .entries
                .enums
                .iter()
                .find(|e| e.name == name && e.values.iter().any(|v| v == value));
            if let Some(entry) = entry {
                return Self::omitted(omissions, entry.entry(), &entry.evidence, "").map(Some);
            }
        }
        Ok(self
            .additions
            .as_ref()
            .filter(|additions| {
                let additions = additions.entries;
                [additions.enum_values.get(name), additions.enums.get(name)]
                    .into_iter()
                    .flatten()
                    .any(|values| values.iter().any(|v| v == value))
            })
            .map(|additions| Self::input(additions.index)))
    }

    /// The entries of the additions and the omissions that name nothing generated: each as
    /// the path of its file, a colon and the entry.
    fn unlisted(&self, model: &Model) -> Vec<String> {
        let types_named = |name: &str| self.named.get(name).map_or(&[][..], Vec::as_slice);
        let has_field = |name: &str, serde_name: &str| {
            types_named(name).iter().any(|id| {
                model
                    .fields(*id)
                    .iter()
                    .any(|f| f.serde_name() == serde_name)
            })
        };
        let has_value = |name: &str, value: &str| {
            types_named(name).iter().any(|id| {
                matches!(&model.types[*id].body, Body::Enum(variants)
                    if variants.iter().any(|(_, v)| v == value))
            })
        };
        let mut unlisted = BTreeSet::new();
        if let Some(input) = &self.additions {
            let (additions, path) = (input.entries, input.path);
            for name in additions.types.keys().chain(additions.enums.keys()) {
                if types_named(name).is_empty() {
                    unlisted.insert(format!("{path}: {name}"));
                }
            }
            let fields = additions
                .elements
                .iter()
                .flat_map(|(name, elements)| elements.iter().map(move |e| (name, &e.name)))
                .chain(
                    additions
                        .numbers
                        .iter()
                        .flat_map(|(name, numbers)| numbers.keys().map(move |field| (name, field))),
                )
                .chain(
                    additions
                        .lists
                        .iter()
                        .flat_map(|(name, lists)| lists.iter().map(move |field| (name, field))),
                );
            for (name, field) in fields {
                if !has_field(name, field) {
                    unlisted.insert(format!("{path}: {name}.{field}"));
                }
            }
            for (name, values) in &additions.enum_values {
                for value in values {
                    if !has_value(name, value) {
                        unlisted.insert(format!("{path}: {name}: {value}"));
                    }
                }
            }
        }
        if let Some(input) = &self.omissions {
            let (omissions, path) = (input.entries, input.path);
            let declared = omissions
                .types
                .iter()
                .map(|e| &e.name)
                .chain(omissions.enums.iter().map(|e| &e.name));
            for name in declared {
                if types_named(name).is_empty() {
                    unlisted.insert(format!("{path}: {name}"));
                }
            }
            let fields = omissions
                .elements
                .iter()
                .map(|e| (&e.on, e.name.clone()))
                .chain(
                    omissions
                        .corrections
                        .iter()
                        .map(|e| (&e.on, e.name.clone())),
                )
                .chain(
                    omissions
                        .attributes
                        .iter()
                        .map(|e| (&e.on, format!("@{}", e.name))),
                );
            for (on, name) in fields {
                if !has_field(on, &name) {
                    unlisted.insert(format!("{path}: {on}.{name}"));
                }
            }
            for entry in &omissions.enum_values {
                if !has_value(&entry.enum_name, &entry.value) {
                    unlisted.insert(format!("{path}: {}: {}", entry.enum_name, entry.value));
                }
            }
        }
        unlisted.into_iter().collect()
    }
}

/// The type among `id` and its bases whose own fields hold the field that serde names
/// `serde_name`: the deepest base that holds it, the first of them in the order of the bases,
/// or `id` when no base does.
fn declaring_type(model: &Model, id: TypeId, serde_name: &str) -> TypeId {
    for &base in &model.types[id].bases {
        if model
            .fields(base)
            .iter()
            .any(|f| f.serde_name() == serde_name)
        {
            return declaring_type(model, base, serde_name);
        }
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::declarations::resolution::Program;
    use crate::declarations::PackageName;

    /// A directory of the declaration files `files`, each a name and its text.
    fn directory(files: &[(&str, &str)]) -> tempfile::TempDir {
        let directory = tempfile::tempdir().expect("a temporary directory");
        for (name, text) in files {
            std::fs::write(directory.path().join(name), text).expect("writes");
        }
        directory
    }

    /// The source `@zz/widgets` of every declaration file of `directory`.
    fn widgets(directory: &tempfile::TempDir) -> DeclarationSource {
        let package = PackageName::new("@zz/widgets").expect("a package name");
        DeclarationSource::all_under_root(package, directory.path())
    }

    /// The set of `source` alone.
    fn only(source: DeclarationSource) -> DeclarationSources {
        DeclarationSources::new([source]).expect("one source")
    }

    /// The model of `sources`.
    fn model(sources: &DeclarationSources) -> Model {
        let program = Program::read(sources).expect("the sources are read");
        sources.build_model(&program).expect("a model").0
    }

    fn path(path: &str) -> RepositoryPath {
        RepositoryPath::new(path).expect("a repository path")
    }

    /// The input the source `@zz/widgets` is with `text` as its stated `package.json`.
    fn with_manifest(text: &str) -> Result<InputRow, DeclarationFactsError> {
        let files = directory(&[("package.json", text)]);
        source_input(&widgets(&files).with_manifest(files.path().join("package.json")))
    }

    /// What is wrong with `text` as the `package.json` stated for `@zz/widgets`.
    fn manifest_error(text: &str) -> PackageManifestError {
        match with_manifest(text) {
            Err(DeclarationFactsError::PackageManifest {
                package, source, ..
            }) => {
                assert_eq!(package, "@zz/widgets");
                source
            }
            other => panic!("not a manifest error: {other:?}"),
        }
    }

    #[test]
    fn a_package_has_the_version_of_the_manifest_stated_for_it() {
        assert_eq!(
            with_manifest(r#"{"name": "@zz/widgets", "version": "1.2.3"}"#).expect("reads"),
            InputRow {
                kind: InputKind::Package,
                name: "@zz/widgets".to_owned(),
                version: Some("1.2.3".to_owned()),
            }
        );
    }

    #[test]
    fn a_package_with_no_manifest_stated_has_no_version_whatever_is_above_its_root() {
        let files = directory(&[(
            "package.json",
            r#"{"name": "@zz/widgets", "version": "1.2.3"}"#,
        )]);
        let root = files.path().join("lib");
        std::fs::create_dir(&root).expect("creates");
        let package = PackageName::new("@zz/widgets").expect("a package name");
        for root in [files.path(), root.as_path()] {
            let source = DeclarationSource::all_under_root(package.clone(), root);
            assert_eq!(
                source_input(&source).expect("no file is read"),
                InputRow {
                    kind: InputKind::Package,
                    name: "@zz/widgets".to_owned(),
                    version: None,
                }
            );
        }
    }

    #[test]
    fn a_stated_manifest_that_is_missing_is_an_error() {
        let files = directory(&[]);
        let manifest = files.path().join("package.json");
        let error = source_input(&widgets(&files).with_manifest(&manifest))
            .expect_err("the manifest is missing");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::PackageManifest {
                    path,
                    source: PackageManifestError::Read(io),
                    ..
                } if *path == manifest && io.kind() == std::io::ErrorKind::NotFound
            ),
            "{error:?}"
        );
    }

    #[test]
    fn a_stated_manifest_that_is_malformed_is_an_error() {
        assert!(matches!(
            manifest_error("{ not json"),
            PackageManifestError::Parse(_)
        ));
        assert!(matches!(
            manifest_error(r#"["@zz/widgets"]"#),
            PackageManifestError::Parse(_)
        ));
    }

    #[test]
    fn a_stated_manifest_of_another_package_or_of_none_is_an_error() {
        let other = manifest_error(r#"{"name": "@zz/gadgets", "version": "1.2.3"}"#);
        assert!(
            matches!(
                &other,
                PackageManifestError::OtherPackage { name: Some(name) } if name == "@zz/gadgets"
            ),
            "{other:?}"
        );
        assert_eq!(
            other.to_string(),
            "the file names the package `@zz/gadgets`"
        );
        let unnamed = manifest_error(r#"{"version": "1.2.3"}"#);
        assert!(
            matches!(unnamed, PackageManifestError::OtherPackage { name: None }),
            "{unnamed:?}"
        );
        assert_eq!(unnamed.to_string(), "the file names no package");
    }

    #[test]
    fn a_stated_manifest_without_a_string_version_is_an_error() {
        for text in [
            r#"{"name": "@zz/widgets"}"#,
            r#"{"name": "@zz/widgets", "version": 3}"#,
        ] {
            let error = manifest_error(text);
            assert!(
                matches!(error, PackageManifestError::NoVersion),
                "{text}: {error:?}"
            );
        }
    }

    const WIDGETS_MANIFEST: &str = r#"{"name": "@zz/widgets", "version": "1.2.3"}"#;

    #[test]
    fn a_stated_manifest_states_the_version_of_a_root_in_its_directory_or_below_it() {
        let package = directory(&[("package.json", WIDGETS_MANIFEST)]);
        let below = package.path().join("lib/interfaces");
        std::fs::create_dir_all(&below).expect("a directory below the package's");
        let name = PackageName::new("@zz/widgets").expect("a package name");
        let source = DeclarationSource::all_under_root(name, &below)
            .with_manifest(package.path().join("package.json"));
        assert_eq!(
            source_input(&source).expect("the manifest is read").version,
            Some("1.2.3".to_owned())
        );
    }

    #[test]
    fn a_stated_manifest_in_a_directory_that_does_not_hold_the_root_is_an_error() {
        let package = directory(&[("package.json", WIDGETS_MANIFEST)]);
        // The same package, elsewhere: a sibling directory, and the directory above.
        let sibling = directory(&[]);
        let nested = package.path().join("nested");
        std::fs::create_dir(&nested).expect("a directory");
        std::fs::write(nested.join("package.json"), WIDGETS_MANIFEST).expect("writes");
        for (root, manifest) in [
            (sibling.path(), package.path().join("package.json")),
            (package.path(), nested.join("package.json")),
        ] {
            let name = PackageName::new("@zz/widgets").expect("a package name");
            let source = DeclarationSource::all_under_root(name, root).with_manifest(&manifest);
            let error = source_input(&source).expect_err("another directory");
            assert!(
                matches!(
                    &error,
                    DeclarationFactsError::PackageManifest {
                        path,
                        source: PackageManifestError::OtherDirectory { root: found },
                        ..
                    } if *path == manifest && found == root
                ),
                "{error:?}"
            );
        }
    }

    #[test]
    fn a_root_that_cannot_be_resolved_beside_a_stated_manifest_is_an_error() {
        let package = directory(&[("package.json", WIDGETS_MANIFEST)]);
        let absent = package.path().join("absent");
        let name = PackageName::new("@zz/widgets").expect("a package name");
        let source = DeclarationSource::all_under_root(name, &absent)
            .with_manifest(package.path().join("package.json"));
        let error = source_input(&source).expect_err("the root is absent");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::PackageManifest {
                    source: PackageManifestError::UnresolvedRoot { root, source },
                    ..
                } if *root == absent && source.kind() == std::io::ErrorKind::NotFound
            ),
            "{error:?}"
        );
    }

    #[test]
    fn a_directory_of_the_repository_is_named_by_its_path_and_takes_no_manifest() {
        let files = directory(&[]);
        let source =
            DeclarationSource::declaration_directory(files.path(), path("tools/declarations"))
                .expect("a directory of declarations");
        assert_eq!(source.package().as_str(), "tools-declarations");
        // The file does not exist, and is not read.
        let source = source.with_manifest(files.path().join("package.json"));
        assert_eq!(source.manifest(), None);
        assert_eq!(
            source_input(&source).expect("no file is read"),
            InputRow {
                kind: InputKind::DeclarationDirectory,
                name: "tools/declarations".to_owned(),
                version: None,
            }
        );
        let refused =
            DeclarationSource::declaration_directory(files.path(), path("Tools/Declarations"))
                .expect_err("no package name");
        assert_eq!(refused.name, "Tools-Declarations");
    }

    /// Schema additions whose one entry makes the element `label` of `ZzWidget` a list.
    fn one_list() -> SchemaAdditions {
        SchemaAdditions::from_json(
            r#"{
              "format": 1, "sources": [], "types": {}, "elements": {}, "enums": {},
              "enum_values": {}, "numbers": {}, "lists": {"ZzWidget": ["label"]}
            }"#,
        )
        .expect("additions")
    }

    /// One struct with an element and an attribute, and one enum.
    const WIDGETS: &str = "export type ZzWidget = { label: string; '@id'?: string };\n\
                           export type ZzShape = 'Round' | 'Square';\n";

    #[test]
    fn an_entry_that_names_nothing_generated_is_reported_under_the_path_of_its_file() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let sources = only(widgets(&files));
        let model = model(&sources);
        // The entries are given to the facts alone: merged into the declarations, each would
        // be refused, or would declare what it names.
        let additions = SchemaAdditions::from_json(
            r#"{
              "format": 1,
              "sources": [],
              "types": {"ZzAbsentType": {"elements": []}},
              "enums": {"ZzAbsentEnum": ["A"]},
              "elements": {
                "ZzWidget": [
                  {"name": "absentElement", "type": "string", "optional": true, "list": false}
                ],
                "ZzAbsentHolder": [
                  {"name": "label", "type": "string", "optional": true, "list": false}
                ]
              },
              "numbers": {"ZzWidget": {"absentNumber": "int", "label": "int"}},
              "lists": {"ZzWidget": ["absentList"]},
              "enum_values": {"ZzShape": ["Absent", "Round"], "ZzAbsentEnum2": ["B"]}
            }"#,
        )
        .expect("additions");
        let omissions = Omissions::from_toml(
            r#"
            [[type]]
            name = "ZzOmittedAbsentType"
            evidence = "retrieve"

            [[enum]]
            name = "ZzOmittedAbsentEnum"
            values = ["A"]
            evidence = "retrieve"

            [[element]]
            on = "ZzWidget"
            name = "omittedAbsentElement"
            type = "string"
            optional = true
            list = false
            evidence = "retrieve"

            [[element]]
            on = "ZzWidget"
            name = "label"
            type = "string"
            optional = true
            list = false
            evidence = "retrieve"

            [[correction]]
            on = "ZzWidget"
            name = "absentCorrected"
            declared = "string"
            type = "int"
            optional = true
            list = false
            evidence = "retrieve"

            [[attribute]]
            on = "ZzWidget"
            name = "absentAttribute"
            type = "string"
            optional = true
            evidence = "retrieve"

            [[attribute]]
            on = "ZzWidget"
            name = "id"
            type = "string"
            optional = true
            evidence = "retrieve"

            [[enum_value]]
            enum = "ZzShape"
            value = "OmittedAbsent"
            evidence = "retrieve"

            [[enum_value]]
            enum = "ZzShape"
            value = "Square"
            evidence = "retrieve"
            "#,
        )
        .expect("omissions");
        let sources = sources
            .with_additions(additions)
            .with_additions_path(path("in/additions.json"))
            .with_omissions(omissions)
            .with_omissions_path(path("in/omissions.toml"));
        let (_, unlisted) = DeclarationFacts::of(&model, &sources).expect("facts");
        assert_eq!(
            unlisted,
            [
                "in/additions.json: ZzAbsentEnum",
                "in/additions.json: ZzAbsentEnum2: B",
                "in/additions.json: ZzAbsentHolder.label",
                "in/additions.json: ZzAbsentType",
                "in/additions.json: ZzShape: Absent",
                "in/additions.json: ZzWidget.absentElement",
                "in/additions.json: ZzWidget.absentList",
                "in/additions.json: ZzWidget.absentNumber",
                "in/omissions.toml: ZzOmittedAbsentEnum",
                "in/omissions.toml: ZzOmittedAbsentType",
                "in/omissions.toml: ZzShape: OmittedAbsent",
                "in/omissions.toml: ZzWidget.@absentAttribute",
                "in/omissions.toml: ZzWidget.absentCorrected",
                "in/omissions.toml: ZzWidget.omittedAbsentElement",
            ]
        );
    }

    #[test]
    fn a_file_with_an_entry_and_no_path_is_refused_and_one_without_an_entry_is_no_input() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let sources = only(widgets(&files));
        let model = model(&sources);
        let additions = one_list();
        let omissions = Omissions::from_toml(
            "[[enum_value]]\nenum = \"ZzShape\"\nvalue = \"Round\"\nevidence = \"retrieve\"\n",
        )
        .expect("omissions");
        let unstated = |sources: &DeclarationSources| match DeclarationFacts::of(&model, sources) {
            Err(DeclarationFactsError::UnstatedPath { input }) => input,
            other => panic!("not an unstated path: {other:?}"),
        };
        assert_eq!(
            unstated(&sources.clone().with_additions(additions)),
            InputKind::WsdlAdditions
        );
        assert_eq!(
            unstated(&sources.clone().with_omissions(omissions)),
            InputKind::Omissions
        );
        let kinds = crate::declarations::TextKindsFile::from_toml(
            "[[field]]\ntype = \"ZzWidget\"\nfield = \"label\"\nkind = \"formula\"\npage = \"ZzWidget\"\n",
        )
        .expect("text kinds");
        assert_eq!(
            unstated(&sources.clone().with_text_kinds(kinds)),
            InputKind::TextKinds
        );
        let empty = sources
            .with_text_kinds(Default::default())
            .with_additions(SchemaAdditions::default())
            .with_omissions(Omissions::default());
        let (facts, unlisted) = DeclarationFacts::of(&model, &empty).expect("facts");
        let kinds: Vec<InputKind> = facts.inputs.iter().map(|input| input.kind).collect();
        assert_eq!(kinds, [InputKind::Package, InputKind::Generator]);
        assert_eq!(unlisted, Vec::<String>::new());
    }

    #[test]
    fn a_type_whose_origin_is_an_input_the_sources_do_not_have_is_refused() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let sources = only(widgets(&files));
        for (origin, input) in [
            (Origin::Additions, InputKind::WsdlAdditions),
            (Origin::Omissions, InputKind::Omissions),
        ] {
            let mut model = model(&sources);
            let widget = model
                .types
                .iter_mut()
                .find(|t| t.rust_name == "ZzWidget")
                .expect("the widget is generated");
            widget.origin = origin;
            let error = DeclarationFacts::of(&model, &sources).expect_err("no such input");
            assert!(
                matches!(
                    &error,
                    DeclarationFactsError::NoInput { rust_name, input: found }
                        if rust_name == "ZzWidget" && *found == input
                ),
                "{error:?}"
            );
        }
    }

    #[test]
    fn a_type_of_the_omissions_that_no_entry_declares_is_refused() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let sources = only(widgets(&files));
        let mut model = model(&sources);
        let widget = model
            .types
            .iter_mut()
            .find(|t| t.rust_name == "ZzWidget")
            .expect("the widget is generated");
        widget.origin = Origin::Omissions;
        // The omissions are an input, and their one entry declares no type.
        let omissions = Omissions::from_toml(
            "[[enum_value]]\nenum = \"ZzShape\"\nvalue = \"Round\"\nevidence = \"retrieve\"\n",
        )
        .expect("omissions");
        let sources = sources
            .with_omissions(omissions)
            .with_omissions_path(path("in/omissions.toml"));
        let error = DeclarationFacts::of(&model, &sources).expect_err("no entry");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::NoOmissionsEntry { rust_name } if rust_name == "ZzWidget"
            ),
            "{error:?}"
        );
    }

    #[test]
    fn an_entry_under_a_name_that_two_generated_types_have_is_refused() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let sources = only(widgets(&files));
        let mut model = model(&sources);
        let shape = model
            .types
            .iter_mut()
            .find(|t| t.rust_name == "ZzShape")
            .expect("the shape is generated");
        shape.salesforce_name = Some("ZzWidget".to_owned());
        let additions = one_list();
        let sources = sources
            .with_additions(additions)
            .with_additions_path(path("in/additions.json"));
        let error = DeclarationFacts::of(&model, &sources).expect_err("a shared name");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::SharedName { input, name, count: 2 }
                    if input == "in/additions.json" && name == "ZzWidget"
            ),
            "{error:?}"
        );
    }

    #[test]
    fn a_type_declared_in_a_file_outside_every_root_is_refused() {
        let files = directory(&[("widgets.d.ts", WIDGETS)]);
        let root = files.path().join("lib");
        std::fs::create_dir(&root).expect("creates");
        let package = PackageName::new("@zz/widgets").expect("a package name");
        let sources = only(DeclarationSource::listed(
            package,
            &root,
            [PathBuf::from("../widgets.d.ts")],
        ));
        let program = Program::read(&sources).expect("the file is read");
        let error = sources.build_model(&program).expect_err("no input");
        assert!(
            matches!(
                &error,
                crate::declarations::GenerationError::DeclarationFacts(
                    DeclarationFactsError::UnattributedType { name, file: Some(file) }
                ) if name.starts_with("Zz") && file.ends_with("widgets.d.ts")
            ),
            "{error:?}"
        );
        let unread = DeclarationFactsError::UnattributedType {
            name: "ZzWidget".to_owned(),
            file: None,
        };
        assert_eq!(
            unread.to_string(),
            "no input declares `ZzWidget`, which a file that is not among those read declares"
        );
        let read = DeclarationFactsError::UnattributedType {
            name: "ZzWidget".to_owned(),
            file: Some(PathBuf::from("in/widgets.d.ts")),
        };
        assert_eq!(
            read.to_string(),
            "no input declares `ZzWidget`, which in/widgets.d.ts declares"
        );
    }

    #[test]
    fn an_omission_rests_on_the_retrieve_an_evidence_url_or_a_reference_url() {
        let basis = |evidence, reference| omission_basis("entry".to_owned(), evidence, reference);
        let url = "https://example.com/a#L1";
        assert_eq!(
            basis("retrieve", "").expect("read"),
            OmissionBasis::Retrieve
        );
        assert_eq!(
            basis(url, "").expect("read"),
            OmissionBasis::EvidenceUrl(url.to_owned())
        );
        assert_eq!(
            basis("", url).expect("read"),
            OmissionBasis::ReferenceUrl(url.to_owned())
        );
        for (evidence, reference) in [
            ("a fixture", ""),
            ("", ""),
            ("http://example.com", ""),
            ("https://", ""),
            ("https://example.com/a b", ""),
            ("", "the deploy documentation"),
            ("retrieve", url),
            (url, url),
        ] {
            assert!(
                matches!(
                    basis(evidence, reference),
                    Err(DeclarationFactsError::OmissionBasis { .. })
                ),
                "{evidence:?} {reference:?}"
            );
        }
    }
}
