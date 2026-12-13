//! [`Limits`], the bounds every reader of a document's text enforces.

use crate::descriptor::{UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN};

/// The bounds under which a document's text is read.
///
/// The text comes from repositories the caller does not control. Every reader of it checks
/// these bounds over the whole text, before it builds a [`Document`](super::Document) or
/// deserializes a type: [`Document::parse`](super::Document::parse),
/// [`XmlSerializable::from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml),
/// [`undeclared_elements`](crate::descriptor::undeclared_elements) and the functions of
/// `dyn_component` module (the `dyn-component` feature). A text exactly at a bound is
/// accepted; a text one past it is refused with the [`DocumentError`](super::DocumentError)
/// variant that names the bound. [`Document::parse`](super::Document::parse) returns that
/// error; the other readers return an [`XmlError::Deserialize`](crate::traits::XmlError) whose
/// source it is, and a parse function of `dyn_component` wraps that in its own error.
///
/// [`Limits::DEFAULT`] is what each of those readers uses.
/// [`Document::parse_within`](super::Document::parse_within) takes the limits as an argument,
/// and a [`Document`](super::Document) keeps the limits it was parsed under: its
/// [`read`](super::Document::read) and [`update`](super::Document::update) use them. The fields are private so that a limit can be added without breaking a caller:
/// start from [`Limits::DEFAULT`], change a limit with its `with_` method, and read one with
/// the method of its name.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::document::{Document, Limits};
///
/// let limits = Limits::DEFAULT.with_max_depth(2);
/// assert_eq!(limits.max_depth(), 2);
/// assert!(Document::parse_within("<a><b/></a>", &limits).is_ok());
/// assert!(Document::parse_within("<a><b><c/></b></a>", &limits).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Limits {
    max_input_bytes: usize,
    max_depth: usize,
    max_name_len: usize,
    max_attributes: usize,
    max_nodes: usize,
}

impl Limits {
    /// The limits of every reader that does not take them as an argument.
    ///
    /// | Limit | Value | Reason |
    /// |---|---|---|
    /// | `max_input_bytes` | 33 554 432 (32 MiB) | Over thirty times the largest metadata file of the test corpora, so a real file is never refused, and small enough that the text and a tree of it fit in memory. |
    /// | `max_depth` | [`UNDECLARED_MAX_DEPTH`] (128) | The deepest nesting a typed read can follow on the call stack; Metadata API documents are under 20 levels deep. |
    /// | `max_name_len` | [`UNDECLARED_MAX_NAME_LEN`] (255) | The longest element name the document checks accept; a Salesforce API name is at most 80 characters. |
    /// | `max_attributes` | 64 | A metadata element has a handful of attributes (`xmlns`, `xsi:type`, `xsi:nil`); this is an order of magnitude more, and bounds the work done per tag. |
    /// | `max_nodes` | 4 000 000 | Bounds the memory of a tree independently of the byte count: a document of empty elements has a node for every four bytes. A 32 MiB indented document of real metadata holds about a million nodes. |
    pub const DEFAULT: Self = Self {
        max_input_bytes: 32 * 1024 * 1024,
        max_depth: UNDECLARED_MAX_DEPTH,
        max_name_len: UNDECLARED_MAX_NAME_LEN,
        max_attributes: 64,
        max_nodes: 4_000_000,
    };

    /// Limits that no text passes, for a scan of text that this crate's own serializer wrote,
    /// which is read here only to learn which namespaces it uses and must not be refused.
    pub(crate) const UNBOUNDED: Self = Self {
        max_input_bytes: usize::MAX,
        max_depth: usize::MAX,
        max_name_len: usize::MAX,
        max_attributes: usize::MAX,
        max_nodes: usize::MAX,
    };

    /// Returns the most bytes the text may hold.
    #[must_use]
    pub const fn max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }

    /// Returns the most elements that may be open at once, the root included.
    ///
    /// Scanning, [`Document::parse_within`](super::Document::parse_within) and the tree use no
    /// call stack, so this may be any value. A typed read recurses on the call stack and
    /// follows at most [`UNDECLARED_MAX_DEPTH`] open elements, so a document nested deeper
    /// parses under a higher value and is refused by [`Document::read`](super::Document::read)
    /// and [`Document::update`](super::Document::update).
    #[must_use]
    pub const fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Returns the most bytes in the name of an element or an attribute, a namespace prefix
    /// included.
    #[must_use]
    pub const fn max_name_len(&self) -> usize {
        self.max_name_len
    }

    /// Returns the most attributes one element may have, namespace declarations included.
    #[must_use]
    pub const fn max_attributes(&self) -> usize {
        self.max_attributes
    }

    /// Returns the most nodes the document may hold.
    ///
    /// An element, a run of text, a CDATA section, a comment, a processing instruction and the
    /// XML declaration are one node each. A run of text is the characters and references
    /// between two other nodes.
    ///
    /// A tree of that many nodes holds at most 80 bytes of node storage per node, so at most
    /// 320 000 000 bytes for [`Limits::DEFAULT`]. That is the size of the node type of the
    /// tree, which the crate's tests bound at 80 bytes on a 64-bit target. It leaves out the
    /// text the nodes own, which [`max_input_bytes`](Self::max_input_bytes) bounds, and the
    /// lists of children (8 bytes for each node that is a child) and the spare capacity of
    /// the growing lists, which each hold up to as much again as they use.
    #[must_use]
    pub const fn max_nodes(&self) -> usize {
        self.max_nodes
    }

    /// Returns the limits with [`max_input_bytes`](Self::max_input_bytes) set to `value`.
    #[must_use]
    pub const fn with_max_input_bytes(mut self, value: usize) -> Self {
        self.max_input_bytes = value;
        self
    }

    /// Returns the limits with [`max_depth`](Self::max_depth) set to `value`.
    ///
    /// A value above [`UNDECLARED_MAX_DEPTH`] raises the depth a document may be parsed to,
    /// not the depth a typed read follows, which stays at [`UNDECLARED_MAX_DEPTH`].
    #[must_use]
    pub const fn with_max_depth(mut self, value: usize) -> Self {
        self.max_depth = value;
        self
    }

    /// Returns the limits with [`max_name_len`](Self::max_name_len) set to `value`.
    #[must_use]
    pub const fn with_max_name_len(mut self, value: usize) -> Self {
        self.max_name_len = value;
        self
    }

    /// Returns the limits with [`max_attributes`](Self::max_attributes) set to `value`.
    #[must_use]
    pub const fn with_max_attributes(mut self, value: usize) -> Self {
        self.max_attributes = value;
        self
    }

    /// Returns the limits with [`max_nodes`](Self::max_nodes) set to `value`.
    #[must_use]
    pub const fn with_max_nodes(mut self, value: usize) -> Self {
        self.max_nodes = value;
        self
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
