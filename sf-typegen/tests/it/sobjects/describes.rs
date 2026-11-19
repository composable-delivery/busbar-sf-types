//! Describe inputs for the tests: synthetic raw describes written here by hand, the scans for
//! org data, and the real describe files read at run time.
//!
//! Every value of a synthetic describe is invented: the IDs are a key prefix and zeros, the
//! one host is `example.invalid` (RFC 2606), and no value is copied from an org.

use serde_json::{json, Value};
use sf_typegen::sobjects::{filter, DescribeSObject, FilteredDescribe, SObjectApi, SObjectTarget};
use std::path::{Path, PathBuf};

/// A raw describe field of `field_type` named `name`, with the members every field has and
/// the members the filter drops (`label`, `defaultValue`, `inlineHelpText`).
pub(crate) fn field(name: &str, field_type: &str) -> Value {
    json!({
        "name": name,
        "type": field_type,
        "soapType": "xsd:string",
        "label": format!("{name} label"),
        "inlineHelpText": null,
        "defaultValue": null,
        "custom": false,
        "nillable": true,
        "createable": true,
        "updateable": true,
        "defaultedOnCreate": false,
        "filterable": true,
        "sortable": true,
        "groupable": false,
        "unique": false,
        "externalId": false,
        "idLookup": false,
        "calculated": false,
        "encrypted": false,
        "length": 0,
        "byteLength": 0,
        "precision": 0,
        "scale": 0,
        "digits": 0,
        "referenceTo": [],
        "relationshipName": null,
        "polymorphicForeignKey": false,
        "cascadeDelete": false,
        "restrictedDelete": false,
        "compoundFieldName": null,
        "restrictedPicklist": false,
        "picklistValues": []
    })
}

/// `value` with each member of `changes` set.
pub(crate) fn with(mut value: Value, changes: Value) -> Value {
    if let (Some(object), Value::Object(changes)) = (value.as_object_mut(), changes) {
        object.extend(changes);
    }
    value
}

/// Picklist entries of `values`, each with the members the filter drops.
pub(crate) fn entries(values: &[&str]) -> Value {
    Value::Array(
        values
            .iter()
            .enumerate()
            .map(|(i, value)| {
                json!({"value": value, "label": format!("{value} label"), "active": true,
                       "defaultValue": i == 0, "validFor": null})
            })
            .collect(),
    )
}

/// The one field of each of the 26 describe types, by name, in describe order.
pub(crate) const ONE_OF_EACH_TYPE: [(&str, &str); 26] = [
    ("Id", "id"),
    ("OwnerId", "reference"),
    ("IsActive", "boolean"),
    ("Name", "string"),
    ("Notes", "textarea"),
    ("Status", "picklist"),
    ("Tags", "multipicklist"),
    ("Choice", "combobox"),
    ("Count", "int"),
    ("Total", "long"),
    ("Ratio", "double"),
    ("Amount", "currency"),
    ("Share", "percent"),
    ("StartDate", "date"),
    ("CreatedDate", "datetime"),
    ("StartTime", "time"),
    ("Website", "url"),
    ("Email", "email"),
    ("Phone", "phone"),
    ("Token", "encryptedstring"),
    ("Body", "base64"),
    ("Address", "address"),
    ("Location", "location"),
    ("AnyValue", "anyType"),
    ("Settings", "complexvalue"),
    ("Payload", "json"),
];

