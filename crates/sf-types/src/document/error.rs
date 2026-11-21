//! [`DocumentError`], the reason a document's text was refused.

use crate::traits::XmlError;
use thiserror::Error;

/// The reason the text of a document was refused.
///
/// A variant that reports a limit holds the limit, and one that reports a position holds the
/// byte offset. No variant holds text of the document, so the error can be logged when the
/// document is not trusted.
///
/// Returned by [`Document::parse`](super::Document::parse) and
/// [`Document::parse_within`](super::Document::parse_within).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
#[non_exhaustive]
pub enum DocumentError {
    /// The text is longer than [`Limits::max_input_bytes`](super::Limits::max_input_bytes).
    #[error("the document is longer than {limit} bytes")]
    InputTooLarge {
        /// The limit that was passed.
        limit: usize,
    },
    /// More elements are open at once than [`Limits::max_depth`](super::Limits::max_depth).
    #[error("the document is nested deeper than {limit} elements")]
    TooDeep {
        /// The limit that was passed.
        limit: usize,
    },
    /// An element or attribute name is longer than
    /// [`Limits::max_name_len`](super::Limits::max_name_len).
    #[error("an element or attribute name is longer than {limit} bytes")]
    NameTooLong {
        /// The limit that was passed.
        limit: usize,
    },
    /// An element has more attributes than
    /// [`Limits::max_attributes`](super::Limits::max_attributes).
    #[error("an element has more than {limit} attributes")]
    TooManyAttributes {
        /// The limit that was passed.
        limit: usize,
    },
    /// The document has more nodes than [`Limits::max_nodes`](super::Limits::max_nodes).
    #[error("the document has more than {limit} nodes")]
    TooManyNodes {
        /// The limit that was passed.
        limit: usize,
    },
    /// The text is not well-formed XML.
    #[error("the document is not well formed at byte {offset}")]
    NotWellFormed {
        /// The byte offset in the text at which the fault was found.
        offset: usize,
    },
    /// The text has a document type declaration (`<!DOCTYPE`), which this crate does not read.
    #[error("the document has a document type declaration, which is not read")]
    DocumentTypeDeclaration,
    /// The text has no root element.
    #[error("the document has no root element")]
    NoRoot,
    /// The text has content after the root element other than whitespace, comments and
    /// processing instructions.
    #[error("the document has content after the root element")]
    TrailingContent,
}

impl From<DocumentError> for XmlError {
    fn from(error: DocumentError) -> Self {
        XmlError::Deserialize(error.to_string())
    }
}
