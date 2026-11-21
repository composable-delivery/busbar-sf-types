//! [`UpdateError`], the reason a value was not written into a document.

use super::DocumentError;
use crate::traits::XmlError;
use thiserror::Error;

/// The reason a value was not written into a document.
///
/// The document is unchanged when an update returns it. No message holds text of the
/// document; the [`XmlError`] of [`Read`](Self::Read) is reachable through
/// [`source`](std::error::Error::source) and is the error of the reader, which the caller
/// treats as it treats the error of [`Document::read`](super::Document::read).
///
/// Returned by [`Document::update`](super::Document::update) and by
/// `dyn_component::update_component`.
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
    /// the type of the value and serializing it does not give the serialization of the value.
    #[error("the update did not produce a document that reads as the value")]
    NotApplied,
    /// No enabled component type has the type of the value, so the document cannot be read as
    /// it. Only `dyn_component::update_component` returns it.
    #[error("no metadata component type is named {type_name}")]
    UnknownType {
        /// The name of the type of the value.
        type_name: String,
    },
}
