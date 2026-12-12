//! [`Options`]: the elements a canonical form leaves out and the fields it substitutes.

use crate::descriptor::{FieldTarget, Multiplicity, ScalarKind, TypeDescriptor};
use std::fmt;
use std::sync::Arc;

/// A normaliser of the text of a string field, such as one that writes a formula or a query
/// in a form of its own.
///
/// The canonical form holds [`tag`](Self::tag) beside each value
/// [`normalize`](Self::normalize) returns, so a change of the normaliser changes every digest
/// it was part of instead of making two forms look alike.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::canonical::Normalizer;
///
/// struct Lowercase;
///
/// impl Normalizer for Lowercase {
///     fn tag(&self) -> &str {
///         "lowercase-v1"
///     }
///
///     fn normalize(&self, text: &str) -> Option<String> {
///         Some(text.to_lowercase())
///     }
/// }
///
/// assert_eq!(Lowercase.normalize("Name").as_deref(), Some("name"));
/// ```
pub trait Normalizer: Send + Sync {
    /// Returns the name and version of the normaliser, such as `soql-v3`. Change it whenever
    /// a text's normal form changes.
    fn tag(&self) -> &str;

    /// Returns the normal form of `text`, or `None` when the normaliser cannot read it, which
    /// makes the document's canonical form an [`Error`](super::Error).
    fn normalize(&self, text: &str) -> Option<String>;
}

/// The options of a canonical form: the elements it leaves out and the string fields whose
/// text a [`Normalizer`] substitutes.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "automation")] {
/// use busbar_sf_types::canonical::Options;
/// use busbar_sf_types::descriptor::Described;
/// use busbar_sf_types::metadata::automation::Workflow;
///
/// let options = Options::new().leave_out(Workflow::DESCRIPTOR, "alerts")?;
/// assert!(Options::new().leave_out(Workflow::DESCRIPTOR, "noSuchField").is_err());
/// # }
/// # Ok::<(), busbar_sf_types::canonical::OptionsError>(())
/// ```
#[derive(Clone, Default)]
pub struct Options {
    pub(super) left_out: Vec<(&'static TypeDescriptor, &'static str)>,
    pub(super) substitutions: Vec<Substitution>,
}

#[derive(Clone)]
pub(super) struct Substitution {
    pub(super) owner: &'static TypeDescriptor,
    pub(super) field: &'static str,
    pub(super) normalizer: Arc<dyn Normalizer>,
}

impl fmt::Debug for Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named = |owner: &TypeDescriptor, field: &str| format!("{}.{field}", owner.rust_name());
        f.debug_struct("Options")
            .field(
                "left_out",
                &self
                    .left_out
                    .iter()
                    .map(|(owner, field)| named(owner, field))
                    .collect::<Vec<_>>(),
            )
            .field(
                "substitutions",
                &self
                    .substitutions
                    .iter()
                    .map(|s| (named(s.owner, s.field), s.normalizer.tag().to_owned()))
                    .collect::<Vec<_>>(),
            )
            .finish()
    }
}

/// The error of an option that names no field it can apply to.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OptionsError {
    /// The type has no element of the name.
    #[error("{owner} has no element {field}")]
    NoField {
        /// The type's Rust name.
        owner: String,
        /// The wire name given.
        field: String,
    },
    /// The field does not hold text.
    #[error("{owner}.{field} does not hold text")]
    NotText {
        /// The type's Rust name.
        owner: String,
        /// The wire name given.
        field: String,
    },
    /// The field is already left out or substituted.
    #[error("{owner}.{field} is already given an option")]
    Twice {
        /// The type's Rust name.
        owner: String,
        /// The wire name given.
        field: String,
    },
}

/// Whether `a` and `b` are one generated type.
pub(super) fn same_type(a: &TypeDescriptor, b: &TypeDescriptor) -> bool {
    a.module() == b.module() && a.rust_name() == b.rust_name()
}

impl Options {
    /// Returns options that leave nothing out and substitute nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Leaves out every element `wire_name` of a `owner`, such as the child components a
    /// parent document holds, so that the parent's form does not hold them.
    ///
    /// The canonical form states the elements it leaves out, so a form that leaves an element
    /// out is never equal to one that does not.
    ///
    /// # Errors
    ///
    /// Returns [`OptionsError`] when `owner` has no element `wire_name`, or when the field
    /// already has an option.
    pub fn leave_out(
        mut self,
        owner: &'static TypeDescriptor,
        wire_name: &str,
    ) -> Result<Self, OptionsError> {
        let field = self.free_field(owner, wire_name)?;
        self.left_out.push((owner, field));
        Ok(self)
    }

    /// Gives the text of each element `wire_name` of a `owner` to `normalizer` and holds the
    /// value it returns, with its tag, in place of the text.
    ///
    /// # Errors
    ///
    /// Returns [`OptionsError`] when `owner` has no element `wire_name`, when that field does
    /// not hold text, or when the field already has an option.
    pub fn substitute(
        mut self,
        owner: &'static TypeDescriptor,
        wire_name: &str,
        normalizer: impl Normalizer + 'static,
    ) -> Result<Self, OptionsError> {
        let field = self.free_field(owner, wire_name)?;
        let descriptor = owner.field(field).filter(|descriptor| {
            descriptor.target() == FieldTarget::Scalar(ScalarKind::String)
                && descriptor.multiplicity() != Multiplicity::Map
        });
        if descriptor.is_none() {
            return Err(OptionsError::NotText {
                owner: owner.rust_name().into(),
                field: wire_name.into(),
            });
        }
        self.substitutions.push(Substitution {
            owner,
            field,
            normalizer: Arc::new(normalizer),
        });
        Ok(self)
    }

    fn free_field(
        &self,
        owner: &'static TypeDescriptor,
        wire_name: &str,
    ) -> Result<&'static str, OptionsError> {
        let named = || (owner.rust_name().to_owned(), wire_name.to_owned());
        let field = owner
            .field(wire_name)
            .filter(|field| !field.is_attribute())
            .ok_or_else(|| {
                let (owner, field) = named();
                OptionsError::NoField { owner, field }
            })?
            .wire_name();
        let given = self
            .left_out
            .iter()
            .map(|(o, f)| (*o, *f))
            .chain(self.substitutions.iter().map(|s| (s.owner, s.field)))
            .any(|(o, f)| same_type(o, owner) && f == field);
        if given {
            let (owner, field) = named();
            return Err(OptionsError::Twice { owner, field });
        }
        Ok(field)
    }

    pub(super) fn leaves_out(&self, owner: &TypeDescriptor, field: &str) -> bool {
        self.left_out
            .iter()
            .any(|(o, f)| same_type(o, owner) && *f == field)
    }

    pub(super) fn normalizer(
        &self,
        owner: &TypeDescriptor,
        field: &str,
    ) -> Option<&dyn Normalizer> {
        self.substitutions
            .iter()
            .find(|s| same_type(s.owner, owner) && s.field == field)
            .map(|s| s.normalizer.as_ref())
    }
}
