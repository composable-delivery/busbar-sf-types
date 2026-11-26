//! [`Page`]: one page of the Metadata Coverage Report, read for what its types need.

use super::html::{attribute, decode_character_references, find_attribute, Attribute};
use super::requirements::{Edition, TypeRequirement};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The start of the tag of a heading.
const HEADING_TAG: &str = "<doc-heading";

/// The attribute that holds the escaped JSON of a sample scratch definition.
const CODE_BLOCK: &str = "code-block";

/// The `aria-level` of the heading of a metadata type.
const TYPE_LEVEL: &str = "2";

/// The `aria-level` of the heading of an edition.
const EDITION_LEVEL: &str = "3";

/// One page of the Metadata Coverage Report that lists every metadata type.
///
/// The page is HTML, and it is read as text, not as a document. Each metadata type is a
/// `doc-heading` tag with `aria-level="2"`, whose `header` attribute is the type name. After it,
/// a `doc-heading` tag with `aria-level="3"` and the `header` `Developer`, `Professional`,
/// `Group` or `Enterprise` is followed, before the next `doc-heading` tag, by an element with a
/// `code-block` attribute: the HTML-escaped JSON of the sample scratch definition of that
/// edition. Of the definition only the `features` array and the keys of the `settings` object
/// are kept.
///
/// The definition used for a type is the Enterprise one, else the Developer one, else the first
/// on the page. The [`editions`](TypeRequirement::editions) record it when it is not Enterprise.
/// A type has at most one heading of each edition.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    /// Each type with a sample definition, by type name.
    pub defined: BTreeMap<String, TypeRequirement>,
    /// The types with no sample definition.
    pub undefined: BTreeSet<String>,
}

/// Why a page was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PageReadError {
    /// The page cannot be read from its file.
    #[error("cannot read {}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The file has no heading of a metadata type, so it is not a page of the report in the
    /// layout that is read.
    #[error("{} has no heading of a metadata type", path.display())]
    NoTypeHeading {
        /// The file.
        path: PathBuf,
    },
    /// The file lists metadata types but none has a sample definition, so the layout of the
    /// page is not the one that is read.
    #[error(
        "{} lists {type_count} metadata types and none has a sample definition",
        path.display()
    )]
    NoSampleDefinition {
        /// The file.
        path: PathBuf,
        /// The number of types listed.
        type_count: usize,
    },
    /// The page lists a type name twice.
    #[error("the page lists the type {type_name} more than once")]
    DuplicateType {
        /// The type name.
        type_name: String,
    },
    /// A type has two headings of one edition.
    #[error("the page lists the type {type_name} with two headings of the edition {edition}")]
    DuplicateEdition {
        /// The type name.
        type_name: String,
        /// The edition.
        edition: Edition,
    },
    /// A feature of a definition has no name once its quantity suffix is removed.
    #[error("the sample definition of {type_name} ({edition}) names a feature with no name")]
    EmptyFeature {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
    },
    /// A `code-block` attribute has no closing quotation mark.
    #[error("the sample definition of {type_name} ({edition}) is not closed by a quotation mark")]
    UnclosedCodeBlock {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
    },
    /// A `code-block` is not JSON.
    #[error("the sample definition of {type_name} ({edition}) is not JSON")]
    InvalidJson {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
        /// The parse error.
        #[source]
        source: serde_json::Error,
    },
    /// A definition is JSON but not an object.
    #[error("the sample definition of {type_name} ({edition}) is not a JSON object")]
    NotAnObject {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
    },
    /// The `features` of a definition is not an array of strings.
    #[error("the features of {type_name} ({edition}) are not an array of strings")]
    FeaturesNotStrings {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
    },
    /// The `settings` of a definition is not an object.
    #[error("the settings of {type_name} ({edition}) are not an object")]
    SettingsNotAnObject {
        /// The type name.
        type_name: String,
        /// The edition of the definition.
        edition: Edition,
    },
}

