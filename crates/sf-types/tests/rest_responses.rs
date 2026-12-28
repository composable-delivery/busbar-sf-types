//! One response of the REST API for one record of each sObject deserializes into its record.
//!
//! The responses are written by hand in the documented shape of a record response, the fields
//! by their API names under an `attributes` object; none is recorded from an org, and the IDs
//! and values are invented. `permission_set_assignment` has its own response in
//! `schema_agreement`; it is repeated here so that every record is read without `schemars`.
//!
//! `PermissionSet` and `NewPermissionSet`, of over 1,400 fields, are read at the default stack
//! size of `rustc`: with a derived `Deserialize`, compiling this crate ended it with `SIGBUS`.

use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};

/// Reads `T` from the response for a record of the object `object` that holds `fields`, and
/// `null` under `Description`, as an unset field is returned.
#[allow(dead_code)]
fn read<T: DeserializeOwned>(object: &str, id: &str, fields: Value) -> T {
    let mut record = Map::new();
    record.insert(
        "attributes".to_owned(),
        json!({
            "type": object,
            "url": format!("/services/data/v68.0/sobjects/{object}/{id}")
        }),
    );
    record.insert("Id".to_owned(), json!(id));
    let Value::Object(fields) = fields else {
        panic!("{object}: the fields are an object");
    };
    record.extend(fields);
    serde_json::from_value(Value::Object(record))
        .unwrap_or_else(|error| panic!("{object}: {error}"))
}

#[cfg(feature = "sobject-active-scratch-org")]
#[test]
fn active_scratch_org() {
    use busbar_sf_types::sobjects::active_scratch_org::ActiveScratchOrg;
    let record: ActiveScratchOrg = read(
        "ActiveScratchOrg",
        "00D000000000001",
        json!({
            "ScratchOrg": "00D000000000002",
            "Edition": "Developer",
            "ExpirationDate": "2026-02-01",
            "SignupTrialDays": 30,
            "CreatedDate": "2026-01-02T03:04:05.000+0000",
            "Description": null
        }),
    );
    assert_eq!(record.signup_trial_days, Some(30));
    assert!(record.expiration_date.is_some());
}

#[cfg(feature = "sobject-apex-class")]
#[test]
fn apex_class() {
    use busbar_sf_types::sobjects::apex_class::ApexClass;
    let record: ApexClass = read(
        "ApexClass",
        "01p000000000001",
        json!({
            "Name": "Greeter",
            "ApiVersion": 68.0,
            "Status": "Active",
            "IsValid": true,
            "Body": "public class Greeter {}",
            "LastModifiedDate": "2026-01-02T03:04:05.000+0000",
            "NamespacePrefix": null
        }),
    );
    assert_eq!(record.name.as_deref(), Some("Greeter"));
    assert_eq!(record.api_version, Some(68.0));
}

#[cfg(feature = "sobject-apex-trigger")]
#[test]
fn apex_trigger() {
    use busbar_sf_types::sobjects::apex_trigger::ApexTrigger;
    let record: ApexTrigger = read(
        "ApexTrigger",
        "01q000000000001",
        json!({
            "Name": "AccountTrigger",
            "TableEnumOrId": "Account",
            "UsageBeforeInsert": true,
            "UsageAfterDelete": false,
            "Status": "Active",
            "ApiVersion": 68.0
        }),
    );
    assert_eq!(record.table_enum_or_id.as_deref(), Some("Account"));
    assert_eq!(record.usage_before_insert, Some(true));
}

#[cfg(feature = "sobject-organization")]
#[test]
fn organization() {
    use busbar_sf_types::sobjects::organization::Organization;
    let record: Organization = read(
        "Organization",
        "00D000000000001",
        json!({
            "Name": "Example",
            "IsSandbox": true,
            "OrganizationType": "Developer Edition",
            "FiscalYearStartMonth": 1,
            "TrialExpirationDate": null,
            "Address": { "city": "Springfield", "country": "United States" }
        }),
    );
    assert_eq!(record.is_sandbox, Some(true));
    assert!(record.address.is_some());
}

#[cfg(feature = "sobject-package-install-request")]
#[test]
fn package_install_request() {
    use busbar_sf_types::sobjects::package_install_request::PackageInstallRequest;
    let record: PackageInstallRequest = read(
        "PackageInstallRequest",
        "0Hf000000000001",
        json!({
            "SubscriberPackageVersionKey": "04t000000000001",
            "NameConflictResolution": "Block",
            "SecurityType": "None",
            "Status": "SUCCESS"
        }),
    );
    assert!(record.password.is_none());
}

