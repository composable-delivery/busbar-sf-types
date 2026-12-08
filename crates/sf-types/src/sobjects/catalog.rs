//! [`SObjectCatalog`], [`catalog`] and [`SnapshotSource`].

use serde::Serialize;

use super::{SObjectApi, SObjectDescriptor};
use crate::record_id::KeyPrefix;

/// The descriptors of the sObjects compiled in, and the describe they were generated from.
///
/// It is a sibling of the metadata [`Catalog`](crate::descriptor::Catalog): an sObject such as
/// `PermissionSet` is a record, while the metadata type of the same name is a deployable file,
/// so the two are never listed together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SObjectCatalog {
    pub(crate) objects: &'static [&'static SObjectDescriptor],
    pub(crate) source: &'static SnapshotSource,
}

/// Returns the [`SObjectCatalog`] of the objects whose feature is enabled.
///
/// # Examples
///
/// ```
/// let catalog = busbar_sf_types::sobjects::catalog();
/// assert_eq!(catalog.source().api_version, "68.0");
/// for object in catalog.objects() {
///     println!("{} ({})", object.api_name, object.feature);
/// }
/// ```
#[must_use]
pub fn catalog() -> SObjectCatalog {
    super::object_table::CATALOG
}

impl SObjectCatalog {
    /// Returns the descriptor of every object compiled in, ordered by API, then API name.
    #[must_use]
    pub const fn objects(&self) -> &'static [&'static SObjectDescriptor] {
        self.objects
    }

    /// Returns what the descriptors were generated from.
    #[must_use]
    pub const fn source(&self) -> &'static SnapshotSource {
        self.source
    }

    /// Returns the object of `api` whose API name is `api_name`, compared exactly, or `None`
    /// when no such object is compiled in.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::sobjects::{catalog, SObjectApi};
    ///
    /// let object = catalog().object(SObjectApi::Rest, "PermissionSetAssignment");
    /// # #[cfg(feature = "sobject-permission-set-assignment")]
    /// assert_eq!(object.map(|object| object.feature), Some("sobject-permission-set-assignment"));
    /// # #[cfg(not(feature = "sobject-permission-set-assignment"))]
    /// assert!(object.is_none());
    /// ```
    #[must_use]
    pub fn object(&self, api: SObjectApi, api_name: &str) -> Option<&'static SObjectDescriptor> {
        self.objects
            .iter()
            .copied()
            .find(|object| object.api == api && object.api_name == api_name)
    }

    /// Returns the objects compiled in whose records' IDs start with `key_prefix`.
    ///
    /// This is how the target of a polymorphic reference is found from its value. It is a
    /// slice because a REST object and a Tooling object can share a prefix; the list is
    /// empty when no object compiled in has it.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::record_id::RecordId;
    /// use busbar_sf_types::sobjects::catalog;
    ///
    /// let id: RecordId = "0Pa000000000001".parse()?;
    /// let objects = catalog().objects_with_key_prefix(id.key_prefix());
    /// # #[cfg(feature = "sobject-permission-set-assignment")]
    /// assert!(objects.iter().any(|object| object.api_name == "PermissionSetAssignment"));
    /// # #[cfg(not(feature = "sobject-permission-set-assignment"))]
    /// assert!(objects.is_empty());
    /// # Ok::<(), busbar_sf_types::record_id::ParseRecordIdError>(())
    /// ```
    #[must_use]
    pub fn objects_with_key_prefix(
        &self,
        key_prefix: KeyPrefix,
    ) -> Vec<&'static SObjectDescriptor> {
        self.objects
            .iter()
            .copied()
            .filter(|object| object.key_prefix == Some(key_prefix))
            .collect()
    }
}

/// What the sObject descriptors were generated from.
///
/// The input is the filtered describe of the listed objects, committed in `sf-typegen`'s
/// `describe/` directory, so the same input always generates the same crate.
///
/// Every fact a descriptor holds is **as described in this snapshot**: one org's describe,
/// run by one user at one API version. The capability facts (`createable`, `updateable`,
/// `deletable` and the rest, on objects and fields) reflect that user's permissions as well
/// as the platform's, so none is a guarantee that an operation is allowed or refused. A
/// `New<Object>` type therefore holds the fields createable in the snapshot; a field the
/// snapshot's user could not create is absent from it and present, as an `Option`, on the
/// record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct SnapshotSource {
    /// The API version of every describe, such as `68.0`.
    pub api_version: &'static str,
    /// The SHA-256 of the committed describe files, in lower-case hex, over their paths and
    /// contents in path order.
    pub input_sha256: &'static str,
}
