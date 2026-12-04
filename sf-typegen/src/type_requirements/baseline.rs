//! [`BaselineTypes`]: the file of what an org with no added feature supports.
//!
//! A scratch org with no added feature supports some metadata types and some settings. A
//! type in this file needs no licence or feature, whatever the sample definitions of the
//! Metadata Coverage Report list beside it. The file is written from two results of a Metadata
//! API client, read for names only:
//!
//! | Input | Shape | Names read |
//! |---|---|---|
//! | describe result | `result.metadataObjects[]`, each with `xmlName` and an optional array `childXmlNames` | every `xmlName` and every child name, as type names |
//! | list of settings components | `result[]`, each with `fullName` | each `fullName` with `Settings` appended, as settings type names |
//!
//! Every other key of an input, such as an id, a user name or a date, is dropped by the reader
//! and cannot reach the file. The output is deterministic: names are sorted. Reading the file
//! is strict: it carries a `format` version, and a key that is not a field of the file is
//! refused.

use super::names::{check_ascending, strings, NameListError};
use super::requirements::Source;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The suffix of the name of a settings type, added to the name a client lists.
const SETTINGS_SUFFIX: &str = "Settings";

/// What an org with no added feature supports.
///
/// The JSON of this type is the baseline file. [`from_json`](Self::from_json) refuses a key
/// that is not a field of this type or of the types it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineTypes {
    /// The version of the file's format, [`FORMAT`](Self::FORMAT) for a file this crate writes.
    pub format: u64,
    /// The API version and label of the org the names were read from.
    pub sources: Vec<Source>,
    /// The metadata type names the org supports, in ascending order.
    pub types: BTreeSet<String>,
    /// The settings type names the org supports, in ascending order: the name a client lists
    /// followed by `Settings` (`Account` gives `AccountSettings`).
    pub settings: BTreeSet<String>,
}

/// Why a baseline could not be read or built.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BaselineReadError {
    /// The text is not JSON, or is not a baseline: a key is missing, unknown or of another
    /// type.
    #[error("not a baseline types file")]
    Json(#[from] serde_json::Error),
    /// A list of names is not in ascending order, repeats a name, or has an empty one.
    #[error(transparent)]
    Names(#[from] NameListError),
    /// The file is of a format this crate does not read.
    #[error("the baseline file has format {found}, and this crate reads format {supported}")]
    UnsupportedFormat {
        /// The `format` of the file.
        found: u64,
        /// The format this crate reads, [`BaselineTypes::FORMAT`].
        supported: u64,
    },
    /// An input is JSON of another shape than the table above describes.
    #[error("the {input} is not the result of a Metadata API client")]
    Input {
        /// Which input: `describe result` or `list of settings`.
        input: &'static str,
        /// The reader's error.
        #[source]
        source: serde_json::Error,
    },
    /// A name read from an input is empty.
    #[error("the {input} has an empty name")]
    EmptyName {
        /// Which input.
        input: &'static str,
    },
}

#[derive(Deserialize)]
struct DescribeInput {
    result: DescribeResult,
}

#[derive(Deserialize)]
struct DescribeResult {
    #[serde(rename = "metadataObjects")]
    metadata_objects: Vec<DescribedObject>,
}

#[derive(Deserialize)]
struct DescribedObject {
    #[serde(rename = "xmlName")]
    xml_name: String,
    #[serde(rename = "childXmlNames", default)]
    child_xml_names: Vec<String>,
}

#[derive(Deserialize)]
struct SettingsInput {
    result: Vec<ListedComponent>,
}

#[derive(Deserialize)]
struct ListedComponent {
    #[serde(rename = "fullName")]
    full_name: String,
}

impl BaselineTypes {
    /// The version of the file's format that this crate writes and reads.
    pub const FORMAT: u64 = 1;

    /// Builds the baseline of `source` from the JSON of a describe result and the JSON of a
    /// list of settings components, reading names only.
    ///
    /// # Errors
    ///
    /// Returns [`BaselineReadError::Input`] for an input of another shape, and
    /// [`BaselineReadError::EmptyName`] for an empty name.
    pub fn from_inputs(
        source: Source,
        describe: &str,
        settings: &str,
    ) -> Result<Self, BaselineReadError> {
        let describe: DescribeInput =
            serde_json::from_str(describe).map_err(|source| BaselineReadError::Input {
                input: "describe result",
                source,
            })?;
        let settings: SettingsInput =
            serde_json::from_str(settings).map_err(|source| BaselineReadError::Input {
                input: "list of settings",
                source,
            })?;
        let mut types = BTreeSet::new();
        for object in describe.result.metadata_objects {
            types.insert(object.xml_name);
            types.extend(object.child_xml_names);
        }
        if types.contains("") {
            return Err(BaselineReadError::EmptyName {
                input: "describe result",
            });
        }
        let mut names = BTreeSet::new();
        for component in settings.result {
            if component.full_name.is_empty() {
                return Err(BaselineReadError::EmptyName {
                    input: "list of settings",
                });
            }
            names.insert(format!("{}{SETTINGS_SUFFIX}", component.full_name));
        }
        Ok(Self {
            format: Self::FORMAT,
            sources: vec![source],
            types,
            settings: names,
        })
    }

    /// Whether the baseline lists a component named `name`, as a type or as a settings type.
    #[must_use]
    pub fn lists(&self, name: &str) -> bool {
        self.types.contains(name) || self.settings.contains(name)
    }

    /// Returns the baseline as pretty-printed JSON ending in a newline.
    ///
    /// # Errors
    ///
    /// Returns the [`serde_json::Error`] of the serializer, which does not happen for this type.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }

    /// Reads a baseline from JSON written by [`to_json`](Self::to_json).
    ///
    /// # Errors
    ///
    /// Returns [`BaselineReadError::UnsupportedFormat`] when the `format` key is an integer
    /// other than [`FORMAT`](Self::FORMAT), checked before any other key is read, and
    /// [`BaselineReadError::Json`] for text that is not JSON, lacks `format`, or has a key that
    /// is not a field of the file, and [`BaselineReadError::Names`] for a list of `types` or
    /// `settings` that has an empty name, repeats a name or is not in ascending order.
    pub fn from_json(json: &str) -> Result<Self, BaselineReadError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        if let Some(found) = value.get("format").and_then(serde_json::Value::as_u64) {
            if found != Self::FORMAT {
                return Err(BaselineReadError::UnsupportedFormat {
                    found,
                    supported: Self::FORMAT,
                });
            }
        }
        for list in ["types", "settings"] {
            check_ascending(list, strings(value.get(list)))?;
        }
        Ok(serde_json::from_value(value)?)
    }
}

impl Default for BaselineTypes {
    /// Returns a baseline of the current [`FORMAT`](Self::FORMAT) that lists nothing.
    fn default() -> Self {
        Self {
            format: Self::FORMAT,
            sources: Vec::new(),
            types: BTreeSet::new(),
            settings: BTreeSet::new(),
        }
    }
}