/// The raw describe of the synthetic object: a listed name (`Organization`, so the
/// `busbar-sf-types` rules accept it), one field of each of the 26 types, and one of each
/// member the filter drops.
///
/// | Member | The filter |
/// |---|---|
/// | `Status`: a restricted picklist `New`, `Active` | keeps its values |
/// | `Kind`: an unrestricted picklist | empties its values |
/// | `Tags`: an unrestricted multipicklist | empties its values |
/// | `OwnerId`: a polymorphic reference to `User` and `Group` | keeps both targets |
/// | `ParentId`: a reference to `Organization` and `Thing__c` | drops `Thing__c` |
/// | `Region__c`: a custom field | drops it |
/// | `ns__Score__c`: a namespaced field, `custom` false | drops it |
/// | `Users`: a child relationship from `User.OrganizationId` | keeps it |
/// | an unnamed child relationship | drops it |
/// | `Things__r`: a child relationship from the custom `Thing__c` | drops it |
/// | `recordTypeInfos`: the master and one more record type | drops both |
/// | `urls` with a host, `label`, every `defaultValue` | drops them |
pub(crate) fn raw_organization() -> Value {
    let mut fields: Vec<Value> = ONE_OF_EACH_TYPE
        .iter()
        .map(|(name, field_type)| field(name, field_type))
        .collect();
    let set = |fields: &mut Vec<Value>, name: &str, changes: Value| {
        for f in fields.iter_mut() {
            if f["name"] == name {
                *f = with(f.take(), changes.clone());
            }
        }
    };
    set(
        &mut fields,
        "Id",
        json!({"soapType": "tns:ID", "nillable": false, "createable": false,
               "updateable": false, "defaultedOnCreate": true, "idLookup": true, "length": 18}),
    );
    set(
        &mut fields,
        "OwnerId",
        json!({"soapType": "tns:ID", "referenceTo": ["User", "Group"],
               "relationshipName": "Owner", "polymorphicForeignKey": true,
               "nillable": false, "defaultedOnCreate": true}),
    );
    set(
        &mut fields,
        "Status",
        json!({"restrictedPicklist": true, "picklistValues": entries(&["New", "Active"]),
               "defaultValue": "New", "nillable": false}),
    );
    set(
        &mut fields,
        "Tags",
        json!({"picklistValues": entries(&["Red", "Blue"])}),
    );
    set(
        &mut fields,
        "CreatedDate",
        json!({"soapType": "xsd:dateTime", "createable": false, "updateable": false,
               "defaultedOnCreate": true, "nillable": false}),
    );
    set(
        &mut fields,
        "Name",
        json!({"nillable": false, "length": 80, "defaultValue": "Unnamed"}),
    );
    set(
        &mut fields,
        "Token",
        // Createable: `NewOrganization` leaves it out and lists it as supplied at send.
        json!({"encrypted": true, "length": 175}),
    );
    set(
        &mut fields,
        "Address",
        json!({"soapType": "urn:address", "compoundFieldName": null}),
    );
    set(
        &mut fields,
        "Settings",
        json!({"soapType": "tns:SyntheticSettingsValue"}),
    );
    fields.push(with(
        field("Kind", "picklist"),
        json!({"picklistValues": entries(&["Small", "Large"])}),
    ));
    fields.push(with(
        field("ParentId", "reference"),
        json!({"soapType": "tns:ID", "referenceTo": ["Organization", "Thing__c"],
               "relationshipName": "Parent"}),
    ));
    fields.push(with(field("Region__c", "string"), json!({"custom": true})));
    fields.push(field("ns__Score__c", "double"));
    with_stated_fields(json!({
        "name": "Organization",
        "label": "Organization",
        "labelPlural": "Organizations",
        "keyPrefix": "00D",
        "custom": false,
        "createable": true,
        "updateable": true,
        "deletable": false,
        "queryable": true,
        "retrieveable": true,
        "searchable": false,
        "triggerable": false,
        "undeletable": false,
        "replicateable": true,
        "associateEntityType": null,
        "associateParentEntity": null,
        "fields": fields,
        "childRelationships": [
            {"relationshipName": "Users", "childSObject": "User", "field": "OrganizationId",
             "cascadeDelete": false, "restrictedDelete": false, "deprecatedAndHidden": false},
            {"relationshipName": null, "childSObject": "UserLogin", "field": "UserId",
             "cascadeDelete": true, "restrictedDelete": false},
            {"relationshipName": "Things__r", "childSObject": "Thing__c", "field": "Org__c",
             "cascadeDelete": false, "restrictedDelete": false}
        ],
        "recordTypeInfos": [
            {"name": "Master", "master": true, "recordTypeId": "012000000000000AAA",
             "urls": {"layout": "https://example.invalid/layouts/012000000000000AAA"}},
            {"name": "Other", "master": false, "recordTypeId": "012000000000001AAA"}
        ],
        "urls": {
            "sobject": "https://example.invalid/services/data/v68.0/sobjects/Organization",
            "describe": "/services/data/v68.0/sobjects/Organization/describe"
        }
    }))
}

/// The raw describe of a second synthetic listed object, `User`, whose `CurrencyIsoCode`
/// is restricted and in `ORG_VALUED_PICKLISTS`, and whose `TimeZoneSidKey` is restricted
/// and not.
pub(crate) fn raw_user() -> Value {
    with_stated_fields(json!({
        "name": "User",
        "keyPrefix": "005",
        "custom": false,
        "createable": true, "updateable": true, "deletable": false, "queryable": true,
        "retrieveable": true, "searchable": true, "triggerable": true, "undeletable": false,
        "replicateable": true,
        "fields": [
            with(field("Id", "id"), json!({"soapType": "tns:ID", "nillable": false,
                "createable": false, "updateable": false, "defaultedOnCreate": true})),
            with(field("CurrencyIsoCode", "picklist"), json!({"restrictedPicklist": true,
                "picklistValues": entries(&["EUR", "USD"])})),
            with(field("TimeZoneSidKey", "picklist"), json!({"restrictedPicklist": true,
                "nillable": false, "picklistValues": entries(&["Europe/Paris", "GMT"])})),
            with(field("OrganizationId", "reference"), json!({"soapType": "tns:ID",
                "referenceTo": ["Organization"], "relationshipName": "Organization"}))
        ],
        "childRelationships": [],
        "urls": {"sobject": "/services/data/v68.0/sobjects/User"}
    }))
}

