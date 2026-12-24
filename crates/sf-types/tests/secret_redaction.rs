//! No `Debug` output of a record or request that holds a secret writes it.
//!
//! The serialization policy differs between the two kinds of types. A record of `sobjects`
//! holds a secret as a `secrecy::SecretString` and does not implement `Serialize`. A declared
//! packaging type is a request or options object that has to be sent, so it keeps its plain
//! field type and serializes the value; only its `Debug` hides it.

#![cfg(all(feature = "packaging", feature = "packagebundles"))]

use busbar_sf_types::packaging::bundles::{
    BundleInstallOptions, BundleUninstallOptions, BundleVersionCreateOptions,
};
use busbar_sf_types::packaging::packages::{
    InstalledPackage, Package2Version, Package2VersionCreateRequest, PackageAncestryOptions,
    PackageInstallCreateRequest, PackageOptions, PackageUploadRequest, PackageVersionCreateRequest,
    PackageVersionDependencyOptions, PackageVersionOptions, PackageVersionUpdateOptions,
    SubscriberPackageVersionOptions,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::fmt::Debug;

const SECRET: &str = "s3cr3t-do-not-print-7f2a";

fn assert_hidden(value: &impl Debug, what: &str) {
    for text in [format!("{value:?}"), format!("{value:#?}")] {
        assert!(!text.contains(SECRET), "{what} writes the secret: {text}");
    }
}

/// Reads `T` with [`SECRET`] under each of `keys`, and checks that `Debug` hides it, says that
/// something was hidden, and that serialization still writes it.
fn assert_redacted<T: DeserializeOwned + Serialize + Debug>(keys: &[&str]) {
    let name = std::any::type_name::<T>();
    let mut object = serde_json::Map::new();
    for &key in keys {
        // An untyped field holds an object, as a connection does; the others hold text.
        let value = if key == "connection" {
            json!({ "accessToken": SECRET })
        } else {
            Value::from(SECRET)
        };
        object.insert(key.to_owned(), value);
    }
    let value: T = serde_json::from_value(Value::Object(object)).expect(name);
    assert_hidden(&value, name);
    assert!(
        format!("{value:?}").contains("[REDACTED]"),
        "{name}: {value:?}"
    );
    let written = serde_json::to_string(&value).expect(name);
    assert_eq!(
        written.matches(SECRET).count(),
        keys.len(),
        "{name}: {written}"
    );
}

#[test]
fn packaging_types_do_not_write_a_secret_in_debug() {
    assert_redacted::<InstalledPackage>(&["password"]);
    assert_redacted::<PackageInstallCreateRequest>(&["Password"]);
    assert_redacted::<PackageUploadRequest>(&["Password"]);
    assert_redacted::<SubscriberPackageVersionOptions>(&["password", "connection"]);
    assert_redacted::<Package2Version>(&["InstallKey"]);
    assert_redacted::<Package2VersionCreateRequest>(&["InstallKey"]);
    assert_redacted::<PackageVersionCreateRequest>(&["InstallKey"]);
    assert_redacted::<PackageVersionUpdateOptions>(&["InstallKey"]);
    assert_redacted::<PackageAncestryOptions>(&["connection"]);
    assert_redacted::<PackageOptions>(&["connection"]);
    assert_redacted::<PackageVersionDependencyOptions>(&["connection"]);
    assert_redacted::<PackageVersionOptions>(&["connection"]);
    assert_redacted::<BundleInstallOptions>(&["connection"]);
    assert_redacted::<BundleUninstallOptions>(&["connection"]);
    assert_redacted::<BundleVersionCreateOptions>(&["connection"]);
}

#[test]
fn an_absent_secret_reads_as_absent_in_debug() {
    let request = InstalledPackage::default();
    assert!(format!("{request:?}").contains("password: None"));
}

#[cfg(all(
    feature = "sobject-scratch-org-info",
    feature = "sobject-package-install-request"
))]
mod records {
    use super::{assert_hidden, SECRET};
    use busbar_sf_types::sobjects::package_install_request::PackageInstallRequest;
    use busbar_sf_types::sobjects::scratch_org_info::ScratchOrgInfo;
    use serde::Serialize;
    use serde_json::json;

    static_assertions::assert_not_impl_any!(ScratchOrgInfo: Serialize);
    static_assertions::assert_not_impl_any!(PackageInstallRequest: Serialize);

    #[test]
    fn records_do_not_write_a_secret_in_debug() {
        let record: ScratchOrgInfo =
            serde_json::from_value(json!({ "AuthCode": SECRET })).expect("reads");
        assert!(record.auth_code.is_some());
        assert_hidden(&record, "ScratchOrgInfo");

        let request: PackageInstallRequest =
            serde_json::from_value(json!({ "Password": SECRET })).expect("reads");
        assert!(request.password.is_some());
        assert_hidden(&request, "PackageInstallRequest");
    }
}

/// Metadata and settings types hold secrets in plain fields too, and derive `Debug`.
#[cfg(all(feature = "identity", feature = "integration"))]
#[test]
#[ignore = "open defect: metadata and settings types write their secret fields in Debug"]
fn metadata_types_do_not_write_a_secret_in_debug() {
    use busbar_sf_types::metadata::identity::AuthProvider;
    use busbar_sf_types::metadata::integration::{ExternalDataSource, NamedCredential};

    let provider = AuthProvider {
        consumer_secret: Some(SECRET.to_owned()),
        ..AuthProvider::default()
    };
    assert_hidden(&provider, "AuthProvider");
    let source = ExternalDataSource {
        password: Some(SECRET.to_owned()),
        ..ExternalDataSource::default()
    };
    assert_hidden(&source, "ExternalDataSource");
    let credential = NamedCredential {
        password: Some(SECRET.to_owned()),
        ..NamedCredential::default()
    };
    assert_hidden(&credential, "NamedCredential");
}
