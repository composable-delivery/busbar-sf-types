//! [`DeclarationFacts`]: which input declared each generated type, field and enum value, and
//! each later revision of a field, as the generated `declaration_table.rs` states it.

use super::model::{Body, Model, Origin, TypeId};
use super::{DeclarationSources, XSI_VALUE_FIELDS};
use crate::schema_additions::{Omissions, SchemaAdditions, RETRIEVE_EVIDENCE};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The name of the schema additions as an input: the path of the file under the workspace.
pub const ADDITIONS_INPUT: &str = "sf-typegen/schema/wsdl-additions.json";
/// The name of the omissions as an input: the path of the file under the workspace.
pub const OMISSIONS_INPUT: &str = "sf-typegen/schema/omissions.toml";
/// The name of the generator as an input: its package name.
pub const GENERATOR_INPUT: &str = env!("CARGO_PKG_NAME");

/// What an input of a generation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    /// A package of TypeScript declarations.
    Package,
    /// The schema additions.
    WsdlAdditions,
    /// The omissions.
    Omissions,
    /// The generator.
    Generator,
}

/// One input of a generation that declares types, fields or enum values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRow {
    /// What the input is.
    pub kind: InputKind,
    /// The package name, for a package and the generator; [`ADDITIONS_INPUT`] or
    /// [`OMISSIONS_INPUT`] for the two files.
    pub name: String,
    /// The version that the `package.json` nearest above a package's root states for it;
    /// `None` for a package no such file names, and for every other input.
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
    /// and the lists of the schema additions, the corrections of the omissions, then
    /// [`XSI_VALUE_FIELDS`].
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
    /// Every input of the generation, in the order it merges them: each package in the order
    /// of the sources, the schema additions and the omissions when the sources have them with
    /// an entry, then the generator.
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
    #[error("no input declares `{name}`, which {} declares", file.display())]
    UnattributedType {
        /// The declared name.
        name: String,
        /// The file that declares it.
        file: PathBuf,
    },
    /// A generated type is declared in a file of a package that is not among the sources.
    #[error("the package `{package}` declares the generated type `{rust_name}` and is not among the sources")]
    UnknownPackage {
        /// The Rust name of the type.
        rust_name: String,
        /// The package.
        package: String,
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
        input: &'static str,
        /// The Salesforce name.
        name: String,
        /// How many generated types have it.
        count: usize,
    },
    /// The `package.json` that would state a package's version cannot be read as one.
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

/// What is wrong with a `package.json` read for a package's version.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PackageManifestError {
    /// The file exists and cannot be read.
    #[error("the file cannot be read")]
    Read(#[source] std::io::Error),
    /// The file is not a JSON object with an optional string `name`.
    #[error("the file is not a package manifest")]
    Parse(#[source] serde_json::Error),
    /// The file names the package and has no `version` that is a string.
    #[error("the file names the package and states no version as a string")]
    NoVersion,
}

/// The members of a `package.json` that state which package it is and its version.
#[derive(Debug, Deserialize)]
struct PackageManifest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    version: Option<serde_json::Value>,
}

