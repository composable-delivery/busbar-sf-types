//! [`RecordField::Record`] and [`RecordField::object`] on every committed field enum, each
//! behind its object's feature.

use busbar_sf_types::sobjects::{Record, RecordField, SObjectDescriptor};

/// `F`'s object is its record's descriptor, and the record's field enum is `F`.
fn check<F: RecordField>(api_name: &str) {
    let object: &SObjectDescriptor = F::object();
    assert_eq!(object.api_name, api_name);
    assert!(std::ptr::eq(object, <F::Record as Record>::DESCRIPTOR));
    assert!(<F::Record as Record>::FIELDS == F::ALL);
    for field in F::ALL {
        assert!(object
            .fields
            .iter()
            .any(|f| std::ptr::eq(f, field.descriptor())));
    }
}

macro_rules! record_field {
    ($feature:literal, $test:ident, $module:ident, $record:ident, $field:ident) => {
        #[cfg(feature = $feature)]
        #[test]
        fn $test() {
            use busbar_sf_types::sobjects::$module::{$field, $record};
            // The associated type is the full record itself, by type.
            fn same(record: <$field as RecordField>::Record) -> $record {
                record
            }
            let _ = same;
            check::<$field>(stringify!($record));
        }
    };
}

record_field!(
    "sobject-active-scratch-org",
    active_scratch_org,
    active_scratch_org,
    ActiveScratchOrg,
    ActiveScratchOrgField
);
record_field!(
    "sobject-organization",
    organization,
    organization,
    Organization,
    OrganizationField
);
record_field!(
    "sobject-permission-set",
    permission_set,
    permission_set,
    PermissionSet,
    PermissionSetField
);
record_field!(
    "sobject-permission-set-assignment",
    permission_set_assignment,
    permission_set_assignment,
    PermissionSetAssignment,
    PermissionSetAssignmentField
);
record_field!(
    "sobject-scratch-org-info",
    scratch_org_info,
    scratch_org_info,
    ScratchOrgInfo,
    ScratchOrgInfoField
);
record_field!("sobject-user", user, user, User, UserField);
record_field!(
    "sobject-package-install-request",
    package_install_request,
    package_install_request,
    PackageInstallRequest,
    PackageInstallRequestField
);
record_field!(
    "sobject-subscriber-package-version",
    subscriber_package_version,
    subscriber_package_version,
    SubscriberPackageVersion,
    SubscriberPackageVersionField
);
