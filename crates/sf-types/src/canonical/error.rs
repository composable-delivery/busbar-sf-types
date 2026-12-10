//! [`Error`], every [`Problem`] of a document that has no canonical form.

use std::fmt;

/// The error of a document that has no canonical form against its type: every [`Problem`]
/// found, each with its path.
///
/// A problem names where it is and what is wrong, never a value of the document.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Error {
    pub(super) problems: Vec<Problem>,
}

impl Error {
    /// Returns every problem, in the order the walk finds them: for each element, its
    /// attributes, then its fields by wire name.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.problems.as_slice() {
            [one] => write!(f, "the document has no canonical form: {one}"),
            [first, rest @ ..] => write!(
                f,
                "the document has no canonical form: {first}, and {} more",
                rest.len()
            ),
            [] => f.write_str("the document has no canonical form"),
        }
    }
}

impl std::error::Error for Error {}

/// One thing wrong with a document read against its type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Problem {
    pub(super) path: String,
    pub(super) kind: ProblemKind,
}

impl Problem {
    /// Returns the path of the element the problem is at: the type's name, then the wire name
    /// of each element, with the index of an item of a list, such as `Workflow/alerts[1]`.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns what is wrong.
    #[must_use]
    pub const fn kind(&self) -> &ProblemKind {
        &self.kind
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.kind)
    }
}

/// What is wrong at the path of a [`Problem`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum ProblemKind {
    /// The type is not named: a canonical form names the type it was read as.
    #[error("the type has no Salesforce name")]
    UnnamedType,
    /// The local name of the root element is not the name of the type.
    #[error("the root element is not named for the type")]
    RootName,
    /// An element the type does not declare.
    #[error("the type declares no element {name}")]
    UndeclaredElement {
        /// The element's name as written.
        name: String,
    },
    /// An attribute the type does not declare.
    #[error("the type declares no attribute {name}")]
    UndeclaredAttribute {
        /// The attribute's name as written.
        name: String,
    },
    /// An element in a namespace other than the root element's.
    #[error("the element is not in the namespace of the root element")]
    ForeignNamespace,
    /// A prefix that no namespace declaration in scope binds.
    #[error("the prefix {prefix} is not bound to a namespace")]
    UnboundPrefix {
        /// The prefix.
        prefix: String,
    },
    /// An attribute the tag cannot be read for, such as one written twice.
    #[error("an attribute of the tag cannot be read")]
    MalformedAttribute,
    /// Text that cannot be decoded, such as an unknown entity.
    #[error("the text cannot be decoded")]
    MalformedText,
    /// An element of a field that holds one value, written more than once.
    #[error("the element of a field of one value is written more than once")]
    Repeated,
    /// Text that is not white space beside the child elements of a type with fields.
    #[error("text beside the elements of a type with fields")]
    MixedContent,
    /// A child element inside a field that holds a scalar.
    #[error("an element inside a field that holds a scalar")]
    ElementInScalar,
    /// A value that is not valid for the field's type.
    #[error("the value is not a valid {expected}")]
    InvalidValue {
        /// The type the value should be, such as `xsd:int` or the name of an enum.
        expected: String,
    },
    /// An `xsi:type` that names no type of the catalog that is the declared type or extends it.
    #[error("xsi:type names no type that is or extends the declared type")]
    UnknownXsiType,
    /// An `xsi:nil` element with content.
    #[error("an element with xsi:nil true has content")]
    NilWithContent,
    /// A field of a kind the canonical form does not read: a map or untyped JSON.
    #[error("the field is a map or untyped, which the canonical form does not read")]
    UnsupportedField,
    /// An item of a set without one of the set's keys.
    #[error("an item of a set has no {key}")]
    MissingKey {
        /// The key's wire name.
        key: String,
    },
    /// Two items of a set with the same keys.
    #[error("two items of the set have the same keys")]
    DuplicateKey,
    /// A substitution's normaliser refused the text.
    #[error("the normaliser {tag} refused the text")]
    NormalizerRefused {
        /// The normaliser's tag.
        tag: String,
    },
    /// A field that does not hold a named type with fields, so its elements are not
    /// components.
    #[error("the field does not hold a named type with fields")]
    NotComponents,
    /// The elements are nested deeper than
    /// [`UNDECLARED_MAX_DEPTH`](crate::descriptor::UNDECLARED_MAX_DEPTH).
    #[error("the elements are nested too deep")]
    TooDeep,
}
