//! [`TypeRequirements`]: the file that holds what each metadata type needs.

use super::names::{check_ascending, strings, NameListError};
use super::page::Page;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// One page that was read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The API version of the page, such as `67.0`, as the caller gave it.
    pub api_version: String,
    /// The label the caller gave the page.
    pub label: String,
}

/// An org edition that has a sample scratch definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Developer Edition.
    Developer,
    /// Professional Edition.
    Professional,
    /// Group Edition.
    Group,
    /// Enterprise Edition.
    Enterprise,
}

impl Edition {
    /// Returns the edition a heading of the page names, or `None` when the text is not one of
    /// `Developer`, `Professional`, `Group` and `Enterprise`.
    #[must_use]
    pub fn from_heading(heading: &str) -> Option<Self> {
        match heading {
            "Developer" => Some(Self::Developer),
            "Professional" => Some(Self::Professional),
            "Group" => Some(Self::Group),
            "Enterprise" => Some(Self::Enterprise),
            _ => None,
        }
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Developer => "Developer",
            Self::Professional => "Professional",
            Self::Group => "Group",
            Self::Enterprise => "Enterprise",
        })
    }
}

/// What the sample scratch definition of one metadata type names.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeRequirement {
    /// The scratch org features the definition names, upper-case and without a `:<number>`
    /// quantity suffix.
    pub features: BTreeSet<String>,
    /// The top-level keys of the `settings` object of the definition.
    pub settings: BTreeSet<String>,
    /// The editions of the definitions that these features and settings come from, without
    /// [`Enterprise`](Edition::Enterprise), in ascending order. A definition of one page is of
    /// one edition; when pages are united, the editions of every definition united. Empty,
    /// and then left out of the file, when every definition is of Enterprise.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub editions: BTreeSet<Edition>,
}

impl TypeRequirement {
    /// Adds the features, settings and editions of `other`.
    fn merge(&mut self, other: Self) {
        self.features.extend(other.features);
        self.settings.extend(other.settings);
        self.editions.extend(other.editions);
    }
}

/// What each metadata type needs in a scratch org, from the pages of the coverage report.
///
/// The JSON of this type is the requirements file. Every map and set is sorted, so the same
/// pages give the same bytes.
///
/// [`from_json`](Self::from_json) refuses a key that is not a field of this type or of the types
/// it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeRequirements {
    /// The version of the file's format, [`FORMAT`](Self::FORMAT) for a file this crate writes.
    pub format: u64,
    /// The pages read, in the order they were given.
    pub sources: Vec<Source>,
    /// Each type with a sample definition on a page, by type name.
    pub types: BTreeMap<String, TypeRequirement>,
    /// The type names that are on a page and have no sample definition on any page, in
    /// ascending order.
    pub undefined: Vec<String>,
}

impl Default for TypeRequirements {
    /// Returns requirements of the current [`FORMAT`](Self::FORMAT) that hold nothing.
    fn default() -> Self {
        Self {
            format: Self::FORMAT,
            sources: Vec::new(),
            types: BTreeMap::new(),
            undefined: Vec::new(),
        }
    }
}

/// Why requirements JSON was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RequirementsReadError {
    /// The text is not JSON, or is not requirements: a key is missing, unknown or of another
    /// type.
    #[error("not a type requirements file")]
    Json(#[from] serde_json::Error),
    /// A list of names is not in ascending order, repeats a name, or has an empty one.
    #[error(transparent)]
    Names(#[from] NameListError),
    /// The file is of a format this crate does not read.
    #[error("the requirements file has format {found}, and this crate reads format {supported}")]
    UnsupportedFormat {
        /// The `format` of the file.
        found: u64,
        /// The format this crate reads, [`TypeRequirements::FORMAT`].
        supported: u64,
    },
}

/// Checks every list of names of the requirements file `value`.
fn check_names(value: &serde_json::Value) -> Result<(), NameListError> {
    check_ascending("undefined", strings(value.get("undefined")))?;
    let Some(types) = value.get("types").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    for (name, requirement) in types {
        if name.is_empty() {
            return Err(NameListError::Empty {
                list: "types".to_owned(),
            });
        }
        for key in ["features", "settings"] {
            check_ascending(
                &format!("types.{name}.{key}"),
                strings(requirement.get(key)),
            )?;
        }
        let editions = requirement
            .get("editions")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|edition| serde_json::from_value::<Edition>(edition.clone()).ok());
        check_ascending(&format!("types.{name}.editions"), editions)?;
    }
    Ok(())
}

impl TypeRequirements {
    /// The version of the file's format that this crate writes and reads.
    pub const FORMAT: u64 = 1;

    /// Unites pages into one set of requirements.
    ///
    /// The sources are listed in the order given. A type that has a sample definition on several
    /// pages holds the union of their features and settings.
    #[must_use]
    pub fn union(pages: impl IntoIterator<Item = (Source, Page)>) -> Self {
        let mut united = Self::default();
        let mut undefined = BTreeSet::new();
        for (source, page) in pages {
            united.sources.push(source);
            for (name, requirement) in page.defined {
                match united.types.get_mut(&name) {
                    Some(held) => held.merge(requirement),
                    None => {
                        united.types.insert(name, requirement);
                    }
                }
            }
            undefined.extend(page.undefined);
        }
        united.undefined = undefined
            .into_iter()
            .filter(|name| !united.types.contains_key(name))
            .collect();
        united
    }

    /// Returns the requirements as pretty-printed JSON ending in a newline.
    ///
    /// # Errors
    ///
    /// Returns the [`serde_json::Error`] of the serializer, which does not happen for this type.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }

    /// Reads requirements from JSON written by [`to_json`](Self::to_json).
    ///
    /// # Errors
    ///
    /// Returns [`RequirementsReadError::UnsupportedFormat`] when the `format` key is an integer
    /// other than [`FORMAT`](Self::FORMAT), checked before any other key is read, and
    /// [`RequirementsReadError::Json`] for text that is not JSON, lacks `format`, or has a key
    /// that is not a field of the file, and [`RequirementsReadError::Names`] for a type with an
    /// empty name, and for a list of `undefined`, `features`, `settings` or `editions` that
    /// has an empty name, repeats a name or is not in ascending order.
    ///
    /// The order and the repeats of the keys of the `types` object are not checked: the JSON
    /// reader keeps one value per key, in key order, before this check sees them.
    pub fn from_json(json: &str) -> Result<Self, RequirementsReadError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        if let Some(found) = value.get("format").and_then(serde_json::Value::as_u64) {
            if found != Self::FORMAT {
                return Err(RequirementsReadError::UnsupportedFormat {
                    found,
                    supported: Self::FORMAT,
                });
            }
        }
        check_names(&value)?;
        Ok(serde_json::from_value(value)?)
    }

    /// Returns the number of types, with and without a sample definition.
    #[must_use]
    pub fn type_count(&self) -> usize {
        self.types.len() + self.undefined.len()
    }

    /// Returns each feature with the number of types that name it, most named first and, among
    /// features named by as many types, in ascending order.
    #[must_use]
    pub fn feature_counts(&self) -> Vec<(&str, usize)> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for requirement in self.types.values() {
            for feature in &requirement.features {
                *counts.entry(feature).or_default() += 1;
            }
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by(|(_, a), (_, b)| b.cmp(a));
        counts
    }
}
