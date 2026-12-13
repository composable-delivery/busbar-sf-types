//! [`MetadataRegistry`]: the registry file, parsed and checked against itself.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::raw::{RegistryFile, RegistryType};

/// Where the registry file comes from: the `SOURCE` file beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The repository URL.
    pub repository: String,
    /// The commit the registry file was copied at, 40 hexadecimal digits.
    pub commit: String,
}

impl Source {
    /// Reads the repository URL from the first line and the commit from the second.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::Source`] unless the text is a URL line and a 40-digit
    /// hexadecimal commit line, and nothing else.
    pub fn parse(text: &str) -> Result<Self, RegistryError> {
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        match lines.as_slice() {
            [repository, commit]
                if repository.starts_with("https://")
                    && commit.len() == 40
                    && commit.bytes().all(|byte| byte.is_ascii_hexdigit()) =>
            {
                Ok(Self {
                    repository: (*repository).to_owned(),
                    commit: (*commit).to_owned(),
                })
            }
            _ => Err(RegistryError::Source),
        }
    }
}

/// One place where an index of the file contradicts the types it points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disagreement {
    /// The index: `suffixes`, `strictDirectoryNames`, `childTypes` or `children.suffixes`.
    pub index: &'static str,
    /// The key of the entry.
    pub key: String,
    /// What disagrees.
    pub reason: String,
}

impl fmt::Display for Disagreement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} `{}`: {}", self.index, self.key, self.reason)
    }
}

/// Why a registry file was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RegistryError {
    /// The file is not JSON of the registry's shape: malformed, a field missing, or a field or
    /// strategy value the generator does not know.
    #[error("the registry is not understood: {0}")]
    Json(#[from] serde_json::Error),
    /// The `SOURCE` file is not a repository URL line and a commit line.
    #[error("SOURCE must hold a repository URL line and a 40-digit commit line")]
    Source,
    /// An object's key is not the `id` of the type it holds.
    #[error("the type under key `{key}` has the id `{id}`")]
    KeyIsNotId {
        /// The key.
        key: String,
        /// The type's `id`.
        id: String,
    },
    /// Two types, top-level or child, share an `id` or a `name`.
    #[error("two types share the {what} `{value}`")]
    Duplicate {
        /// `id` or `name`.
        what: &'static str,
        /// The repeated value.
        value: String,
    },
    /// An index contradicts the types.
    #[error("the registry's indexes disagree with its types:\n{}", lines(.0))]
    IndexesDisagree(Vec<Disagreement>),
}

