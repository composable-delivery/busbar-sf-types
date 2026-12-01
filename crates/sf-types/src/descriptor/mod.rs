//! Static descriptions of the generated types: their names, kinds, modules, features and fields.
//!
//! Every type this crate generates implements [`Described`], whose
//! [`DESCRIPTOR`](Described::DESCRIPTOR) is a [`TypeDescriptor`]: the type's Rust name, its
//! Salesforce name, its [`TypeKind`], the module and Cargo feature that hold it, its direct
//! bases, and one [`FieldDescriptor`] per field. A field's [`FieldTarget`] is either another
//! type's descriptor (through a [`TypeRef`]) or a [`ScalarKind`], so the containment graph
//! between types follows from the field descriptors, and a value can be walked by wire name
//! without knowing its Rust type.
//!
//! The types are those of the latest API version. A type, a field or a value of an enum that
//! an org is known not to declare at one of the earlier
//! [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) states a [`VersionRange`]: the
//! supported [`ApiVersion`]s at which the org is not known to lack it. The history of every
//! other type, field and value is not known, and its descriptor states `None`. A descriptor
//! also lists, as [`MemberVersions`], the fields and values that an org declared only at
//! earlier versions, which the types do not hold. [`undeclared_elements`] and
//! [`undeclared_values`] check a document as the version its package states.
//!
//! [`catalog`] returns the [`Catalog`] of everything compiled in: the descriptors of the types
//! whose feature is enabled, every [`ModuleDescriptor`] and every [`FeatureDescriptor`] of the
//! crate's `[features]` table. All of it is `&'static` data built at compile time; nothing is
//! allocated or registered at run time.
//!
//! The descriptors state facts only. Grouping, reachability and any other analysis over them
//! belongs to the software that reads them.

mod api_version;
mod catalog;
mod described;
mod feature_descriptor;
mod field_descriptor;
mod member_versions;
mod module_descriptor;
mod type_descriptor;
mod type_ref;
mod undeclared;
mod version_range;

#[cfg(feature = "dyn-component")]
pub(crate) use api_version::check_supported;
pub use api_version::{ApiVersion, ParseApiVersionError, UnsupportedApiVersionError};
pub use catalog::{catalog, Catalog};
pub use described::Described;
pub use feature_descriptor::FeatureDescriptor;
pub use field_descriptor::{FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind};
pub use member_versions::MemberVersions;
pub use module_descriptor::ModuleDescriptor;
pub use type_descriptor::{TypeDescriptor, TypeKind};
pub use type_ref::TypeRef;
#[cfg(feature = "dyn-component")]
pub(crate) use undeclared::undeclared;
pub use undeclared::{
    undeclared_elements, undeclared_values, UndeclaredElement, UndeclaredValue,
    UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN, UNDECLARED_MAX_REPORTED,
};
pub use version_range::VersionRange;