/// The type whose headings are being read.
struct Listed {
    name: String,
    /// The editions that a heading of the type has named so far.
    editions: BTreeSet<Edition>,
    /// The sample definitions found so far.
    definitions: Vec<(Edition, TypeRequirement)>,
}

/// A `doc-heading` tag and where it lies in the page.
struct Heading<'p> {
    level: &'p str,
    header: String,
    /// The offset of the end of the tag.
    end: usize,
    /// The offset of the start of the next heading tag, or the length of the page.
    next: usize,
}

impl Page {
    /// Reads the page in the file at `path`, which is a saved copy of a page of the report.
    ///
    /// A saved page that is not the report, such as an error page, or whose layout has changed,
    /// is refused rather than read as a page with no types.
    ///
    /// # Errors
    ///
    /// Returns [`PageReadError::Io`] when the file cannot be read as UTF-8,
    /// [`NoTypeHeading`](PageReadError::NoTypeHeading) when the page has no heading of a
    /// metadata type, [`NoSampleDefinition`](PageReadError::NoSampleDefinition) when no type of
    /// the page has a sample definition, and the error of [`parse`](Self::parse) otherwise.
    pub fn read(path: &Path) -> Result<Self, PageReadError> {
        let html = std::fs::read_to_string(path).map_err(|source| PageReadError::Io {
            path: path.to_owned(),
            source,
        })?;
        let page = Self::parse(&html)?;
        if page.defined.is_empty() {
            let error = if page.undefined.is_empty() {
                PageReadError::NoTypeHeading {
                    path: path.to_owned(),
                }
            } else {
                PageReadError::NoSampleDefinition {
                    path: path.to_owned(),
                    type_count: page.undefined.len(),
                }
            };
            return Err(error);
        }
        Ok(page)
    }

    /// Reads the page in `html`.
    ///
    /// # Errors
    ///
    /// Returns [`PageReadError::DuplicateType`] for a type name that is listed twice,
    /// [`DuplicateEdition`](PageReadError::DuplicateEdition) for a type with two headings of
    /// one edition, and for a sample definition of any edition, whether or not it is the one
    /// used, [`UnclosedCodeBlock`](PageReadError::UnclosedCodeBlock),
    /// [`InvalidJson`](PageReadError::InvalidJson),
    /// [`NotAnObject`](PageReadError::NotAnObject),
    /// [`FeaturesNotStrings`](PageReadError::FeaturesNotStrings),
    /// [`EmptyFeature`](PageReadError::EmptyFeature) or
    /// [`SettingsNotAnObject`](PageReadError::SettingsNotAnObject).
    pub fn parse(html: &str) -> Result<Self, PageReadError> {
        let headings = headings(html);
        let mut page = Self::default();
        let mut current: Option<Listed> = None;
        for heading in &headings {
            if heading.level == TYPE_LEVEL {
                if let Some(listed) = current.take() {
                    page.finish(listed.name, listed.definitions)?;
                }
                current = Some(Listed {
                    name: heading.header.clone(),
                    editions: BTreeSet::new(),
                    definitions: Vec::new(),
                });
            } else if heading.level == EDITION_LEVEL {
                let (Some(listed), Some(edition)) =
                    (current.as_mut(), Edition::from_heading(&heading.header))
                else {
                    continue;
                };
                if !listed.editions.insert(edition) {
                    return Err(PageReadError::DuplicateEdition {
                        type_name: listed.name.clone(),
                        edition,
                    });
                }
                let between = &html[heading.end..heading.next];
                match find_attribute(between, CODE_BLOCK) {
                    Attribute::Absent => {}
                    Attribute::Unclosed => {
                        return Err(PageReadError::UnclosedCodeBlock {
                            type_name: listed.name.clone(),
                            edition,
                        });
                    }
                    Attribute::Value(escaped) => {
                        let json = decode_character_references(escaped);
                        listed
                            .definitions
                            .push((edition, requirement(&listed.name, edition, &json)?));
                    }
                }
            }
        }
        if let Some(listed) = current {
            page.finish(listed.name, listed.definitions)?;
        }
        Ok(page)
    }

