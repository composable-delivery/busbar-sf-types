//! The text kinds given to a generation: the string fields whose text a reference page states
//! is the name of an object, the path of a field or a formula.
//!
//! The file is TOML, read by [`TextKindsFile::from_toml`], one `[[field]]` table per field:
//!
//! ```toml
//! [[field]]
//! type = "CustomField"         # the Salesforce name of the struct that holds the field
//! field = "referenceTo"        # the wire name of the field
//! kind = "object_name"         # "object_name", "field_path" or "formula"
//! page = "CustomField"         # the type whose reference page states it
//! ```
//!
//! A string field the file does not name has no kind and stays a `String`. The page of an
//! entry states what the text names; the header of the committed file says what the form of a
//! field path rests on where the page does not give it.

use super::model::{Body, Model, Target, TypeId};
use super::{Multiplicity, ScalarKind, TextKind};
use crate::documentation_pages::DocumentationPages;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The text kinds file: one [`TextKindEntry`] for each string field a page states the kind of.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TextKindsFile {
    /// The entries, in the order of the file. Private, so that every value was checked by
    /// [`from_toml`](Self::from_toml).
    #[serde(default, rename = "field")]
    fields: Vec<TextKindEntry>,
}

/// One string field and the kind a reference page states of its text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TextKindEntry {
    /// The Salesforce name of the struct that holds the field, such as `CustomField`.
    #[serde(rename = "type")]
    pub type_name: String,
    /// The wire name of the field, such as `referenceTo`.
    pub field: String,
    /// What the page states the text is.
    pub kind: TextKind,
    /// The Metadata API type whose reference page states it, such as `CustomField`. The page
    /// of a component type also describes the types its fields hold.
    pub page: String,
}

impl TextKindEntry {
    /// Names the entry in a message: `CustomField.referenceTo`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}.{}", self.type_name, self.field)
    }
}

/// The error of reading a text kinds file that is not of its shape, or that has an entry
/// without a page or two entries for one field.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TextKindsReadError {
    /// The text is not TOML of the file's shape.
    #[error("the text kinds file is not of its shape")]
    Toml(#[from] toml_edit::de::Error),
    /// An entry names no page.
    #[error("{entry} names no page")]
    NoPage {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// Two entries name one field.
    #[error("{entry} is named twice")]
    Duplicate {
        /// The entry, as `Type.field`.
        entry: String,
    },
}

/// The error of applying a text kinds file to the declarations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TextKindsError {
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
    /// The field is not one string or a list of strings.
    #[error("{entry}: the field is not a string or a list of strings")]
    NotText {
        /// The entry, as `Type.field`.
        entry: String,
    },
    /// The page names a type that has no reference page among the documentation pages given
    /// to the generation.
    #[error("{entry}: {page} has no reference page")]
    NoPage {
        /// The entry, as `Type.field`.
        entry: String,
        /// The type the entry names as its page.
        page: String,
    },
}

impl TextKindsFile {
    /// Reads the file's text.
    ///
    /// # Errors
    ///
    /// Returns [`TextKindsReadError`] when the text is not of the file's shape, an entry names
    /// no page, or two entries name one field.
    pub fn from_toml(text: &str) -> Result<Self, TextKindsReadError> {
        let file: Self = toml_edit::de::from_str(text)?;
        let mut named = BTreeSet::new();
        for entry in &file.fields {
            if entry.page.trim().is_empty() {
                return Err(TextKindsReadError::NoPage {
                    entry: entry.name(),
                });
            }
            if !named.insert((entry.type_name.as_str(), entry.field.as_str())) {
                return Err(TextKindsReadError::Duplicate {
                    entry: entry.name(),
                });
            }
        }
        Ok(file)
    }

    /// Returns the entries, in the order of the file.
    #[must_use]
    pub fn fields(&self) -> &[TextKindEntry] {
        &self.fields
    }
}

/// The kind of each field `file` names, by the struct and the field's wire name as serde
/// writes it.
type Resolved = BTreeMap<(TypeId, String), TextKind>;

/// Finds the field each entry of `file` names in `model`, checks it, and gives it its kind.
/// A struct with a required field of a kind whose type has no `Default`
/// ([`TextKind::has_default`]) then derives none, and so does each struct that requires it.
///
/// `pages` holds the types that have a reference page; `None` when the generation was given no
/// documentation pages, and then no entry's page is checked.
///
/// # Errors
///
/// Returns [`TextKindsError`] for the first entry whose type is not one generated struct,
/// whose field is not a string or a list of strings of that struct, or whose page is of a type
/// without a reference page. `model` is unchanged then.
pub(super) fn apply(
    model: &mut Model,
    file: Option<&TextKindsFile>,
    pages: Option<&DocumentationPages>,
) -> Result<(), TextKindsError> {
    let mut resolved = Resolved::new();
    for entry in file.map(|file| file.fields.as_slice()).unwrap_or_default() {
        let name = entry.name();
        let mut structs = model.types.iter().enumerate().filter(|(_, t)| {
            matches!(t.body, Body::Struct(_))
                && t.salesforce_name.as_deref() == Some(entry.type_name.as_str())
        });
        let owner = match (structs.next(), structs.next()) {
            (Some((id, _)), None) => id,
            (None, _) => {
                return Err(TextKindsError::NoType {
                    entry: name,
                    type_name: entry.type_name.clone(),
                })
            }
            (Some(_), Some(_)) => {
                return Err(TextKindsError::SeveralTypes {
                    entry: name,
                    type_name: entry.type_name.clone(),
                })
            }
        };
        let field = model
            .fields(owner)
            .iter()
            .find(|field| field.serde_name() == entry.field)
            .ok_or_else(|| TextKindsError::NoField {
                entry: name.clone(),
            })?;
        if field.target != Target::Scalar(ScalarKind::String)
            || field.multiplicity == Multiplicity::Map
        {
            return Err(TextKindsError::NotText { entry: name });
        }
        if pages.is_some_and(|pages| pages.url(&entry.page).is_none()) {
            return Err(TextKindsError::NoPage {
                entry: name,
                page: entry.page.clone(),
            });
        }
        resolved.insert((owner, entry.field.clone()), entry.kind);
    }
    for (id, generated) in model.types.iter_mut().enumerate() {
        let Body::Struct(fields) = &mut generated.body else {
            continue;
        };
        for field in fields {
            field.text_kind = resolved.get(&(id, field.serde_name())).copied();
        }
    }
    model.mark_defaults();
    Ok(())
}