/// The version that the `package.json` nearest above `root` naming `package` states, or
/// `None` when no directory from `root` upward has a `package.json` that names `package`.
///
/// A directory without a `package.json`, and a `package.json` of another name, are passed
/// over. Nothing else is: the search stops with an error at the first `package.json` that
/// cannot be read or parsed, and at one that names `package` without a string `version`.
pub(super) fn package_version(
    root: &Path,
    package: &str,
) -> Result<Option<String>, DeclarationFactsError> {
    for directory in root.ancestors() {
        let path = directory.join("package.json");
        let refuse = |source| DeclarationFactsError::PackageManifest {
            package: package.to_owned(),
            path: path.clone(),
            source,
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(refuse(PackageManifestError::Read(error))),
        };
        let manifest: PackageManifest = serde_json::from_str(&text)
            .map_err(|error| refuse(PackageManifestError::Parse(error)))?;
        if manifest.name.as_deref() != Some(package) {
            continue;
        }
        return match manifest.version {
            Some(serde_json::Value::String(version)) => Ok(Some(version)),
            _ => Err(refuse(PackageManifestError::NoVersion)),
        };
    }
    Ok(None)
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

/// The inputs a declaration is looked up in.
struct Inputs<'i> {
    additions: &'i SchemaAdditions,
    omissions: &'i Omissions,
    /// The index of each package among the inputs, by name.
    packages: BTreeMap<&'i str, usize>,
    /// The index of the schema additions among the inputs.
    additions_input: usize,
    /// The index of the omissions among the inputs.
    omissions_input: usize,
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
    /// Returns [`DeclarationFactsError`] for a `package.json` that cannot state a package's
    /// version, an entry of the omissions that rests on nothing the facts can state, a type
    /// the omissions declare without an entry, and an entry that names a field or a value by
    /// a Salesforce name two generated types have.
    pub(super) fn of(
        model: &Model,
        sources: &DeclarationSources,
    ) -> Result<(Self, Vec<String>), DeclarationFactsError> {
        let empty_additions = SchemaAdditions::default();
        let empty_omissions = Omissions::default();
        let mut inputs = Vec::new();
        let mut packages = BTreeMap::new();
        for source in sources {
            let name = source.package().as_str();
            packages.insert(name, inputs.len());
            inputs.push(InputRow {
                kind: InputKind::Package,
                name: name.to_owned(),
                version: package_version(source.root(), name)?,
            });
        }
        // A file that is not given, or that has no entry, is no input: it declares nothing.
        // It gets the index it would have had, which nothing reads, because no type has its
        // origin and no entry of it exists.
        let mut file_input = |given: bool, kind: InputKind, name: &str| {
            let index = inputs.len();
            if given {
                inputs.push(InputRow {
                    kind,
                    name: name.to_owned(),
                    version: None,
                });
            }
            index
        };
        let additions_input = file_input(
            sources.additions().is_some_and(has_entries),
            InputKind::WsdlAdditions,
            ADDITIONS_INPUT,
        );
        let omissions_input = file_input(
            sources
                .omissions()
                .is_some_and(|omissions| *omissions != empty_omissions),
            InputKind::Omissions,
            OMISSIONS_INPUT,
        );
        let generator_input = file_input(true, InputKind::Generator, GENERATOR_INPUT);
        let mut named: BTreeMap<&str, Vec<TypeId>> = BTreeMap::new();
        for (id, t) in model.types.iter().enumerate() {
            if let Some(name) = t.salesforce_name.as_deref() {
                named.entry(name).or_default().push(id);
            }
        }
        let lookup = Inputs {
            additions: sources.additions().unwrap_or(&empty_additions),
            omissions: sources.omissions().unwrap_or(&empty_omissions),
            packages,
            additions_input,
            omissions_input,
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

    /// The declarer that is the entry `entry` of the omissions.
    fn omitted(
        &self,
        entry: String,
        evidence: &str,
        reference: &str,
    ) -> Result<Declarer, DeclarationFactsError> {
        Ok(Declarer {
            input: self.omissions_input,
            basis: Some(omission_basis(entry, evidence, reference)?),
        })
    }

    /// Checks that every entry of the omissions rests on something the facts can state,
    /// whether or not the entry names something generated.
    fn check_bases(&self) -> Result<(), DeclarationFactsError> {
        let omissions = self.omissions;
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
        let (additions, omissions) = (self.additions, self.omissions);
        let from_additions = additions
            .elements
            .keys()
            .chain(additions.numbers.keys())
            .chain(additions.lists.keys())
            .chain(additions.enum_values.keys())
            .map(|name| (ADDITIONS_INPUT, name));
        let from_omissions = omissions
            .elements
            .iter()
            .map(|e| &e.on)
            .chain(omissions.corrections.iter().map(|e| &e.on))
            .chain(omissions.attributes.iter().map(|e| &e.on))
            .chain(omissions.enum_values.iter().map(|e| &e.enum_name))
            .map(|name| (OMISSIONS_INPUT, name));
        let xsi = XSI_VALUE_FIELDS
            .iter()
            .map(|(name, _)| (GENERATOR_INPUT, *name));
        let named = from_additions
            .chain(from_omissions)
            .map(|(input, name)| (input, name.as_str()))
            .chain(xsi);
        for (input, name) in named {
            let count = self.named.get(name).map_or(0, Vec::len);
            if count > 1 {
                return Err(DeclarationFactsError::SharedName {
                    input,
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
        match &t.origin {
            Origin::Package(package) => self
                .packages
                .get(package.as_str())
                .map(|input| Self::input(*input))
                .ok_or_else(|| DeclarationFactsError::UnknownPackage {
                    rust_name: t.rust_name.clone(),
                    package: package.as_str().to_owned(),
                }),
            Origin::Additions => Ok(Self::input(self.additions_input)),
            Origin::Omissions => {
                let name = t.salesforce_name.as_deref().ok_or_else(no_entry)?;
                let omissions = self.omissions;
                if let Some(entry) = omissions.types.iter().find(|e| e.name == name) {
                    return self.omitted(entry.entry(), &entry.evidence, "");
                }
                let entry = omissions.enums.iter().find(|e| e.name == name);
                let entry = entry.ok_or_else(no_entry)?;
                self.omitted(entry.entry(), &entry.evidence, "")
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
        let omissions = self.omissions;
        if attribute {
            let entry = omissions
                .attributes
                .iter()
                .find(|e| e.on == name && e.name == wire_name);
            return entry
                .map(|entry| self.omitted(entry.entry(), &entry.evidence, ""))
                .transpose();
        }
        let entry = omissions
            .elements
            .iter()
            .find(|e| e.on == name && e.name == wire_name);
        if let Some(entry) = entry {
            return self.omitted(entry.entry(), &entry.evidence, "").map(Some);
        }
        let added = self
            .additions
            .elements
            .get(name)
            .is_some_and(|elements| elements.iter().any(|e| e.name == wire_name));
        Ok(added.then(|| Self::input(self.additions_input)))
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
        let additions = self.additions;
        let by_additions = |change| RevisionRow {
            by: Self::input(self.additions_input),
            change,
        };
        if additions
            .numbers
            .get(name)
            .is_some_and(|numbers| numbers.contains_key(wire_name))
        {
            revisions.push(by_additions(Change::NumericKind));
        }
        if additions
            .lists
            .get(name)
            .is_some_and(|lists| lists.contains(wire_name))
        {
            revisions.push(by_additions(Change::List));
        }
        for correction in &self.omissions.corrections {
            if correction.on == name && correction.name == wire_name {
                revisions.push(RevisionRow {
                    by: self.omitted(
                        correction.entry(),
                        &correction.evidence,
                        &correction.reference,
                    )?,
                    change: Change::Corrected,
                });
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
        let omissions = self.omissions;
        let entry = omissions
            .enum_values
            .iter()
            .find(|e| e.enum_name == name && e.value == value);
        if let Some(entry) = entry {
            return self.omitted(entry.entry(), &entry.evidence, "").map(Some);
        }
        let entry = omissions
            .enums
            .iter()
            .find(|e| e.name == name && e.values.iter().any(|v| v == value));
        if let Some(entry) = entry {
            return self.omitted(entry.entry(), &entry.evidence, "").map(Some);
        }
        let additions = self.additions;
        let added = [additions.enum_values.get(name), additions.enums.get(name)]
            .into_iter()
            .flatten()
            .any(|values| values.iter().any(|v| v == value));
        Ok(added.then(|| Self::input(self.additions_input)))
    }

    /// The entries of the additions and the omissions that name nothing generated.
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
        let additions = self.additions;
        for name in additions.types.keys().chain(additions.enums.keys()) {
            if types_named(name).is_empty() {
                unlisted.insert(format!("{ADDITIONS_INPUT}: {name}"));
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
                unlisted.insert(format!("{ADDITIONS_INPUT}: {name}.{field}"));
            }
        }
        for (name, values) in &additions.enum_values {
            for value in values {
                if !has_value(name, value) {
                    unlisted.insert(format!("{ADDITIONS_INPUT}: {name}: {value}"));
                }
            }
        }
        let omissions = self.omissions;
        let declared = omissions
            .types
            .iter()
            .map(|e| &e.name)
            .chain(omissions.enums.iter().map(|e| &e.name));
        for name in declared {
            if types_named(name).is_empty() {
                unlisted.insert(format!("{OMISSIONS_INPUT}: {name}"));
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
                unlisted.insert(format!("{OMISSIONS_INPUT}: {on}.{name}"));
            }
        }
        for entry in &omissions.enum_values {
            if !has_value(&entry.enum_name, &entry.value) {
                unlisted.insert(format!(
                    "{OMISSIONS_INPUT}: {}: {}",
                    entry.enum_name, entry.value
                ));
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

    /// A directory with a `package.json` of `text`, and a directory below it.
    fn package(text: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().expect("a temporary directory");
        std::fs::write(directory.path().join("package.json"), text).expect("writes");
        let root = directory.path().join("lib").join("interfaces");
        std::fs::create_dir_all(&root).expect("creates");
        (directory, root)
    }

    #[test]
    fn the_version_is_that_of_the_nearest_manifest_that_names_the_package() {
        let (_directory, root) = package(r#"{"name": "@zz/outer", "version": "1.2.3"}"#);
        let inner = root.join("package.json");
        std::fs::write(&inner, r#"{"name": "@zz/inner", "version": "4.5.6"}"#).expect("writes");
        assert_eq!(
            package_version(&root, "@zz/inner").expect("reads"),
            Some("4.5.6".to_owned())
        );
        // The nearest manifest names another package, so the one above it is read.
        assert_eq!(
            package_version(&root, "@zz/outer").expect("reads"),
            Some("1.2.3".to_owned())
        );
    }

    #[test]
    fn a_package_that_no_manifest_names_has_no_version() {
        let (_directory, root) = package(r#"{"name": "@zz/outer", "version": "1.2.3"}"#);
        assert_eq!(
            package_version(&root, "@zz/absent-from-every-manifest").expect("reads"),
            None
        );
    }

    #[test]
    fn a_manifest_that_does_not_parse_is_an_error_and_not_passed_over() {
        let (directory, root) = package("{ not json");
        let error = package_version(&root, "@zz/outer").expect_err("the manifest is malformed");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::PackageManifest {
                    path,
                    source: PackageManifestError::Parse(_),
                    ..
                } if *path == directory.path().join("package.json")
            ),
            "{error:?}"
        );
    }

    #[test]
    fn a_manifest_that_names_the_package_without_a_string_version_is_an_error() {
        for text in [
            r#"{"name": "@zz/outer"}"#,
            r#"{"name": "@zz/outer", "version": 3}"#,
        ] {
            let (_directory, root) = package(text);
            let error = package_version(&root, "@zz/outer").expect_err("no version");
            assert!(
                matches!(
                    &error,
                    DeclarationFactsError::PackageManifest {
                        source: PackageManifestError::NoVersion,
                        ..
                    }
                ),
                "{text}: {error:?}"
            );
        }
    }

    #[test]
    fn a_manifest_that_is_a_directory_is_an_error_and_not_passed_over() {
        let directory = tempfile::tempdir().expect("a temporary directory");
        std::fs::create_dir(directory.path().join("package.json")).expect("creates");
        let error = package_version(directory.path(), "@zz/outer").expect_err("unreadable");
        assert!(
            matches!(
                &error,
                DeclarationFactsError::PackageManifest {
                    source: PackageManifestError::Read(_),
                    ..
                }
            ),
            "{error:?}"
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
