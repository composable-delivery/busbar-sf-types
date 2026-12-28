//! No `Debug` output of a type that holds a secret writes it.
//!
//! The serialization policy differs between the two kinds of types. A record of `sobjects`
//! holds a secret as a `secrecy::SecretString` and does not implement `Serialize`. A declared
//! packaging, metadata or settings type stands for a request or a document that has to be sent
//! or written, so it keeps its plain field type and serializes the value; only its `Debug`
//! hides it.

use std::fmt::Debug;

// Every test here is behind a feature, so a build without any of them uses neither item.
#[allow(dead_code)]
const SECRET: &str = "s3cr3t-do-not-print-7f2a";

#[allow(dead_code)]
fn assert_hidden(value: &impl Debug, what: &str) {
    for text in [format!("{value:?}"), format!("{value:#?}")] {
        assert!(!text.contains(SECRET), "{what} writes the secret: {text}");
    }
}

#[cfg(all(feature = "packaging", feature = "packagebundles"))]
mod packaging {
    use super::{assert_hidden, SECRET};
    use busbar_sf_types::packaging::bundles::{
        BundleInstallOptions, BundleUninstallOptions, BundleVersionCreateOptions,
    };
    use busbar_sf_types::packaging::packages::{
        InstalledPackage, Package2Version, Package2VersionCreateRequest, PackageAncestryOptions,
        PackageAuthorizationOptions, PackageInstallCreateRequest, PackageOptions,
        PackageUploadRequest, PackageVersionCreateRequest, PackageVersionDependencyOptions,
        PackageVersionOptions, PackageVersionUpdateOptions, SubscriberPackageVersionOptions,
    };
    use serde::{de::DeserializeOwned, Serialize};
    use serde_json::{json, Value};
    use std::fmt::Debug;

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
        assert_redacted::<PackageVersionDependencyOptions>(&["connection", "installationKey"]);
        assert_redacted::<PackageAuthorizationOptions>(&["connection"]);
        assert_redacted::<PackageVersionOptions>(&["connection"]);
        assert_redacted::<BundleInstallOptions>(&["connection"]);
        assert_redacted::<BundleUninstallOptions>(&["connection"]);
        assert_redacted::<BundleVersionCreateOptions>(&["connection"]);
    }

    #[cfg(feature = "messaging")]
    #[test]
    fn package_conversion_options_do_not_write_the_installation_key_in_debug() {
        assert_redacted::<busbar_sf_types::ConvertPackageOptions>(&["installationKey"]);
    }

    #[test]
    fn an_absent_secret_reads_as_absent_in_debug() {
        let request = InstalledPackage::default();
        assert!(format!("{request:?}").contains("password: None"));
    }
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

/// Metadata and settings types hold secrets in plain fields; each is one category's feature.
macro_rules! hides {
    ($test:ident, $feature:literal, $type:path, $($field:ident = $value:expr),+) => {
        #[cfg(feature = $feature)]
        #[test]
        fn $test() {
            use $type as Secretive;
            let value = Secretive {
                $($field: $value,)+
                ..Secretive::default()
            };
            assert_hidden(&value, stringify!($type));
            let debug = format!("{value:?}");
            assert!(debug.contains("[REDACTED]"), "{debug}");
            let written = serde_json::to_string(&value).expect("serializes");
            let secrets = [$(stringify!($field)),+].len();
            assert_eq!(written.matches(SECRET).count(), secrets, "{written}");
        }
    };
}
hides!(
    auth_provider,
    "identity",
    busbar_sf_types::metadata::identity::AuthProvider,
    consumer_secret = Some(SECRET.to_owned()),
    ec_key = Some(SECRET.to_owned())
);
hides!(
    connected_app_oauth_config,
    "integration",
    busbar_sf_types::metadata::integration::ConnectedAppOauthConfig,
    consumer_secret = Some(SECRET.to_owned())
);
hides!(
    external_data_source,
    "integration",
    busbar_sf_types::metadata::integration::ExternalDataSource,
    oauth_refresh_token = Some(SECRET.to_owned()),
    oauth_token = Some(SECRET.to_owned()),
    password = Some(SECRET.to_owned())
);
hides!(
    named_credential,
    "integration",
    busbar_sf_types::metadata::integration::NamedCredential,
    aws_access_secret = Some(SECRET.to_owned()),
    oauth_refresh_token = Some(SECRET.to_owned()),
    oauth_token = Some(SECRET.to_owned()),
    password = Some(SECRET.to_owned())
);
hides!(
    data_connector_s3,
    "datacloud",
    busbar_sf_types::metadata::datacloud::DataConnectorS3,
    s_3_secret_key = Some(SECRET.to_owned())
);
hides!(
    mkt_data_connection_cred,
    "marketing",
    busbar_sf_types::metadata::marketing::MktDataConnectionCred,
    value = SECRET.to_owned()
);
hides!(
    messaging_mobile_app_channel,
    "messaging",
    busbar_sf_types::metadata::messaging::MessagingMobileAppChannel,
    access_token = Some(SECRET.to_owned())
);
hides!(
    network_auth_api_settings,
    "communities",
    busbar_sf_types::metadata::communities::NetworkAuthApiSettings,
    recaptcha_secret_key = Some(SECRET.to_owned())
);
hides!(
    omni_script_element_config,
    "financialservicesuser",
    busbar_sf_types::metadata::financialservicesuser::OmniScriptElementPropertySetConfig,
    google_maps_api_key = Some(SECRET.to_owned())
);
hides!(
    apple_push_config,
    "settings",
    busbar_sf_types::settings::org_settings::ExtlClntAppApplePushConfig,
    password = Some(SECRET.to_owned())
);
hides!(
    global_oauth_settings,
    "settings",
    busbar_sf_types::settings::org_settings::ExtlClntAppGlobalOauthSettings,
    consumer_secret = Some(SECRET.to_owned())
);
