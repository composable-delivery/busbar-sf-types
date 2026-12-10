//! The trait that links a generated Rust type to its [`TypeDescriptor`].

use super::TypeDescriptor;

/// A generated type that carries its [`TypeDescriptor`] as an associated constant.
///
/// Every struct and enum generated from [the declarations](crate#terms) implements
/// `Described`: metadata components, nested value types, enums, Tooling records and settings
/// types alike. The exceptions are the companions that come with a record of
/// [`sobjects`](crate::sobjects) in `packaging::packages`: the `<Object>WithoutSecrets`
/// struct and the picklist value enums such as `PackageInstallRequestStatusValue`. The
/// records of `sobjects` have an [`SObjectDescriptor`](crate::sobjects::SObjectDescriptor)
/// through [`Record`](crate::sobjects::Record) instead, and implement `Described` only when
/// they are also a type of the declarations. The descriptor is a reference to a `static`, so
/// it is available in `const` context and costs nothing at run time.
///
/// To go the other way, from a Salesforce name to a descriptor, use
/// [`Catalog::types_named`](super::Catalog::types_named).
pub trait Described {
    /// The description of this type.
    const DESCRIPTOR: &'static TypeDescriptor;
}
