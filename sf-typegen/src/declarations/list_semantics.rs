//! The list semantics of a generation: the lists whose items the registry files state are a
//! set identified by a key.
//!
//! The statements are read from the typed [`RegistryFile`]s the generation holds: the registry
//! and the presets. [`stated_sets`] walks every type of a file, recursively through
//! `children.types`. For each child type of a parent:
//!
//! - the struct that holds the list is the parent's `name`, and the list field is the child's
//!   `xmlElementName`, or its `directoryName` when it has none;
//! - a child with a `uniqueIdElement` is a set keyed by it;
//! - otherwise, when the parent's `strategies.transformer` is `decomposed`, the child is a set
//!   keyed by the field source-deploy-retrieve names each child's file by: `fullName`, or
//!   `name` when the item type has no `fullName`
//!   (`extractUniqueElementValue` in `src/utils/decomposed.ts`);
//! - otherwise the child states nothing.
//!
//! A list no file states is
//! [`ListSemantics::Unclassified`](super::ListSemantics::Unclassified): the generator writes
//! what a source states and nothing else.

use super::model::{Body, Model, Target, TypeId};
use super::{ListSemantics, Multiplicity};
use crate::registry::raw::{RegistryFile, RegistryPreset, RegistryType, Transformer};
use std::collections::BTreeMap;
use std::fmt;

/// How a registry file states the key of a set.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatedKey {
    /// The child type has a `uniqueIdElement`, which is the key.
    UniqueIdElement(String),
    /// The child type has no `uniqueIdElement` and its parent's `strategies.transformer` is
    /// `decomposed`: the key is the field each child's file is named by, which is `fullName`
    /// when the item type has that field and `name` otherwise. The generator checks the item
    /// type to choose.
    DecomposedFileName,
}

/// The registry file a statement is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatedBy {
    /// The registry of the generation.
    Registry,
    /// The preset of this name.
    Preset(String),
}

impl fmt::Display for StatedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registry => f.write_str("the registry"),
            Self::Preset(name) => write!(f, "the preset {name}"),
        }
    }
}

/// A list a registry file states is a set: one child type of one parent.
///
/// Its [`Display`](fmt::Display) names the list and the registry child that states it, so that a
/// failure after a registry update is locatable: ``Workflow.alerts (child `workflowalert` of
/// `Workflow` in the registry)``.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatedSet {
    stated_by: StatedBy,
    owner: String,
    child: String,
    field: String,
    key: StatedKey,
}

impl StatedSet {
    /// The file that states the set.
    #[must_use]
    pub fn stated_by(&self) -> &StatedBy {
        &self.stated_by
    }

    /// The `name` of the parent type, which is the Salesforce name of the struct that holds the
    /// list.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The `id` of the child type.
    #[must_use]
    pub fn child(&self) -> &str {
        &self.child
    }

    /// The wire name of the list field: the child's `xmlElementName`, or its `directoryName`.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// How the file states the key.
    #[must_use]
    pub fn key(&self) -> &StatedKey {
        &self.key
    }
}

impl fmt::Display for StatedSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{} (child `{}` of `{}` in {})",
            self.owner, self.field, self.child, self.owner, self.stated_by
        )
    }
}

/// Every set `file` states, ordered by type id and, within a parent, by child id, with
/// `stated_by` as the file of each [`StatedSet`].
#[must_use]
pub fn stated_sets(stated_by: &StatedBy, file: &RegistryFile) -> Vec<StatedSet> {
    fn walk(stated_by: &StatedBy, parent: &RegistryType, out: &mut Vec<StatedSet>) {
        let Some(children) = &parent.children else {
            return;
        };
        let decomposed = parent
            .strategies
            .as_ref()
            .and_then(|strategies| strategies.transformer)
            == Some(Transformer::Decomposed);
        for child in children.types.values() {
            let key = match (&child.unique_id_element, decomposed) {
                (Some(element), _) => Some(StatedKey::UniqueIdElement(element.clone())),
                (None, true) => Some(StatedKey::DecomposedFileName),
                (None, false) => None,
            };
            if let Some(key) = key {
                out.push(StatedSet {
                    stated_by: stated_by.clone(),
                    owner: parent.name.clone(),
                    child: child.id.clone(),
                    field: child
                        .xml_element_name
                        .clone()
                        .unwrap_or_else(|| child.directory_name.clone()),
                    key,
                });
            }
            walk(stated_by, child, out);
        }
    }
    let mut out = Vec::new();
    for top in file.types.values() {
        walk(stated_by, top, &mut out);
    }
    out
}