#[cfg(feature = "sobject-permission-set")]
#[test]
fn permission_set() {
    use busbar_sf_types::sobjects::permission_set::PermissionSet;
    let record: PermissionSet = read(
        "PermissionSet",
        "0PS000000000001",
        json!({
            "Name": "Example",
            "PermissionsApiEnabled": true,
            "PermissionsViewSetupAuditTrail": false,
            "Description": null
        }),
    );
    assert_eq!(record.name.as_deref(), Some("Example"));
    assert_eq!(record.permissions_api_enabled, Some(true));
    assert!(record.label.is_none());
    let again: PermissionSet =
        serde_json::from_value(serde_json::to_value(&record).expect("serializes")).expect("reads");
    assert_eq!(again, record);
    let twice = serde_json::from_str::<PermissionSet>(r#"{"Name": "a", "Name": "b"}"#);
    let error = twice.expect_err("refused").to_string();
    assert!(error.contains("duplicate field `Name`"), "{error}");
}

/// Every required field is named by the refusal of a create that lacks it.
#[cfg(feature = "sobject-permission-set")]
#[test]
fn new_permission_set() {
    use busbar_sf_types::sobjects::permission_set::NewPermissionSet;
    let mut fields = json!({ "Name": "Example", "Label": "Example" });
    let create = loop {
        match serde_json::from_value::<NewPermissionSet>(fields.clone()) {
            Ok(create) => break create,
            Err(error) => {
                let error = error.to_string();
                let missing = error
                    .strip_prefix("missing field `")
                    .and_then(|rest| rest.strip_suffix('`'))
                    .unwrap_or_else(|| panic!("{error}"));
                fields[missing] = json!(false);
            }
        }
    };
    assert!(fields.as_object().expect("an object").len() > 1_000);
    assert_eq!(create.name, "Example");
    assert!(create.license_id.is_none());
    let written = serde_json::to_value(&create).expect("serializes");
    assert_eq!(written, fields);
}

#[cfg(feature = "sobject-permission-set-assignment")]
#[test]
fn permission_set_assignment() {
    use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
    let record: PermissionSetAssignment = read(
        "PermissionSetAssignment",
        "0Pa000000000001",
        json!({
            "PermissionSetId": "0PS000000000001",
            "AssigneeId": "005000000000001"
        }),
    );
    assert!(record.assignee_id.is_some());
}

#[cfg(feature = "sobject-scratch-org-info")]
#[test]
fn scratch_org_info() {
    use busbar_sf_types::sobjects::scratch_org_info::ScratchOrgInfo;
    let record: ScratchOrgInfo = read(
        "ScratchOrgInfo",
        "2SR000000000001",
        json!({
            "OrgName": "Example",
            "Edition": "Developer",
            "DurationDays": 7,
            "Features": "Communities;ServiceCloud",
            "Status": "Active",
            "ExpirationDate": "2026-02-01"
        }),
    );
    assert!(record.duration_days.is_some());
    assert!(record.features.is_some());
}

#[cfg(feature = "sobject-subscriber-package-version")]
#[test]
fn subscriber_package_version() {
    use busbar_sf_types::sobjects::subscriber_package_version::SubscriberPackageVersion;
    let record: SubscriberPackageVersion = read(
        "SubscriberPackageVersion",
        "04t000000000001",
        json!({
            "Name": "Spring release",
            "MajorVersion": 1,
            "MinorVersion": 2,
            "IsBeta": false,
            "IsPasswordProtected": false,
            "Dependencies": null
        }),
    );
    let written = format!("{record:?}");
    assert!(written.contains("Spring release"), "{written}");
}

#[cfg(feature = "sobject-user")]
#[test]
fn user() {
    use busbar_sf_types::sobjects::user::User;
    let record: User = read(
        "User",
        "005000000000001",
        json!({
            "Username": "ada@example.com",
            "Name": "Ada Lovelace",
            "Email": "ada@example.com",
            "IsActive": true,
            "ProfileId": "00e000000000001",
            "LastLoginDate": "2026-01-02T03:04:05.000+0000"
        }),
    );
    assert_eq!(record.is_active, Some(true));
    assert!(record.last_login_date.is_some());
}
