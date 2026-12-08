//! [`DocumentationPages`]: the page of Salesforce's documentation for each metadata type.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The host and path every guide of Salesforce's developer documentation is served under.
const DOCUMENTATION_ROOT: &str = "https://developer.salesforce.com/docs";

/// The title of the entry of the guide's table of contents whose descendants are the pages
/// of the metadata types.
const TYPES_SECTION: &str = "Metadata Types";

/// The page of the Metadata API Developer Guide that documents each metadata type, by the
/// type's Salesforce name.
///
/// It holds no text of the guide: only its title, the release it describes, and the file
/// name of each page. [`from_guide`](Self::from_guide) reads them from the guide's table of
/// contents, and [`to_json`](Self::to_json) writes the file the generation reads with
/// [`from_json`](Self::from_json).
///
/// # Examples
///
/// ```
/// use sf_typegen::documentation_pages::DocumentationPages;
///
/// let guide = r#"{
///     "deliverable": "api_meta",
///     "doc_title": "Metadata API Developer Guide",
///     "version": {"release_version": "68.0", "version_url": "atlas.en-us.api_meta.meta"},
///     "toc": [{"text": "Reference", "children": [{"text": "Metadata Types", "children": [
///         {"text": "ApexClass", "a_attr": {"href": "meta_classes.htm"}}
///     ]}]}]
/// }"#;
///
/// let pages = DocumentationPages::from_guide(guide)?;
/// assert_eq!(pages.guide(), "Metadata API Developer Guide");
/// assert_eq!(
///     pages.url("ApexClass").as_deref(),
///     Some("https://developer.salesforce.com/docs/atlas.en-us.api_meta.meta/api_meta/meta_classes.htm"),
/// );
/// assert_eq!(pages.url("ApexTrigger"), None);
/// # Ok::<(), sf_typegen::documentation_pages::DocumentationPagesError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentationPages {
    /// The title of the guide.
    guide: String,
    /// The API version the guide describes, such as `68.0`.
    api_version: String,
    /// The URL the file names of `pages` are relative to, ending in `/`.
    base_url: String,
    /// The file name of each type's page, by the type's Salesforce name.
    pages: BTreeMap<String, String>,
}

/// The reply of the documentation site for one guide, as far as it is read.
#[derive(Deserialize)]
struct Guide {
    deliverable: String,
    doc_title: String,
    version: GuideVersion,
    toc: Vec<Entry>,
}

#[derive(Deserialize)]
struct GuideVersion {
    release_version: String,
    version_url: String,
}

/// One entry of a guide's table of contents.
#[derive(Deserialize)]
struct Entry {
    text: String,
    #[serde(default)]
    a_attr: Option<Link>,
    #[serde(default)]
    children: Vec<Entry>,
}

#[derive(Deserialize)]
struct Link {
    #[serde(default)]
    href: Option<String>,
}

impl DocumentationPages {
    /// Reads the pages from `guide`, the JSON the documentation site returns for the
    /// Metadata API Developer Guide at
    /// `https://developer.salesforce.com/docs/get_document/atlas.en-us.api_meta.meta`.
    ///
    /// A page is kept for every entry below the entry titled `Metadata Types` whose title
    /// is a type name, that is ASCII letters, digits and `_` only, and that links to a
    /// page. An entry with another title, such as `Metadata Coverage Report`, is a page
    /// about no one type.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentationPagesError::Guide`] when `guide` is not such JSON,
    /// [`DocumentationPagesError::NoTypesSection`] when its table of contents has no entry
    /// titled `Metadata Types`, and [`DocumentationPagesError::ConflictingPages`] when two
    /// entries with one title link to different pages.
    pub fn from_guide(guide: &str) -> Result<Self, DocumentationPagesError> {
        let guide: Guide = serde_json::from_str(guide).map_err(DocumentationPagesError::Guide)?;
        let section =
            find(&guide.toc, TYPES_SECTION).ok_or(DocumentationPagesError::NoTypesSection)?;
        let mut pages = BTreeMap::new();
        collect(&section.children, &mut pages)?;
        Ok(Self {
            guide: guide.doc_title,
            api_version: guide.version.release_version,
            base_url: format!(
                "{DOCUMENTATION_ROOT}/{}/{}/",
                guide.version.version_url, guide.deliverable
            ),
            pages,
        })
    }