/// The error of applying the registry files' statements to the declarations.
///
/// Each `statement` names the list and the registry child that states it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ListSemanticsError {
    /// No generated struct has the parent's name.
    #[error("{statement}: no generated struct is named {type_name}")]
    NoType {
        /// The statement.
        statement: Box<StatedSet>,
        /// The name.
        type_name: String,
    },
    /// Several generated structs have the parent's name.
    #[error("{statement}: several generated structs are named {type_name}")]
    SeveralTypes {
        /// The statement.
        statement: Box<StatedSet>,
        /// The name.
        type_name: String,
    },
    /// The struct has no field of the child's element name.
    #[error("{statement}: the struct has no field of that name")]
    NoField {
        /// The statement.
        statement: Box<StatedSet>,
    },
    /// The field is not a list.
    #[error("{statement}: the field is not a list")]
    NotAList {
        /// The statement.
        statement: Box<StatedSet>,
    },
    /// A set's items are not a generated struct, so they have no fields to be keyed by.
    #[error("{statement}: the items of the set are not a generated struct")]
    ItemNotAStruct {
        /// The statement.
        statement: Box<StatedSet>,
    },
    /// A key is not a field of the item type that holds one value.
    #[error("{statement}: the key {key} is not a field of one value of the item type")]
    NoKeyField {
        /// The statement.
        statement: Box<StatedSet>,
        /// The key.
        key: String,
    },
    /// Two statements give one list different keys.
    #[error("{first} states the key {first_key}, but {second} states the key {second_key}")]
    ConflictingKeys {
        /// The first statement.
        first: Box<StatedSet>,
        /// The key the first statement gives.
        first_key: String,
        /// The second statement.
        second: Box<StatedSet>,
        /// The key the second statement gives.
        second_key: String,
    },
}

/// The semantics of each list field a registry file states, by the struct and the field's wire
/// name as serde writes it.
pub(super) type Resolved = BTreeMap<(TypeId, String), ListSemantics>;

/// Finds the list each statement of `registry` and `presets` names in `model` and checks it.
///
/// Two statements of one list agree when they give the same key. The registry is read before
/// the presets, each ordered by type id and, within a parent, by child id.
///
/// # Errors
///
/// Returns [`ListSemanticsError`] for the first statement whose parent is not one generated
/// struct, whose child's element is not a list field of it, whose items are not a struct
/// holding the key as a field of one value, or which gives a list another key than an earlier
/// statement did.
pub(super) fn resolve(
    model: &Model,
    registry: Option<&RegistryFile>,
    presets: &[RegistryPreset],
) -> Result<Resolved, ListSemanticsError> {
    let mut stated = registry
        .map(|file| stated_sets(&StatedBy::Registry, file))
        .unwrap_or_default();
    for preset in presets {
        stated.extend(stated_sets(
            &StatedBy::Preset(preset.name().to_owned()),
            preset.file(),
        ));
    }
    let mut resolved = Resolved::new();
    let mut first_statements: BTreeMap<(TypeId, String), (&StatedSet, &str)> = BTreeMap::new();
    for set in &stated {
        let statement = || Box::new(set.clone());
        let mut structs = model.types.iter().enumerate().filter(|(_, t)| {
            matches!(t.body, Body::Struct(_)) && t.salesforce_name.as_deref() == Some(set.owner())
        });
        let owner = match (structs.next(), structs.next()) {
            (Some((id, _)), None) => id,
            (None, _) => {
                return Err(ListSemanticsError::NoType {
                    statement: statement(),
                    type_name: set.owner().to_owned(),
                })
            }
            (Some(_), Some(_)) => {
                return Err(ListSemanticsError::SeveralTypes {
                    statement: statement(),
                    type_name: set.owner().to_owned(),
                })
            }
        };
        let field = model
            .fields(owner)
            .iter()
            .find(|field| field.serde_name() == set.field())
            .ok_or_else(|| ListSemanticsError::NoField {
                statement: statement(),
            })?;
        if field.multiplicity != Multiplicity::List {
            return Err(ListSemanticsError::NotAList {
                statement: statement(),
            });
        }
        let item = match field.target {
            Target::Type(item) if matches!(model.types[item].body, Body::Struct(_)) => item,
            _ => {
                return Err(ListSemanticsError::ItemNotAStruct {
                    statement: statement(),
                })
            }
        };
        let holds = |key: &str| {
            model.fields(item).iter().any(|candidate| {
                candidate.serde_name() == key && candidate.multiplicity == Multiplicity::One
            })
        };
        let key = match set.key() {
            StatedKey::UniqueIdElement(element) => element.as_str(),
            StatedKey::DecomposedFileName if holds("fullName") => "fullName",
            StatedKey::DecomposedFileName => "name",
        };
        if !holds(key) {
            return Err(ListSemanticsError::NoKeyField {
                statement: statement(),
                key: key.to_owned(),
            });
        }
        let list = (owner, set.field().to_owned());
        match first_statements.get(&list) {
            // Two statements that give one list the same key agree.
            Some((_, earlier)) if *earlier == key => {}
            Some((first, earlier)) => {
                return Err(ListSemanticsError::ConflictingKeys {
                    first: Box::new((*first).clone()),
                    first_key: (*earlier).to_owned(),
                    second: statement(),
                    second_key: key.to_owned(),
                })
            }
            None => {
                first_statements.insert(list.clone(), (set, key));
            }
        }
        resolved.insert(
            list,
            ListSemantics::Set {
                keys: vec![key.to_owned()],
            },
        );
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
