---
title: Read query results into typed records
description: Deserialize REST and Tooling query results into sObject records, join them by record ID, keep secrets out of logs and build a checked create body.
---

# Read query results into typed records

The module `sobjects` holds typed records for ten standard objects, generated from their describe at API version 68.0: `ActiveScratchOrg`, `ApexClass`, `ApexTrigger`, `Organization`, `PackageInstallRequest`, `PermissionSet`, `PermissionSetAssignment`, `ScratchOrgInfo`, `SubscriberPackageVersion` and `User`. There is none for any other standard object or for a custom object.

The crate sends no request. You pass it the JSON your client received.

## Enable the records you read

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = [
    "sobject-scratch-org-info",
    "sobject-permission-set-assignment",
] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
# Only to read the value of a secret field.
secrecy = "0.10"
```

Each object has its own feature, `sobject-<name>`, and `all-sobjects` enables the ten. `sobject-scratch-org-info` also enables `text-pattern` and `origin`, the features of the checked values `Username`, `OrgName` and `Origin`. `RecordId` and `KeyPrefix` need no feature.

## Read a query response

The crate has no type for the envelope of a query response, so declare one:

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#envelope -->
```rust ignore
#[derive(Deserialize)]
struct QueryResponse<R> {
    done: bool,
    records: Vec<R>,
}
```

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#read-query -->
```rust ignore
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
```

A record field of a restricted picklist is a `Picklist`, which keeps a value the describe did not list. The enums of metadata types are different: they refuse an undeclared value.

## Know what a record does not check

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#unknown-keys -->
```rust ignore
// A record does not refuse a key it has no field for. A misspelled field reads as absent.
let typo: ScratchOrgInfo = serde_json::from_str(r#"{"Orgname": "Example Corp"}"#)?;
assert!(typo.org_name.is_none());
// A value of a checked type that breaks its rule fails the whole record.
assert!(serde_json::from_str::<ScratchOrgInfo>(r#"{"DurationDays": 31}"#).is_err());
assert!(
    serde_json::from_str::<ScratchOrgInfo>(r#"{"LoginUrl": "https://EXAMPLE.com"}"#).is_err()
);
```

Unlike a metadata document, a record ignores a key it has no field for. That covers the `attributes` object of a response, and also a field newer than the describe, a custom field and a misspelling. None of them is reported.

Because the response is one value, one record with a bad `DurationDays`, `LoginUrl` or record ID fails the whole page. `Origin` accepts only an `https` URL with no path, and a lower-case host name or an IPv4 address.

## Join and route by record ID

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#record-ids -->
```rust ignore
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
```

`RecordId` accepts 15 or 18 characters, checks the checksum of an 18-character ID and holds the 18-character form. It does not tell you that a record of that ID exists.

## Keep secrets out of logs and output

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#secrets -->
```rust ignore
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
```

A record with a secret field, `ScratchOrgInfo` or `PackageInstallRequest`, has no `Serialize` and no `JsonSchema`. There is no conversion from a record to its `…WithoutSecrets` type: read the response into the type you need. The response text itself still holds the secret, so do not log it.

## Build a create body

A `New…` type holds the fields a create sends. Its required fields are arguments of `new`, and its picklists are closed enums, so it cannot carry a value the describe does not list:

<!-- example: crates/sf-types/examples/sobjects_record_id_values.rs#create -->
```rust ignore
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
```

The checks are those of the types, not of the org. A body that builds can still be refused by Salesforce, and the rules of `Username` and `OrgName` are stricter than the platform may be. `Organization` and `SubscriberPackageVersion` have no `New…` type.

On the record, `username` and `org_name` are `String`: only the `New…` type checks them.

## Large records and the compiler stack

`PermissionSet`, the record, has over 1,400 fields. With Rust 1.100.1 on aarch64 macOS, a debug build of a program that deserializes it ends `rustc` with `SIGBUS` at the default stack size. `cargo check` and a release build succeed. To build it in the dev profile, give the compiler a larger stack:

```bash
RUST_MIN_STACK=33554432 cargo build
```

Other targets and compiler versions were not tried.

This record has the same name as the metadata type `PermissionSet` at the crate root. Import the one you mean by its module.

## Run the example

The code of this page is the example `sobjects_record_id_values`, whose responses are invented:

```bash
cargo run -p busbar-sf-types --example sobjects_record_id_values \
    --features sobject-scratch-org-info,sobject-permission-set-assignment
```
