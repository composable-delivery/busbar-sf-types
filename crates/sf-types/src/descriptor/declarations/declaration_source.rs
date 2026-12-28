//! [`DeclarationSource`] and [`OmissionBasis`].

use super::{DeclarationInput, DeclarationInputKind};
use serde::Serialize;

/// What an entry of the omissions file states it rests on.
///
/// The file is `sf-typegen/schema/omissions.toml` of the generator's repository. Each of its
/// entries states an `evidence`, or, for a correction of an element that no metadata document
/// holds, a `reference` in its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum OmissionBasis {
    /// The entry states `evidence = "retrieve"`: a document of the retrieved fixtures of the
    /// generator's repository holds what the entry declares. A test of the generator finds
    /// the document.
    Retrieve,
    /// The entry states this `https` URL as its `evidence`.
    EvidenceUrl(&'static str),
    /// The entry is a correction that states this `https` URL as its `reference`, and no
    /// `evidence`.
    ReferenceUrl(&'static str),
}

/// The input that declared a type, a field or an enum value, or that revised a field.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{DeclarationInputKind, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let source = ApexClass::DESCRIPTOR
///     .declared_by()
///     .expect("the crate generates ApexClass");
/// assert_eq!(source.input().kind(), DeclarationInputKind::Package);
/// assert_eq!(source.input().name(), "@salesforce/types");
/// assert_eq!(source.omission_basis(), None);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DeclarationSource {
    input: &'static DeclarationInput,
    omission_basis: Option<OmissionBasis>,
}

impl DeclarationSource {
    /// The source that is `input`, resting on `omission_basis` when it is an entry of the
    /// omissions.
    ///
    /// # Panics
    ///
    /// Panics when `omission_basis` is `Some` for an input that is not the omissions, or
    /// `None` for the omissions. For a source built in a `static`, that is a compile error.
    pub(crate) const fn new(
        input: &'static DeclarationInput,
        omission_basis: Option<OmissionBasis>,
    ) -> Self {
        assert!(
            matches!(input.kind(), DeclarationInputKind::Omissions) == omission_basis.is_some(),
            "an entry of the omissions, and no other source, states what it rests on"
        );
        Self {
            input,
            omission_basis,
        }
    }

    /// Returns the input, one of the [`declaration_inputs`](super::declaration_inputs).
    #[must_use]
    pub const fn input(&self) -> &'static DeclarationInput {
        self.input
    }

    /// Returns what the entry rests on, when the [`input`](Self::input) is the
    /// [`Omissions`](DeclarationInputKind::Omissions); `None` for every other input.
    #[must_use]
    pub const fn omission_basis(&self) -> Option<OmissionBasis> {
        self.omission_basis
    }
}
