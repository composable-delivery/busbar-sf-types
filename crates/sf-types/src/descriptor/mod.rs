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
//! [`catalog`] returns the [`Catalog`] of everything compiled in: the descriptors of the types
//! whose feature is enabled, every [`ModuleDescriptor`] and every [`FeatureDescriptor`] of the
//! crate's `[features]` table. All of it is `&'static` data built at compile time; nothing is
//! allocated or registered at run time.
//!
//! The descriptors state facts only. Grouping, reachability and any other analysis over them
//! belongs to the software that reads them.

mod catalog;
mod described;
mod feature_descriptor;
mod field_descriptor;
mod module_descriptor;
mod type_descriptor;
mod type_ref;
mod undeclared;
#[cfg(feature = "api-versions")]
mod versions;

pub use catalog::{catalog, Catalog};
pub use described::Described;
pub use feature_descriptor::FeatureDescriptor;
pub use field_descriptor::{FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind};
pub use module_descriptor::ModuleDescriptor;
pub use type_descriptor::{TypeDescriptor, TypeKind};
pub use type_ref::TypeRef;
#[cfg(feature = "dyn-component")]
pub(crate) use undeclared::{at::Reported, undeclared, Undeclared};
pub use undeclared::{
    nil_required_elements, undeclared_elements, undeclared_values, NilRequiredElement,
    UndeclaredElement, UndeclaredValue, UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN,
    UNDECLARED_MAX_REPORTED,
};
#[cfg(feature = "api-versions")]
pub use versions::*;
