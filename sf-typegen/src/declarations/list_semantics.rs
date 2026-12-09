//! The list semantics given to a generation: the lists whose items a source states are a set
//! identified by a key, or ordered, each entry with that source.
//!
//! The file is TOML, read by [`ListSemanticsFile::from_toml`], one `[[list]]` table per list:
//!
//! ```toml
//! [[list]]
//! type = "Workflow"            # the Salesforce name of the struct that holds the list
//! field = "alerts"             # the wire name of the list field
//! semantics = "set"            # "set" or "ordered"
//! keys = ["fullName"]          # for a set: the fields of the item type that identify an item
//! source = "sf-typegen/registry/source-deploy-retrieve/metadataRegistry.json"
//! entry = "types.workflow.children.types.workflowalert"
//! stage = "released"           # "released", or "beta" for a source that is a beta preset
//! ```
//!
//! A list the file does not name is
//! [`ListSemantics::Unclassified`](super::ListSemantics::Unclassified): the generator writes
//! what a source states and nothing else.

use super::model::{Body, Model, Target, TypeId};
use super::{ListSemantics, Multiplicity};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The list semantics file: one [`ListEntry`] for each list a source states the semantics of.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListSemanticsFile {
    /// The entries, in the order of the file.
    #[serde(default, rename = "list")]
    pub lists: Vec<ListEntry>,
}

/// One list and what a source states of it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListEntry {
    /// The Salesforce name of the struct that holds the list, such as `Workflow`.
    #[serde(rename = "type")]
    pub type_name: String,
    /// The wire name of the list field, such as `alerts`.
    pub field: String,
    /// What the source states of the list.
    pub semantics: Stated,
    /// For a set, the wire names of the fields of the item type whose values identify an item;
    /// empty for an ordered list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    /// The file that states it: a path relative to the repository.
    pub source: String,
    /// Where in [`source`](Self::source) it is stated, such as the dotted path of a registry
    /// type, `types.workflow.children.types.workflowalert`.
    pub entry: String,
    /// Whether the source is released or a beta preset.
    pub stage: Stage,
}

impl ListEntry {
    /// Names the entry in a message: `Workflow.alerts`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}.{}", self.type_name, self.field)
    }
}

/// What a source states of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stated {
    /// A set identified by the entry's `keys`.
    Set,
    /// An ordered list.
    Ordered,
}

/// Whether the source of an entry is released or a beta preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// The source is the registry as the library uses it by default.
    Released,
    /// The source is a preset the library offers as a beta, such as
    /// `presets/decomposePermissionSetBeta.json`.
    Beta,
}

