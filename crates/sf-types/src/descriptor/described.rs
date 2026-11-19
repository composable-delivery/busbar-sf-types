//! The trait that links a generated Rust type to its [`TypeDescriptor`].

use super::TypeDescriptor;

/// A generated type that carries its [`TypeDescriptor`] as an associated constant.
///
/// Every struct and enum this crate generates implements `Described`: metadata components,
/// nested value types, enums, Tooling records and settings types alike. The descriptor is a
/// reference to a `static`, so it is available in `const` context and costs nothing at run
/// time.
///
/// To go the other way, from a Salesforce name to a descriptor, use
/// [`Catalog::types_named`](super::Catalog::types_named).
pub trait Described {
    /// The description of this type.
    const DESCRIPTOR: &'static TypeDescriptor;
}