fn lines(disagreements: &[Disagreement]) -> String {
    disagreements
        .iter()
        .map(|disagreement| format!("  {disagreement}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A registry file whose indexes agree with its types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataRegistry {
    /// Where the file comes from.
    pub source: Source,
    /// The file.
    pub file: RegistryFile,
    /// The `suffixes` index as suffix and type name, sorted by suffix. The suffix of an entry
    /// is the type's `suffix` or its `legacySuffix`.
    pub suffixes: Vec<(String, String)>,
    /// The `children.suffixes` indexes of all parents, as suffix and type name, sorted by
    /// suffix. The suffix of an entry is the child type's `suffix` or its `legacySuffix`.
    pub child_suffixes: Vec<(String, String)>,
}

/// A type with the id of the top-level type that holds it, when it is a child.
struct Located<'file> {
    parent: Option<&'file str>,
    value: &'file RegistryType,
}

impl MetadataRegistry {
    /// Parses `json` and `source` and checks the indexes against the types.
    ///
    /// The checks:
    ///
    /// - every key is the `id` of its type, and no `id` or `name` is used twice;
    /// - every `suffixes` entry names a type whose `suffix` or `legacySuffix` is the key;
    /// - `strictDirectoryNames` and the types with `strictDirectoryName` are the same set, and
    ///   each key is the type's `directoryName`;
    /// - `childTypes` and the parents' `children.types` are the same pairs;
    /// - every `children.suffixes` entry names a child of its own parent whose `suffix` or
    ///   `legacySuffix` is the key, and no suffix names two children.
    ///
    /// # Errors
    ///
    /// Returns the [`RegistryError`] of the first failed step; every disagreement of the
    /// indexes is listed together.
    pub fn parse(json: &str, source: &str) -> Result<Self, RegistryError> {
        let source = Source::parse(source)?;
        let file: RegistryFile = serde_json::from_str(json)?;
        let mut located: BTreeMap<&str, Located<'_>> = BTreeMap::new();
        let mut names: BTreeSet<&str> = BTreeSet::new();
        for (key, value) in &file.types {
            record(&mut located, &mut names, key, None, value)?;
            if let Some(children) = &value.children {
                for (child_key, child) in &children.types {
                    record(&mut located, &mut names, child_key, Some(key), child)?;
                }
            }
        }

        let mut found = Vec::new();
        let mut suffixes = Vec::new();
        for (suffix, id) in &file.suffixes {
            let key = || suffix.clone();
            match located.get(id.as_str()) {
                None => found.push(disagreement(
                    "suffixes",
                    key(),
                    format!("names no type `{id}`"),
                )),
                Some(target) if !has_suffix(target.value, suffix) => found.push(disagreement(
                    "suffixes",
                    key(),
                    format!("`{id}` has the suffix {:?}", target.value.suffix),
                )),
                Some(target) => suffixes.push((suffix.clone(), target.value.name.clone())),
            }
        }

        for (directory, id) in &file.strict_directory_names {
            let key = || directory.clone();
            match located.get(id.as_str()) {
                Some(target) if target.parent.is_none() => {
                    if target.value.directory_name != *directory {
                        found.push(disagreement(
                            "strictDirectoryNames",
                            key(),
                            format!("`{id}` has the directory `{}`", target.value.directory_name),
                        ));
                    }
                    if !target.value.strict_directory_name {
                        found.push(disagreement(
                            "strictDirectoryNames",
                            key(),
                            format!("`{id}` does not have strictDirectoryName"),
                        ));
                    }
                }
                _ => found.push(disagreement(
                    "strictDirectoryNames",
                    key(),
                    format!("names no top-level type `{id}`"),
                )),
            }
        }
        for (id, top) in &file.types {
            let listed = file.strict_directory_names.get(&top.directory_name);
            if top.strict_directory_name && listed != Some(id) {
                found.push(disagreement(
                    "strictDirectoryNames",
                    top.directory_name.clone(),
                    format!("`{id}` has strictDirectoryName but the index names {listed:?}"),
                ));
            }
        }

        for (child, parent) in &file.child_types {
            let held = located.get(child.as_str()).and_then(|target| target.parent);
            if held != Some(parent.as_str()) {
                found.push(disagreement(
                    "childTypes",
                    child.clone(),
                    format!("names the parent `{parent}`, the types give {held:?}"),
                ));
            }
        }
        for (id, target) in &located {
            if let Some(parent) = target.parent {
                if file.child_types.get(*id).map(String::as_str) != Some(parent) {
                    found.push(disagreement(
                        "childTypes",
                        (*id).to_owned(),
                        format!("is a child of `{parent}` but the index does not say so"),
                    ));
                }
            }
        }

        let mut child_suffixes: BTreeMap<String, String> = BTreeMap::new();
        for (parent, top) in &file.types {
            let Some(children) = &top.children else {
                continue;
            };
            for (suffix, id) in &children.suffixes {
                let Some(child) = children.types.get(id) else {
                    found.push(disagreement(
                        "children.suffixes",
                        suffix.clone(),
                        format!("of `{parent}` names `{id}`, which is not its child"),
                    ));
                    continue;
                };
                if !has_suffix(child, suffix) {
                    found.push(disagreement(
                        "children.suffixes",
                        suffix.clone(),
                        format!("`{id}` has the suffix {:?}", child.suffix),
                    ));
                }
                if let Some(earlier) = child_suffixes.insert(suffix.clone(), child.name.clone()) {
                    if earlier != child.name {
                        found.push(disagreement(
                            "children.suffixes",
                            suffix.clone(),
                            format!("names both `{earlier}` and `{}`", child.name),
                        ));
                    }
                }
            }
        }
        if !found.is_empty() {
            return Err(RegistryError::IndexesDisagree(found));
        }

        suffixes.sort();
        Ok(Self {
            source,
            file,
            suffixes,
            child_suffixes: child_suffixes.into_iter().collect(),
        })
    }
}

fn record<'file>(
    located: &mut BTreeMap<&'file str, Located<'file>>,
    names: &mut BTreeSet<&'file str>,
    key: &'file str,
    parent: Option<&'file str>,
    value: &'file RegistryType,
) -> Result<(), RegistryError> {
    if key != value.id {
        return Err(RegistryError::KeyIsNotId {
            key: key.to_owned(),
            id: value.id.clone(),
        });
    }
    if located.insert(key, Located { parent, value }).is_some() {
        return Err(RegistryError::Duplicate {
            what: "id",
            value: key.to_owned(),
        });
    }
    if !names.insert(&value.name) {
        return Err(RegistryError::Duplicate {
            what: "name",
            value: value.name.clone(),
        });
    }
    Ok(())
}

fn has_suffix(value: &RegistryType, suffix: &str) -> bool {
    value.suffix.as_deref() == Some(suffix) || value.legacy_suffix.as_deref() == Some(suffix)
}

fn disagreement(index: &'static str, key: String, reason: String) -> Disagreement {
    Disagreement { index, key, reason }
}
