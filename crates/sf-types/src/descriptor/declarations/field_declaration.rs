//! [`FieldDeclaration`], [`Revision`] and [`Change`].

use super::DeclarationSource;
use serde::Serialize;

/// What a revision changed of a field that another input declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Change {
    /// A field declared as a `number` was given its XML Schema kind: `int`, `long` or
    /// `double`.
    NumericKind,
    /// A field declared as one value was made a list.
    List,
    /// The field's type, its presence and whether it is a list were replaced together.
    Corrected,
    /// A field declared `any` was made an `XsiValue`.
    XsiValue,
    /// A field declared a `string` was given the kind of its text: the name of an object, the
    /// path of a field or a formula.
    /// [`FieldDescriptor::text_kind`](crate::descriptor::FieldDescriptor::text_kind) states
    /// which.
    TextKind,
}

/// One change an input made to a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Revision {
    by: DeclarationSource,
    change: Change,
}

impl Revision {
    /// The change `change`, made by `by`.
    pub(crate) const fn new(by: DeclarationSource, change: Change) -> Self {
        Self { by, change }
    }

    /// Returns the input that made the change.
    #[must_use]
    pub const fn by(&self) -> DeclarationSource {
        self.by
    }

    /// Returns what the input changed.
    #[must_use]
    pub const fn change(&self) -> Change {
        self.change
    }
}

/// The input that declared a field, and the revisions other inputs made to it.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "objects")] {
/// use busbar_sf_types::descriptor::{Change, DeclarationInputKind, Described};
/// use busbar_sf_types::metadata::objects::CustomField;
///
/// // A package declares `length` as a number; the WSDL additions give it its kind.
/// let length = CustomField::DESCRIPTOR
///     .field_declaration("length")
///     .expect("CustomField has the field");
/// assert_eq!(length.declared_by().input().kind(), DeclarationInputKind::Package);
/// let [revision] = length.revised_by() else {
///     panic!("one revision was expected, got {:?}", length.revised_by());
/// };
/// assert_eq!(revision.change(), Change::NumericKind);
/// assert_eq!(revision.by().input().kind(), DeclarationInputKind::WsdlAdditions);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FieldDeclaration {
    declared_by: DeclarationSource,
    revised_by: &'static [Revision],
}

impl FieldDeclaration {
    /// The field declared by `declared_by` and then revised by each of `revised_by`.
    pub(crate) const fn new(
        declared_by: DeclarationSource,
        revised_by: &'static [Revision],
    ) -> Self {
        Self {
            declared_by,
            revised_by,
        }
    }

    /// Returns the input that declared the field. For a field merged in from a base, it is
    /// the input that declared the field of the base.
    #[must_use]
    pub const fn declared_by(&self) -> DeclarationSource {
        self.declared_by
    }

    /// Returns the revisions of the field, in the order the generator applies them; empty for
    /// a field that is as its input declared it.
    #[must_use]
    pub const fn revised_by(&self) -> &'static [Revision] {
        self.revised_by
    }
}
