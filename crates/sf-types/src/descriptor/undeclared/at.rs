//! What a document is checked as when the `api-versions` feature is off: the declarations of
//! the types, with no API version.

use super::{UndeclaredElement, UndeclaredValue};
use crate::descriptor::{FieldDescriptor, TypeDescriptor};
use std::fmt;

/// The declarations of the types: every type, field and declared value is held.
#[derive(Clone, Copy)]
pub(crate) struct At;

/// What is reported of an undeclared element or value beyond where it is: nothing.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Reported;

impl At {
    /// The declarations of the types.
    pub(super) const fn latest() -> Self {
        Self
    }

    /// Accepts the type.
    pub(super) fn holds_type(self, _held: &TypeDescriptor) -> Result<(), Reported> {
        Ok(())
    }

    /// Accepts the field.
    pub(super) fn holds_field(
        self,
        _owner: &TypeDescriptor,
        _field: &FieldDescriptor,
    ) -> Result<(), Reported> {
        Ok(())
    }

    /// Accepts the declared value.
    pub(super) fn holds_value(self, _owner: &TypeDescriptor, _value: &str) -> Result<(), Reported> {
        Ok(())
    }

    /// What is reported of an element that nothing declares.
    pub(super) fn undeclared(self) -> Reported {
        Reported
    }

    /// What is reported of a child that is not a field of its parent's type.
    pub(super) fn unknown_field(self, _owner: &TypeDescriptor, _name: &str) -> Reported {
        Reported
    }

    /// What is reported of text that is not a declared value of its enum.
    pub(super) fn unknown_value(self, _owner: &TypeDescriptor, _text: &str) -> Reported {
        Reported
    }
}

#[cfg(feature = "dyn-component")]
impl Reported {
    /// Writes nothing: no version was checked.
    pub(crate) fn write_version(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }

    /// Writes nothing: no versions are known.
    pub(crate) fn write_declared_in(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl fmt::Debug for UndeclaredElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UndeclaredElement")
            .field("path", &self.path)
            .finish()
    }
}

impl fmt::Debug for UndeclaredValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UndeclaredValue")
            .field("path", &self.path)
            .field("enum_type", &self.enum_type().rust_name())
            .finish_non_exhaustive()
    }
}