/// `raw` with a field added for each entry of `SECRET_FIELDS`, `VALUE_TYPE_FIELDS` and
/// `ORG_VALUED_PICKLISTS` that names `raw`'s object and a field `raw` does not have.
///
/// `SObjectGeneration::read` refuses an entry that applies to no field of an object it
/// reads, so every synthetic describe named for a listed object passes through here. The
/// fields come from the lists themselves, so a new entry cannot break a fixture. Each added
/// field fits its entry: a restricted picklist for an org-valued entry; for a value type, the
/// describe type its committed field has, createable unless the entry is `RecordOnly`.
pub(crate) fn with_stated_fields(mut raw: Value) -> Value {
    use sf_typegen::sobjects::{
        ValueType, ValueTypeScope, ORG_VALUED_PICKLISTS, SECRET_FIELDS, VALUE_TYPE_FIELDS,
    };
    let object = raw["name"].as_str().unwrap_or_default().to_owned();
    let mut wanted: Vec<Value> = Vec::new();
    for entry in SECRET_FIELDS.iter().filter(|e| e.object == object) {
        wanted.push(field(entry.field, "string"));
    }
    for entry in VALUE_TYPE_FIELDS.iter().filter(|e| e.object == object) {
        let (field_type, soap_type) = match entry.value_type {
            ValueType::DurationDays => ("int", "xsd:int"),
            ValueType::Features | ValueType::Origin => ("textarea", "xsd:string"),
            _ => ("string", "xsd:string"),
        };
        let createable = entry.scope != ValueTypeScope::RecordOnly;
        wanted.push(with(
            field(entry.field, field_type),
            json!({"soapType": soap_type, "createable": createable, "updateable": createable}),
        ));
    }
    for entry in ORG_VALUED_PICKLISTS.iter().filter(|e| e.object == object) {
        wanted.push(with(
            field(entry.field, "picklist"),
            json!({"restrictedPicklist": true, "picklistValues": entries(&["A", "B"])}),
        ));
    }
    if let Some(fields) = raw["fields"].as_array_mut() {
        for added in wanted {
            if !fields.iter().any(|f| f["name"] == added["name"]) {
                fields.push(added);
            }
        }
    }
    raw
}

/// Filters `raw` of `api` for `busbar-sf-types`, which must succeed.
pub(crate) fn filtered(raw: &Value, api: SObjectApi) -> FilteredDescribe {
    filter(&raw.to_string(), api, SObjectTarget::BusbarSfTypes)
        .unwrap_or_else(|e| panic!("the filter refused {}: {e}", raw["name"]))
}

/// Writes the describe directory `dir` with `api-version.txt` and each describe of `objects`.
pub(crate) fn write_describe_dir(dir: &Path, objects: &[(SObjectApi, &DescribeSObject)]) {
    std::fs::create_dir_all(dir.join("rest")).expect("rest/");
    std::fs::create_dir_all(dir.join("tooling")).expect("tooling/");
    std::fs::write(dir.join("api-version.txt"), "68.0\n").expect("api-version.txt");
    for (api, describe) in objects {
        let folder = match api {
            SObjectApi::Rest => "rest",
            SObjectApi::Tooling => "tooling",
        };
        let text = serde_json::to_string_pretty(describe).expect("serializes");
        std::fs::write(
            dir.join(folder).join(format!("{}.json", describe.name)),
            text,
        )
        .expect("a describe file");
    }
}

/// The checksum of the 15 `characters` of a case-sensitive record ID.
fn checksum(characters: &[u8]) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";
    characters
        .chunks(5)
        .map(|group| {
            let index = group
                .iter()
                .enumerate()
                .filter(|(_, byte)| byte.is_ascii_uppercase())
                .map(|(position, _)| 1usize << position)
                .sum::<usize>();
            ALPHABET[index]
        })
        .collect()
}

/// Whether `text` is a record ID by the filter's rule: 15 or 18 ASCII letters and digits, a
/// valid checksum when 18, and at least five digits.
pub(crate) fn is_record_id(text: &str) -> bool {
    let bytes = text.as_bytes();
    (bytes.len() == 15 || bytes.len() == 18)
        && bytes.iter().all(u8::is_ascii_alphanumeric)
        && bytes.iter().filter(|b| b.is_ascii_digit()).count() >= 5
        && (bytes.len() == 15 || bytes[15..] == checksum(&bytes[..15])[..])
}

