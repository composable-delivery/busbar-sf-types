//! [`DeclaredRecord`]: what the declarations say about an object that also has a declared type.

use std::collections::BTreeMap;

use super::Equality;

/// The declared type of an object of `ListedSObject::declared_type`, as both generators read
/// it: where the one struct lives and which of its field types the declaration decides.
///
/// The declarations generator writes the struct from the describe with these field types,
/// and the sObject generator writes `New<Object>` with the same ones, so the two agree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeclaredRecord {
    /// The object's API name, such as `PackageInstallRequest`.
    pub(crate) api_name: String,
    /// The declared module, such as `packaging::packages`.
    pub(crate) module: String,
    /// The declared Rust name, such as `PackageInstallRequest`.
    pub(crate) rust_name: String,
    /// The declared feature, such as `packaging`.
    pub(crate) feature: String,
    /// The Rust type, inside its `Option` and by a `crate::` path, of each describe field whose
    /// type the declaration decides: a `complexvalue` field (the declared type) and a
    /// restricted picklist whose declared enum lists the describe's values (that enum).
    pub(crate) field_types: BTreeMap<String, String>,
    /// The comparison traits of each type of [`field_types`](Self::field_types), by field.
    pub(crate) field_equalities: BTreeMap<String, Equality>,
    /// The declaration's members that the describe does not have, such as `attributes`, in
    /// declaration order; kept on the struct as declared.
    pub(crate) extra_members: Vec<ExtraMember>,
}

/// A declared member the describe does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExtraMember {
    /// The Rust field's identifier, such as `attributes`.
    pub(crate) ident: String,
    /// The wire name.
    pub(crate) wire_name: String,
    /// The Rust type as declared, `Option` included when the member is optional.
    pub(crate) rust_type: String,
    /// Whether the member is optional.
    pub(crate) optional: bool,
    /// The comparison traits of the member's type.
    pub(crate) equality: Equality,
}
