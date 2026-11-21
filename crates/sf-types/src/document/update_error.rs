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
/// | [`Serialized`](Self::Serialized) | A [`DocumentError`], which holds no text. |
/// | [`RootMismatch`](Self::RootMismatch), [`NotApplied`](Self::NotApplied) | None. |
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
    /// the type of the value and serializing it does not give the serialization of the value.
    #[error("the update did not produce a document that reads as the value")]
    NotApplied,
}
