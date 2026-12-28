//! Reads REST query responses into typed sObject records, joins and routes them by record ID,
//! keeps a secret field out of logs and JSON, and builds a checked `ScratchOrgInfo` create
//! body.
//!
//! ```text
//! cargo run -p busbar-sf-types --example sobjects_record_id_values \
//!     --features sobject-scratch-org-info,sobject-permission-set-assignment
//! ```
//!
//! `sobject-scratch-org-info` turns on `text-pattern` and `origin`, so `Username`, `OrgName` and
//! `Origin` need no feature of their own.
//!
//! The responses are written here, in the shape of a REST query response, with invented IDs and
//! values. None is recorded from an org. The records are generated from a describe at API
//! version 68.0, cover ten standard objects and no custom object, and ignore a key they have no
//! field for.

use busbar_sf_types::record_id::{KeyPrefix, ParseRecordIdError, RecordId};
use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
use busbar_sf_types::sobjects::scratch_org_info::{
    NewScratchOrgInfo, ScratchOrgInfo, ScratchOrgInfoEditionValue, ScratchOrgInfoStatusValue,
    ScratchOrgInfoWithoutSecrets,
};
use busbar_sf_types::sobjects::{Picklist, Record};
use busbar_sf_types::values::{DurationDays, OrgName, Origin, Username};
use secrecy::ExposeSecret;
use serde::Deserialize;

/// The envelope of a REST query response. The crate has no type for it.
// region: envelope
#[derive(Deserialize)]
struct QueryResponse<R> {
    done: bool,
    records: Vec<R>,
}
// endregion

const SCRATCH_ORGS: &str = r#"{
  "totalSize": 2,
  "done": true,
  "records": [
    {
      "attributes": {"type": "ScratchOrgInfo"},
      "Id": "2SR000000000001GAA",
      "OrgName": "Example Corp",
      "Status": "Active",
      "ScratchOrg": "00D000000000001",
      "LoginUrl": "https://example--dev.scratch.my.salesforce.com",
      "DurationDays": 7,
      "Features": "API;AuthorApex",
      "ExpirationDate": "2026-02-01",
      "CreatedDate": "2026-01-02T03:04:05.000+0000",
      "AuthCode": "not-a-real-auth-code"
    },
    {
      "attributes": {"type": "ScratchOrgInfo"},
      "Id": "2SR000000000002GAA",
      "Status": "SomethingNewer"
    }
  ]
}"#;

