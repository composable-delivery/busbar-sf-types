//! [`Limits`], the bounds every reader of a document's text enforces.

use crate::descriptor::{UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN};

/// The bounds under which a document's text is read.
///
/// The text comes from repositories the caller does not control. Every reader of it checks
/// these bounds over the whole text, before it builds a [`Document`](super::Document) or
/// deserializes a type: [`Document::parse`](super::Document::parse),
/// [`XmlSerializable::from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml),
/// [`undeclared_elements`](crate::descriptor::undeclared_elements) and the functions of
/// [`dyn_component`](crate::dyn_component). A text that passes a bound exactly is accepted;
/// a text one past it is refused with the [`DocumentError`](super::DocumentError) variant
/// that names the bound.
///
/// [`Limits::DEFAULT`] is what each of those readers uses, except
/// [`Document::parse_within`](super::Document::parse_within), which takes the limits as an
/// argument.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{Document, Limits};
///
/// let limits = Limits { max_depth: 2, ..Limits::DEFAULT };
/// assert!(Document::parse_within("<a><b/></a>", &limits).is_ok());
/// assert!(Document::parse_within("<a><b><c/></b></a>", &limits).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Limits {
    /// The most bytes the text may hold.
    pub max_input_bytes: usize,
    /// The most elements that may be open at once, the root included.
    pub max_depth: usize,
    /// The most bytes in the name of an element or an attribute, a namespace prefix included.
    pub max_name_len: usize,
    /// The most attributes one element may have, namespace declarations included.
    pub max_attributes: usize,
    /// The most nodes the document may hold.
    ///
    /// An element, a run of text, a CDATA section, a comment, a processing instruction and the
    /// XML declaration are one node each. A run of text is the characters and references
    /// between two other nodes.
    pub max_nodes: usize,
}

impl Limits {
    /// The limits of every reader that does not take them as an argument.
    ///
    /// | Limit | Value | Reason |
    /// |---|---|---|
    /// | `max_input_bytes` | 33 554 432 (32 MiB) | Over thirty times the largest metadata file of the test corpora, so a real file is never refused, and small enough that the text and a tree of it fit in memory. |
    /// | `max_depth` | [`UNDECLARED_MAX_DEPTH`] (128) | The limit [`undeclared_elements`](crate::descriptor::undeclared_elements) has always enforced; Metadata API documents are under 20 levels deep. |
    /// | `max_name_len` | [`UNDECLARED_MAX_NAME_LEN`] (255) | The limit [`undeclared_elements`](crate::descriptor::undeclared_elements) has always enforced; a Salesforce API name is at most 80 characters. |
    /// | `max_attributes` | 64 | A metadata element has a handful of attributes (`xmlns`, `xsi:type`, `xsi:nil`); this is an order of magnitude more, and bounds the work done per tag. |
    /// | `max_nodes` | 4 000 000 | Bounds the memory of a tree independently of the byte count: a document of empty elements has a node for every four bytes. A 32 MiB indented document of real metadata holds about a million nodes. |
    pub const DEFAULT: Self = Self {
        max_input_bytes: 32 * 1024 * 1024,
        max_depth: UNDECLARED_MAX_DEPTH,
        max_name_len: UNDECLARED_MAX_NAME_LEN,
        max_attributes: 64,
        max_nodes: 4_000_000,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