/// Whether `text` names a host by the filter's rule.
pub(crate) fn names_host(text: &str) -> bool {
    text.contains("://")
        || text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
            .any(|word| {
                [
                    ".salesforce.com",
                    ".force.com",
                    ".salesforce-sites.com",
                    ".site.com",
                ]
                .iter()
                .any(|suffix| word.ends_with(suffix))
            })
}

/// Every word of `text` that is a host, a record ID, or contains `__`; the words of a text
/// are split at every character that is not an ASCII letter, digit, `_`, `.`, `-` or `:`.
pub(crate) fn org_data_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    if text.contains("://") {
        found.push("://".to_owned());
    }
    for word in
        text.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | ':')))
    {
        if names_host(word) || is_record_id(word) || word.contains("__") {
            found.push(word.to_owned());
        }
    }
    found
}

/// Every string of `value`, member names included, with its JSON path.
pub(crate) fn strings(value: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => out.push((path.to_owned(), text.clone())),
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                strings(item, &format!("{path}[{i}]"), out);
            }
        }
        Value::Object(members) => {
            for (key, member) in members {
                out.push((format!("{path}.{key}#name"), key.clone()));
                strings(member, &format!("{path}.{key}"), out);
            }
        }
        _ => {}
    }
}

/// Every member name at any depth of `value`.
pub(crate) fn member_names(value: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![value];
    while let Some(next) = pending.pop() {
        match next {
            Value::Object(members) => {
                found.extend(members.keys().cloned());
                pending.extend(members.values());
            }
            Value::Array(items) => pending.extend(items),
            _ => {}
        }
    }
    found
}

/// The listed object of each real describe file, with its API and its path under the dump.
pub(crate) const REAL_INPUTS: [(SObjectApi, &str, &str); 10] = [
    (
        SObjectApi::Rest,
        "ActiveScratchOrg",
        "pbo/objects/ActiveScratchOrg.json",
    ),
    (
        SObjectApi::Rest,
        "Organization",
        "demo/objects/Organization.json",
    ),
    (
        SObjectApi::Rest,
        "PermissionSet",
        "demo/objects/PermissionSet.json",
    ),
    (
        SObjectApi::Rest,
        "PermissionSetAssignment",
        "demo/objects/PermissionSetAssignment.json",
    ),
    (
        SObjectApi::Rest,
        "ScratchOrgInfo",
        "pbo/objects/ScratchOrgInfo.json",
    ),
    (SObjectApi::Rest, "User", "demo/objects/User.json"),
    (
        SObjectApi::Tooling,
        "ApexClass",
        "demo/tooling/ApexClass.json",
    ),
    (
        SObjectApi::Tooling,
        "ApexTrigger",
        "demo/tooling/ApexTrigger.json",
    ),
    (
        SObjectApi::Tooling,
        "PackageInstallRequest",
        "demo/tooling/PackageInstallRequest.json",
    ),
    (
        SObjectApi::Tooling,
        "SubscriberPackageVersion",
        "demo/tooling/SubscriberPackageVersion.json",
    ),
];

/// The committed filtered describe of each `SOBJECTS` entry that has one under
/// `sf-typegen/describe`, so a generation test runs without the uncommitted dump.
pub(crate) fn committed_inputs() -> Vec<(SObjectApi, DescribeSObject)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("describe");
    sf_typegen::categories::SOBJECTS
        .iter()
        .filter_map(|listed| {
            let folder = match listed.api {
                SObjectApi::Rest => "rest",
                SObjectApi::Tooling => "tooling",
            };
            let path = dir.join(folder).join(format!("{}.json", listed.api_name));
            let text = std::fs::read_to_string(&path).ok()?;
            let describe: DescribeSObject =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            Some((listed.api, describe))
        })
        .collect()
}

/// The directory of real raw describes, `investigation-2026-11-16/describe-dump` beside an
/// ancestor of this crate, or `None` when it is absent: it is not committed, so a test that
/// reads it calls [`real_inputs`] and is skipped visibly without it.
pub(crate) fn describe_dump() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|dir| dir.join("investigation-2026-11-16/describe-dump"))
        .find(|dir| dir.is_dir())
}

/// The raw text of each real describe, or `None` after printing that `test` is skipped.
///
/// The convention: a test whose input is not committed prints `SKIPPED <test>: <why>` to
/// standard error and returns, so `cargo test -- --nocapture` shows it.
pub(crate) fn real_inputs(test: &str) -> Option<Vec<(SObjectApi, &'static str, String)>> {
    let Some(dump) = describe_dump() else {
        eprintln!("SKIPPED {test}: investigation-2026-11-16/describe-dump is absent");
        return None;
    };
    Some(
        REAL_INPUTS
            .iter()
            .map(|(api, name, path)| {
                let text = std::fs::read_to_string(dump.join(path))
                    .unwrap_or_else(|e| panic!("reading the describe of {name}: {e}"));
                (*api, *name, text)
            })
            .collect(),
    )
}