/// The error of reading a list semantics file whose entries do not hold together.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ListSemanticsReadError {
    /// The text is not TOML of the file's shape.
    #[error("the list semantics file is not of its shape")]
    Toml(#[from] toml_edit::de::Error),
    /// An entry has an empty `source` or `entry`.
    #[error("{entry} cites no source")]
    NoSource {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// A set entry states no key, or states one key twice.
    #[error("{entry} is a set without one or more distinct keys")]
    SetKeys {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// An ordered entry states keys.
    #[error("{entry} is ordered and states keys")]
    OrderedWithKeys {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// Two entries name one list.
    #[error("{entry} is named twice")]
    Duplicate {
        /// The entry, as `Type.field`.
        entry: String,
    },
}

/// The error of applying a list semantics file to the declarations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ListSemanticsError {
    /// No generated struct has the entry's type name.
    #[error("{entry}: no generated struct is named {type_name}")]
    NoType {
        /// The entry, as `Type.field`.
        entry: String,
        /// The name.
        type_name: String,
    },
    /// Several generated structs have the entry's type name.
    #[error("{entry}: several generated structs are named {type_name}")]
    SeveralTypes {
        /// The entry, as `Type.field`.
        entry: String,
        /// The name.
        type_name: String,
    },
    /// The struct has no field of the entry's wire name.
    #[error("{entry}: the struct has no field of that name")]
    NoField {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// The field is not a list.
    #[error("{entry}: the field is not a list")]
    NotAList {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// A set's items are not a generated struct, so they have no fields to be keyed by.
    #[error("{entry}: the items of the set are not a generated struct")]
    ItemNotAStruct {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// A key is not a field of the item type that holds one value.
    #[error("{entry}: the key {key} is not a field of one value of the item type")]
    NoKeyField {
        /// The entry, as `Type.field`.
        entry: String,
        /// The key.
        key: String,
    },
}

impl ListSemanticsFile {
    /// Reads the file's text.
    ///
    /// # Errors
    ///
    /// Returns [`ListSemanticsReadError`] when the text is not of the file's shape, an entry
    /// cites no source, a set states no key or one key twice, an ordered list states keys, or
    /// two entries name one list.
    pub fn from_toml(text: &str) -> Result<Self, ListSemanticsReadError> {
        let file: Self = toml_edit::de::from_str(text)?;
        let mut named = BTreeSet::new();
        for entry in &file.lists {
            let name = entry.name();
            if entry.source.trim().is_empty() || entry.entry.trim().is_empty() {
                return Err(ListSemanticsReadError::NoSource { entry: name });
            }
            match entry.semantics {
                Stated::Set => {
                    let distinct: BTreeSet<&String> = entry.keys.iter().collect();
                    if entry.keys.is_empty() || distinct.len() != entry.keys.len() {
                        return Err(ListSemanticsReadError::SetKeys { entry: name });
                    }
                }
                Stated::Ordered if !entry.keys.is_empty() => {
                    return Err(ListSemanticsReadError::OrderedWithKeys { entry: name });
                }
                Stated::Ordered => {}
            }
            if !named.insert((entry.type_name.clone(), entry.field.clone())) {
                return Err(ListSemanticsReadError::Duplicate { entry: name });
            }
        }
        Ok(file)
    }
}

/// The semantics of each list field `file` names, by the struct and the field's wire name as
/// serde writes it.
pub(super) type Resolved = BTreeMap<(TypeId, String), ListSemantics>;

/// Finds the field each entry of `file` names in `model` and checks it.
///
/// # Errors
///
/// Returns [`ListSemanticsError`] for the first entry whose type is not one generated struct,
/// whose field is not a list of that struct, or, for a set, whose items are not a struct
/// holding each key as a field of one value.
pub(super) fn resolve(
    model: &Model,
    file: Option<&ListSemanticsFile>,
) -> Result<Resolved, ListSemanticsError> {
    let mut resolved = Resolved::new();
    for entry in file.map(|file| file.lists.as_slice()).unwrap_or_default() {
        let name = entry.name();
        let mut structs = model.types.iter().enumerate().filter(|(_, t)| {
            matches!(t.body, Body::Struct(_))
                && t.salesforce_name.as_deref() == Some(entry.type_name.as_str())
        });
        let owner = match (structs.next(), structs.next()) {
            (Some((id, _)), None) => id,
            (None, _) => {
                return Err(ListSemanticsError::NoType {
                    entry: name,
                    type_name: entry.type_name.clone(),
                })
            }
            (Some(_), Some(_)) => {
                return Err(ListSemanticsError::SeveralTypes {
                    entry: name,
                    type_name: entry.type_name.clone(),
                })
            }
        };
        let field = model
            .fields(owner)
            .iter()
            .find(|field| field.serde_name() == entry.field)
            .ok_or_else(|| ListSemanticsError::NoField {
                entry: name.clone(),
            })?;
        if field.multiplicity != Multiplicity::List {
            return Err(ListSemanticsError::NotAList { entry: name });
        }
        let semantics = match entry.semantics {
            Stated::Ordered => ListSemantics::Ordered,
            Stated::Set => {
                let item = match field.target {
                    Target::Type(item) if matches!(model.types[item].body, Body::Struct(_)) => item,
                    _ => return Err(ListSemanticsError::ItemNotAStruct { entry: name }),
                };
                for key in &entry.keys {
                    let holds = model.fields(item).iter().any(|candidate| {
                        candidate.serde_name() == *key
                            && candidate.multiplicity == Multiplicity::One
                    });
                    if !holds {
                        return Err(ListSemanticsError::NoKeyField {
                            entry: name,
                            key: key.clone(),
                        });
                    }
                }
                ListSemantics::Set {
                    keys: entry.keys.clone(),
                }
            }
        };
        resolved.insert((owner, entry.field.clone()), semantics);
    }
    Ok(resolved)
}

/// The semantics a field of `owner` is written with: `None` for a field that is not a list,
/// what `resolved` names, and [`ListSemantics::Unclassified`] for any other list.
pub(super) fn of_field(
    resolved: &Resolved,
    owner: TypeId,
    field: &super::model::Field,
) -> Option<ListSemantics> {
    (field.multiplicity == Multiplicity::List).then(|| {
        resolved
            .get(&(owner, field.serde_name()))
            .cloned()
            .unwrap_or(ListSemantics::Unclassified)
    })
}
