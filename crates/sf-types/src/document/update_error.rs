//! [`UpdateError`], the reason a value was not written into a document.

use super::DocumentError;
use crate::traits::XmlError;
use thiserror::Error;

/// The reason a value was not written into a document.
///
/// The document is unchanged when an update returns it.
///
/// The message of every variant, as [`Display`](std::fmt::Display) writes it, is fixed text,
/// and the only value in one is the root element name of a type
/// ([`RootMismatch`](Self::RootMismatch)); none holds text of the document. The
/// [`source`](std::error::Error::source) of a variant is not free of document text:
///
/// | Variant | Its source |
/// |---|---|
/// | [`Read`](Self::Read) | The [`XmlError`] of the reader, which may quote a value of the document, as the error of [`Document::read`](super::Document::read) may. |
/// | [`Serialize`](Self::Serialize) | The [`XmlError`] of the serializer, which may quote a value of the document as the type reads it, or of the value written. |
/// | [`Serialized`](Self::Serialized), [`ExceedsLimits`](Self::ExceedsLimits) | A [`DocumentError`], which holds no text. |
/// | [`RootMismatch`](Self::RootMismatch), [`NotApplied`](Self::NotApplied), [`Namespace`](Self::Namespace) | None. |
///
/// [`NotApplied`](Self::NotApplied) holds the names of elements of the serialized value, which
/// are schema names and not text of the document.
///
/// A caller that logs an error therefore prints its message and does not print the chain of
/// its sources.
///
/// Returned by [`Document::update`](super::Document::update), and wrapped by
/// `dyn_component::UpdateComponentError` in the error of `dyn_component::update_component`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum UpdateError {
    /// The document does not read as the type of the value.
    #[error("the document does not read as the type of the value")]
    Read(#[source] XmlError),
    /// The value, or the document as the type reads it, does not serialize.
    #[error("the value does not serialize")]
    Serialize(#[source] XmlError),
    /// The local name of the root element of the document is not the type's.
    #[error("the root element of the document is not named {expected}")]
    RootMismatch {
        /// The name the root element of a document of the type has.
        expected: String,
    },
    /// The serialized value is not a document this crate reads, for instance because it is
    /// nested deeper than [`Limits::DEFAULT`](super::Limits::DEFAULT) allows.
    #[error("the serialized value is not a document this crate reads")]
    Serialized(#[source] DocumentError),
    /// The merge did not produce a document that reads as the value: reading the result as
    /// the type of the value and serializing it does not give the serialization of the value,
    /// or the result lost content of the document that the merge did not remove.
    #[error("the update did not produce a document that reads as the value")]
    NotApplied {
        /// The local names of the elements from the root to the first element, in document
        /// order, at which the read-back of the result differs from the serialized value: the
        /// names of the serialized value, so schema names and no text of the document. At
        /// most [`UpdateError::PATH_LIMIT`] names; empty when the result could not be read
        /// back, or when the difference is not in the read-back.
        path: Vec<String>,
    },
    /// The result is not within the [`Limits`](super::Limits) the document was parsed under.
    /// The error names the limit that the result passes.
    #[error("the updated document is not within the limits it was parsed under")]
    ExceedsLimits(#[source] DocumentError),
    /// A prefix the update writes is bound to another namespace in the document, on the path
    /// from the root element to the element where it is written, so writing it would change
    /// the namespace it stands for.
    #[error("the update needs a namespace binding that the document does not allow")]
    Namespace,
}

impl UpdateError {
    /// The most names [`NotApplied`](Self::NotApplied) holds in its path.
    pub const PATH_LIMIT: usize = 32;
}