    /// Reads the pages from the JSON [`to_json`](Self::to_json) writes.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentationPagesError::File`] when `json` is not that JSON.
    pub fn from_json(json: &str) -> Result<Self, DocumentationPagesError> {
        serde_json::from_str(json).map_err(DocumentationPagesError::File)
    }

    /// Returns the pages as indented JSON that ends in a line feed, with the types in
    /// ascending order of name, so that the same pages always give the same text.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self)
            .expect("a struct of strings and a map with string keys serializes");
        json.push('\n');
        json
    }

    /// Returns the title of the guide, such as `Metadata API Developer Guide`.
    #[must_use]
    pub fn guide(&self) -> &str {
        &self.guide
    }

    /// Returns the API version the guide described when it was read, such as `68.0`.
    #[must_use]
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the URL of the page that documents the type with the Salesforce name `name`,
    /// if the guide has one.
    ///
    /// The URL names no release, so it leads to the page of the current release.
    #[must_use]
    pub fn url(&self, name: &str) -> Option<String> {
        self.pages
            .get(name)
            .map(|page| format!("{}{page}", self.base_url))
    }

    /// Returns the Salesforce name of every type that has a page, in ascending order.
    pub fn type_names(&self) -> impl Iterator<Item = &str> {
        self.pages.keys().map(String::as_str)
    }

    /// Returns the number of types that have a page.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pages.len()
    }

    /// Whether no type has a page.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
}

/// Returns the first entry titled `title`, in document order, among `entries` and their
/// descendants.
fn find<'e>(entries: &'e [Entry], title: &str) -> Option<&'e Entry> {
    entries.iter().find_map(|entry| {
        if entry.text == title {
            Some(entry)
        } else {
            find(&entry.children, title)
        }
    })
}

/// Adds the page of every entry of `entries` and their descendants that is titled with a
/// type name.
fn collect(
    entries: &[Entry],
    pages: &mut BTreeMap<String, String>,
) -> Result<(), DocumentationPagesError> {
    for entry in entries {
        let href = entry.a_attr.as_ref().and_then(|link| link.href.as_deref());
        if let (true, Some(href)) = (is_type_name(&entry.text), href) {
            match pages.get(&entry.text) {
                Some(first) if first != href => {
                    return Err(DocumentationPagesError::ConflictingPages {
                        name: entry.text.clone(),
                        first: first.clone(),
                        second: href.to_owned(),
                    });
                }
                Some(_) => {}
                None => {
                    pages.insert(entry.text.clone(), href.to_owned());
                }
            }
        }
        collect(&entry.children, pages)?;
    }
    Ok(())
}

/// Whether `title` is ASCII letters, digits and `_` only, and not empty.
fn is_type_name(title: &str) -> bool {
    !title.is_empty()
        && title
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// The error of reading [`DocumentationPages`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DocumentationPagesError {
    /// The text is not the JSON the documentation site returns for a guide.
    #[error("the text is not the JSON of a documentation guide")]
    Guide(#[source] serde_json::Error),
    /// The guide's table of contents has no entry titled `Metadata Types`.
    #[error("the guide's table of contents has no entry titled `Metadata Types`")]
    NoTypesSection,
    /// Two entries of the table of contents with one title link to different pages.
    #[error("the guide lists `{name}` with the pages `{first}` and `{second}`")]
    ConflictingPages {
        /// The title of both entries.
        name: String,
        /// The page of the entry that comes first.
        first: String,
        /// The page of the later entry.
        second: String,
    },
    /// The text is not a documentation pages file.
    #[error("the text is not a documentation pages file")]
    File(#[source] serde_json::Error),
}
