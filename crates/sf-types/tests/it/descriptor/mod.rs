//! `busbar_sf_types::descriptor`: the catalog of every compiled-in type, and the descriptor
//! each generated type carries.
//!
//! `catalog` reads [`catalog()`]; `described` checks the descriptors of named generated types;
//! `built` builds a descriptor outside the crate.

use busbar_sf_types::descriptor::{catalog, TypeDescriptor};

mod built;
mod catalog;
mod described;

/// The descriptors `descriptor` reaches through its bases with no base of their own: the
/// roots of its base chains, itself when it has no base.
pub fn base_roots(descriptor: &'static TypeDescriptor) -> Vec<&'static TypeDescriptor> {
    if descriptor.bases().is_empty() {
        return vec![descriptor];
    }
    descriptor
        .bases()
        .iter()
        .flat_map(|base| base_roots(base.get()))
        .collect()
}

/// `module::Name` of a descriptor, the way a `TypeRef` prints it.
pub fn path_of(descriptor: &TypeDescriptor) -> String {
    format!("{}::{}", descriptor.module(), descriptor.rust_name())
}

/// The one compiled-in type whose Salesforce name is `name`.
pub fn named(name: &str) -> &'static TypeDescriptor {
    let found: Vec<&'static TypeDescriptor> = catalog().types_named(name).collect();
    match found.as_slice() {
        [one] => one,
        other => panic!("{} compiled-in types are named {name}", other.len()),
    }
}
