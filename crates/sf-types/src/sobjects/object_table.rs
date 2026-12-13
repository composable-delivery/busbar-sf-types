//! The table behind [`catalog`](super::catalog): every object's descriptor, each gated on its
//! feature, and the describe they came from.
//!
//! `sf-typegen` writes this file.

use super::{SObjectCatalog, SObjectDescriptor, SnapshotSource};

/// Every object's descriptor, ordered by API, then API name, each present when its feature
/// is on.
static OBJECTS: &[&SObjectDescriptor] = &[
    #[cfg(feature = "sobject-active-scratch-org")]
    &super::active_scratch_org::ACTIVE_SCRATCH_ORG_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-organization")]
    &super::organization::ORGANIZATION_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-permission-set")]
    &super::permission_set::PERMISSION_SET_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-permission-set-assignment")]
    &super::permission_set_assignment::PERMISSION_SET_ASSIGNMENT_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-scratch-org-info")]
    &super::scratch_org_info::SCRATCH_ORG_INFO_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-user")]
    &super::user::USER_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-apex-class")]
    &super::apex_class::APEX_CLASS_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-apex-trigger")]
    &super::apex_trigger::APEX_TRIGGER_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-package-install-request")]
    &super::package_install_request::PACKAGE_INSTALL_REQUEST_SOBJECT_DESCRIPTOR,
    #[cfg(feature = "sobject-subscriber-package-version")]
    &super::subscriber_package_version::SUBSCRIBER_PACKAGE_VERSION_SOBJECT_DESCRIPTOR,
];

/// The describe the descriptors were generated from.
static SOURCE: SnapshotSource = SnapshotSource {
    api_version: "68.0",
    input_sha256: "c74af7b5d0e39d857663c1f776fa457520b7ae8e69dbf26aeb54c7386b48da4d",
};

/// The catalog [`catalog`](super::catalog) returns.
pub(super) const CATALOG: SObjectCatalog = SObjectCatalog {
    objects: OBJECTS,
    source: &SOURCE,
};