    /// Records a type with the definitions found under its heading.
    fn finish(
        &mut self,
        name: String,
        mut definitions: Vec<(Edition, TypeRequirement)>,
    ) -> Result<(), PageReadError> {
        if self.defined.contains_key(&name) || self.undefined.contains(&name) {
            return Err(PageReadError::DuplicateType { type_name: name });
        }
        let chosen = [Edition::Enterprise, Edition::Developer]
            .iter()
            .find_map(|wanted| {
                definitions
                    .iter()
                    .position(|(edition, _)| edition == wanted)
            })
            .or_else(|| (!definitions.is_empty()).then_some(0));
        match chosen {
            Some(index) => {
                let (edition, mut requirement) = definitions.swap_remove(index);
                if edition != Edition::Enterprise {
                    requirement.editions.insert(edition);
                }
                self.defined.insert(name, requirement);
            }
            None => {
                self.undefined.insert(name);
            }
        }
        Ok(())
    }
}

/// Returns each `doc-heading` tag of `html`, in order.
fn headings(html: &str) -> Vec<Heading<'_>> {
    let mut starts = Vec::new();
    let mut from = 0;
    while let Some(offset) = html[from..].find(HEADING_TAG) {
        starts.push(from + offset);
        from += offset + HEADING_TAG.len();
    }
    let mut headings = Vec::new();
    for (index, &start) in starts.iter().enumerate() {
        let next = starts.get(index + 1).copied().unwrap_or(html.len());
        let Some(length) = html[start..next].find('>') else {
            continue;
        };
        let tag = &html[start..start + length];
        let (Some(level), Some(header)) = (attribute(tag, "aria-level"), attribute(tag, "header"))
        else {
            continue;
        };
        headings.push(Heading {
            level,
            header: decode_character_references(header).into_owned(),
            end: start + length + 1,
            next,
        });
    }
    headings
}

/// Returns the requirement named by the JSON of a sample definition.
fn requirement(
    type_name: &str,
    edition: Edition,
    json: &str,
) -> Result<TypeRequirement, PageReadError> {
    let name = || type_name.to_owned();
    let value: Value = serde_json::from_str(json).map_err(|source| PageReadError::InvalidJson {
        type_name: name(),
        edition,
        source,
    })?;
    let Value::Object(definition) = value else {
        return Err(PageReadError::NotAnObject {
            type_name: name(),
            edition,
        });
    };
    let features = match definition.get("features") {
        None => BTreeSet::new(),
        Some(Value::Array(items)) => {
            let mut features = BTreeSet::new();
            for item in items {
                let written = item
                    .as_str()
                    .ok_or_else(|| PageReadError::FeaturesNotStrings {
                        type_name: name(),
                        edition,
                    })?;
                let named = feature(written);
                if named.is_empty() {
                    return Err(PageReadError::EmptyFeature {
                        type_name: name(),
                        edition,
                    });
                }
                features.insert(named);
            }
            features
        }
        Some(_) => {
            return Err(PageReadError::FeaturesNotStrings {
                type_name: name(),
                edition,
            });
        }
    };
    let settings = match definition.get("settings") {
        None => BTreeSet::new(),
        Some(Value::Object(settings)) => settings.keys().cloned().collect(),
        Some(_) => {
            return Err(PageReadError::SettingsNotAnObject {
                type_name: name(),
                edition,
            });
        }
    };
    Ok(TypeRequirement {
        features,
        settings,
        editions: BTreeSet::new(),
    })
}

/// Returns a feature name upper-case and without a trailing `:<number>` quantity.
fn feature(written: &str) -> String {
    let name = match written.rsplit_once(':') {
        Some((name, quantity))
            if !quantity.is_empty() && quantity.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            name
        }
        _ => written,
    };
    name.to_uppercase()
}
