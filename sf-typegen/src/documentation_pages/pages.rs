//! [`DocumentationPages`]: the page of Salesforce's documentation for each metadata type.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The title of the section of the index whose entries are the pages of the Metadata API.
const GUIDE: &str = "Metadata API Developer Guide";

/// The end of the URL of the Markdown text of a page.
const MARKDOWN_EXTENSION: &str = ".md";

/// The end of the URL of the same page as a browser shows it.
const PAGE_EXTENSION: &str = ".html";

/// The page of the Metadata API Developer Guide that documents each type, by the type's
/// Salesforce name.
///
/// It holds no text of the guide: only its title and the URL of each page.
/// [`from_index`](Self::from_index) reads them from the index of pages Salesforce publishes,
/// and [`to_json`](Self::to_json) writes the file the generation reads with
/// [`from_json`](Self::from_json).
///
/// # Examples
///
/// ```
/// use sf_typegen::documentation_pages::DocumentationPages;
///
/// let index = [
///     "## Metadata API Developer Guide",
///     "",
///     "- [Quick Start](https://developer.salesforce.com/docs/platform/api-metadata/guide/quickstart.md)",
///     "- [ApexClass](https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.md)",
///     "",
///     "## Tooling API Developer Guide",
///     "",
///     "- [ApexTrigger](https://developer.salesforce.com/docs/platform/api-tooling/references/tooling-objects/tooling-apextrigger.md)",
/// ]
/// .join("\n");
///
/// let pages = DocumentationPages::from_index(&index)?;
/// assert_eq!(pages.guide(), "Metadata API Developer Guide");
/// assert_eq!(
///     pages.url("ApexClass"),
///     Some("https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html"),
/// );
/// assert_eq!(pages.url("ApexTrigger"), None);
/// # Ok::<(), sf_typegen::documentation_pages::DocumentationPagesError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentationPages {
    /// The title of the guide.
    guide: String,
    /// The URL of each type's page, by the type's Salesforce name.
    pages: BTreeMap<String, String>,
}

impl DocumentationPages {
    /// Reads the pages from `index`, the text of
    /// `https://developer.salesforce.com/docs/llms-platform-obj-meta-tool.txt`: a Markdown
    /// file with a `## ` heading for each guide and a list item `- [title](URL)` for each of
    /// the guide's pages.
    ///
    /// A page is kept for every item of the section headed `Metadata API Developer Guide`
    /// whose title is a type name, that is ASCII letters, digits and `_` only. An item with
    /// another title, such as `Quick Start`, is a page about no one type. The URL of an
    /// item is that of the page's Markdown text and ends in `.md`; the URL kept is that of
    /// the page a browser shows, which ends in `.html`.
    ///
    /// The index also lists the page of a type as it was in one release, under a path
    /// segment such as `v68.0`. Such an item is not kept: the page kept names no release, so
    /// it leads to the current one.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentationPagesError::NoGuide`] when `index` has no such section or the
    /// section has no page of a type, [`DocumentationPagesError::NotMarkdown`] when the URL
    /// of a type's item does not end in `.md`, and
    /// [`DocumentationPagesError::ConflictingPages`] when two items with one title link to
    /// different pages.
    pub fn from_index(index: &str) -> Result<Self, DocumentationPagesError> {
        let mut pages: BTreeMap<String, String> = BTreeMap::new();
        let mut in_guide = false;
        for line in index.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                in_guide = heading.trim() == GUIDE;
                continue;
            }
            let Some((title, markdown)) = in_guide.then(|| list_item(line)).flatten() else {
                continue;
            };
            if !is_type_name(title) || names_release(markdown) {
                continue;
            }
            let Some(stem) = markdown.strip_suffix(MARKDOWN_EXTENSION) else {
                return Err(DocumentationPagesError::NotMarkdown {
                    name: title.to_owned(),
                    url: markdown.to_owned(),
                });
            };
            let url = format!("{stem}{PAGE_EXTENSION}");
            match pages.get(title) {
                Some(first) if *first != url => {
                    return Err(DocumentationPagesError::ConflictingPages {
                        name: title.to_owned(),
                        first: first.clone(),
                        second: url,
                    });
                }
                Some(_) => {}
                None => {
                    pages.insert(title.to_owned(), url);
                }
            }
        }
        if pages.is_empty() {
            return Err(DocumentationPagesError::NoGuide);
        }
        Ok(Self {
            guide: GUIDE.to_owned(),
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
            .expect("a struct of a string and a map with string keys serializes");
        json.push('\n');
        json
    }

    /// Returns the title of the guide, `Metadata API Developer Guide`.
    #[must_use]
    pub fn guide(&self) -> &str {
        &self.guide
    }

    /// Returns the URL of the page that documents the type with the Salesforce name `name`,
    /// if the guide has one.
    ///
    /// The URL names no release, so it leads to the page of the current release.
    #[must_use]
    pub fn url(&self, name: &str) -> Option<&str> {
        self.pages.get(name).map(String::as_str)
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

/// Returns the title and the URL of `line` when it is a list item `- [title](URL)` with
/// nothing after the link.
fn list_item(line: &str) -> Option<(&str, &str)> {
    let (title, url) = line
        .strip_prefix("- [")?
        .strip_suffix(')')?
        .split_once("](")?;
    Some((title, url))
}

/// Whether `title` is ASCII letters, digits and `_` only, and not empty.
fn is_type_name(title: &str) -> bool {
    !title.is_empty()
        && title
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// Whether a path segment of `url` names a release: `v`, digits, `.` and digits, such as
/// `v68.0`.
fn names_release(url: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    url.split('/').any(|segment| {
        segment
            .strip_prefix('v')
            .and_then(|version| version.split_once('.'))
            .is_some_and(|(major, minor)| digits(major) && digits(minor))
    })
}

/// The error of reading [`DocumentationPages`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DocumentationPagesError {
    /// The index has no section headed `Metadata API Developer Guide` with a page of a type.
    #[error("the index has no section `## {GUIDE}` that lists the page of a type")]
    NoGuide,
    /// The URL of the item of a type does not end in `.md`.
    #[error("the index lists `{name}` with the URL `{url}`, which does not end in `.md`")]
    NotMarkdown {
        /// The title of the item.
        name: String,
        /// Its URL.
        url: String,
    },
    /// Two items of the guide with one title link to different pages.
    #[error("the index lists `{name}` with the pages `{first}` and `{second}`")]
    ConflictingPages {
        /// The title of both items.
        name: String,
        /// The page of the item that comes first.
        first: String,
        /// The page of the later item.
        second: String,
    },
    /// The text is not a documentation pages file.
    #[error("the text is not a documentation pages file")]
    File(#[source] serde_json::Error),
}