const ASSIGNMENTS: &str = r#"{
  "totalSize": 1,
  "done": true,
  "records": [
    {
      "attributes": {"type": "PermissionSetAssignment"},
      "Id": "0Pa000000000001CAA",
      "AssigneeId": "005000000000001AAA",
      "PermissionSetId": "0PS000000000001GAA",
      "IsActive": true
    }
  ]
}"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // region: read-query
    let page: QueryResponse<ScratchOrgInfo> = serde_json::from_str(SCRATCH_ORGS)?;
    assert!(page.done);
    let [active, newer] = page.records.as_slice() else {
        panic!("two records");
    };

    // A listed picklist value matches its enum variant.
    assert_eq!(
        active.status,
        Some(Picklist::Listed(ScratchOrgInfoStatusValue::Active))
    );
    // A value the describe does not list is kept, not refused.
    let status = newer.status.as_ref().expect("a status");
    assert_eq!((status.listed(), status.as_str()), (None, "SomethingNewer"));
    // Every field is an Option: a query that selected few fields still reads.
    assert!(newer.org_name.is_none());

    assert_eq!(active.duration_days, Some(DurationDays::new(7)?));
    let features = active.features.as_ref().expect("features");
    assert_eq!(features.names(), ["API", "AuthorApex"]);
    let login: &Origin = active.login_url.as_ref().expect("a login URL");
    // endregion
    println!(
        "read {} ScratchOrgInfo records; status {} is not listed; login {login}",
        page.records.len(),
        status.as_str()
    );

    // region: unknown-keys
    // A record does not refuse a key it has no field for. A misspelled field reads as absent.
    let typo: ScratchOrgInfo = serde_json::from_str(r#"{"Orgname": "Example Corp"}"#)?;
    assert!(typo.org_name.is_none());
    // A value of a checked type that breaks its rule fails the whole record.
    assert!(serde_json::from_str::<ScratchOrgInfo>(r#"{"DurationDays": 31}"#).is_err());
    assert!(
        serde_json::from_str::<ScratchOrgInfo>(r#"{"LoginUrl": "https://EXAMPLE.com"}"#).is_err()
    );
    // endregion

    // region: record-ids
    let id = active.id.expect("an ID");
    // The 15-character and 18-character forms of one ID are equal.
    assert_eq!("2SR000000000001".parse::<RecordId>()?, id);
    assert_eq!(id.as_str(), "2SR000000000001GAA");
    assert_eq!(id.as_case_sensitive_str(), "2SR000000000001");
    // A wrong checksum is refused.
    assert_eq!(
        "2SR000000000001GAB".parse::<RecordId>(),
        Err(ParseRecordIdError::Checksum)
    );
    // `ScratchOrg` is text in the describe. Parse it to compare it with other IDs.
    let org: RecordId = active.scratch_org.as_deref().expect("an org ID").parse()?;
    assert_eq!(org.key_prefix(), KeyPrefix::from_static("00D"));

    // The key prefix names the object of an ID.
    assert_eq!(Some(id.key_prefix()), ScratchOrgInfo::DESCRIPTOR.key_prefix);
    let assignments: QueryResponse<PermissionSetAssignment> = serde_json::from_str(ASSIGNMENTS)?;
    let assignee = assignments.records[0].assignee_id.expect("an assignee");
    assert_eq!(assignee.key_prefix(), KeyPrefix::from_static("005"));
    // endregion
    println!("IDs: {id} is a ScratchOrgInfo, {org} an org, {assignee} an assignee");

    // region: secrets
    // `Debug` redacts the secret, so a record can be logged.
    let logged = format!("{active:?}");
    assert!(!logged.contains("not-a-real-auth-code"));
    assert!(logged.contains("REDACTED"));

    // Reading the value takes an explicit call, with the `secrecy` crate.
    let code = active.auth_code.as_ref().expect("an auth code");
    assert_eq!(code.expose_secret(), "not-a-real-auth-code");

    // `ScratchOrgInfo` has no `Serialize`. To store or return records, read the same
    // response into the type that has no secret field.
    let safe: QueryResponse<ScratchOrgInfoWithoutSecrets> = serde_json::from_str(SCRATCH_ORGS)?;
    let json = serde_json::to_string(&safe.records)?;
    assert!(json.contains("Example Corp"));
    assert!(!json.contains("AuthCode") && !json.contains("not-a-real-auth-code"));
    // endregion
    println!(
        "secret: redacted in Debug, absent from {} bytes of JSON",
        json.len()
    );

    // region: create
    let org_name: OrgName = "Example Corp".parse()?;
    let mut create = NewScratchOrgInfo::new(
        org_name,
        "example-consumer-key".to_owned(),
        "http://localhost:1717/OauthRedirect".to_owned(),
    );
    create.edition = Some(ScratchOrgInfoEditionValue::PartnerDeveloper);
    create.duration_days = Some(DurationDays::new(7)?);
    create.username = Some("admin@example.com".parse::<Username>()?);
    create.features = Some("API;AuthorApex".parse()?);
    let body = serde_json::to_value(&create)?;
    assert_eq!(body["Edition"], "Partner Developer");
    assert_eq!(body["DurationDays"], 7);
    assert_eq!(body["Features"], "API;AuthorApex");

    // What the types refuse before a request is made.
    assert!(DurationDays::new(31).is_err());
    assert!("admin".parse::<Username>().is_err());
    assert!(" Example".parse::<OrgName>().is_err());
    assert!("http://example.my.salesforce.com"
        .parse::<Origin>()
        .is_err());
    assert!(serde_json::from_str::<ScratchOrgInfoEditionValue>(r#""Gold""#).is_err());
    // endregion
    println!("create body:\n{}", serde_json::to_string_pretty(&body)?);
    Ok(())
}
