//! [`SObjectGenerationError::InapplicableListEntry`]: an entry of `SECRET_FIELDS`,
//! `VALUE_TYPE_FIELDS` or `ORG_VALUED_PICKLISTS` that applies to no generated field stops
//! [`SObjectGeneration::read`].
//!
//! The lists are constants, so each fixture is a committed describe changed in one fact so
//! that one committed entry no longer applies. `UnlistedObject` cannot be produced by any
//! input; it is pinned by the gate that every entry names a listed object.

use super::describes::{committed_inputs, real_inputs, write_describe_dir};
use serde_json::{json, Value};
use sf_typegen::categories::SOBJECTS;
use sf_typegen::sobjects::{
    filter, DescribeSObject, InapplicableReason, SObjectApi, SObjectGeneration,
    SObjectGenerationError, SObjectTarget, StatedList, ORG_VALUED_PICKLISTS, SECRET_FIELDS,
    VALUE_TYPE_FIELDS,
};

/// `read` over `objects`, written as a describe directory.
fn read(
    objects: &[(SObjectApi, DescribeSObject)],
) -> Result<SObjectGeneration, SObjectGenerationError> {
    let dir = tempfile::tempdir().expect("a directory");
    let refs: Vec<(SObjectApi, &DescribeSObject)> = objects.iter().map(|(a, d)| (*a, d)).collect();
    write_describe_dir(dir.path(), &refs);
    let names: Vec<(SObjectApi, sf_typegen::sobjects::SObjectName)> = objects
        .iter()
        .map(|(api, d)| {
            let name: sf_typegen::sobjects::SObjectName =
                d.name.parse().expect("an sObject API name");
            (*api, name)
        })
        .collect();
    SObjectGeneration::read(dir.path(), names, SObjectTarget::BusbarSfTypes)
}

/// The committed describe of `object`.
fn committed(object: &str) -> (SObjectApi, DescribeSObject) {
    committed_inputs()
        .into_iter()
        .find(|(_, d)| d.name == object)
        .unwrap_or_else(|| panic!("{object} is not committed"))
}

/// The committed describe of `object` with `change` applied to its JSON form.
fn changed(object: &str, change: impl FnOnce(&mut Vec<Value>)) -> (SObjectApi, DescribeSObject) {
    let (api, describe) = committed(object);
    let mut value = serde_json::to_value(&describe).expect("serializes");
    change(value["fields"].as_array_mut().expect("fields"));
    (
        api,
        serde_json::from_value(value).expect("still a describe"),
    )
}

fn without(field: &'static str) -> impl FnOnce(&mut Vec<Value>) {
    move |fields| fields.retain(|f| f["name"] != field)
}

fn set(field: &'static str, changes: Value) -> impl FnOnce(&mut Vec<Value>) {
    move |fields| {
        for f in fields.iter_mut().filter(|f| f["name"] == field) {
            if let (Some(f), Value::Object(changes)) = (f.as_object_mut(), changes.clone()) {
                f.extend(changes);
            }
        }
    }
}

/// `read` of `input` returns exactly the one inapplicable entry.
fn refused(
    input: (SObjectApi, DescribeSObject),
    list: StatedList,
    object: &str,
    field: &str,
    reason: InapplicableReason,
) {
    match read(&[input]) {
        Err(SObjectGenerationError::InapplicableListEntry {
            list: l,
            object: o,
            field: f,
            reason: r,
        }) => {
            assert_eq!(
                (l, o.as_str(), f.as_str(), r),
                (list, object, field, reason)
            );
            let message = SObjectGenerationError::InapplicableListEntry {
                list,
                object: o.clone(),
                field: f.clone(),
                reason,
            }
            .to_string();
            assert!(
                message.contains(&list.to_string())
                    && message.contains(&format!("{object}.{field}"))
                    && message.contains(&reason.to_string()),
                "{message}"
            );
        }
        Err(other) => panic!("{list} {object}.{field}: {other}, not {reason:?}"),
        Ok(_) => panic!("{list} {object}.{field}: read accepted an entry that is {reason:?}"),
    }
}

#[test]
fn a_secret_entry_whose_field_is_not_described_stops_the_read() {
    refused(
        changed("ScratchOrgInfo", without("AuthCode")),
        StatedList::SecretFields,
        "ScratchOrgInfo",
        "AuthCode",
        InapplicableReason::FieldNotDescribed,
    );
}

#[test]
fn a_value_type_entry_whose_field_is_not_described_stops_the_read() {
    refused(
        changed("ScratchOrgInfo", without("OrgName")),
        StatedList::ValueTypeFields,
        "ScratchOrgInfo",
        "OrgName",
        InapplicableReason::FieldNotDescribed,
    );
}

#[test]
fn a_new_only_entry_on_a_field_that_is_not_createable_stops_the_read() {
    refused(
        changed(
            "ScratchOrgInfo",
            set("OrgName", json!({"createable": false})),
        ),
        StatedList::ValueTypeFields,
        "ScratchOrgInfo",
        "OrgName",
        InapplicableReason::NotCreateable,
    );
}

#[test]
fn a_value_type_that_cannot_hold_the_describe_type_stops_the_read() {
    refused(
        changed(
            "ScratchOrgInfo",
            set(
                "DurationDays",
                json!({"type": "boolean", "soapType": "xsd:boolean"}),
            ),
        ),
        StatedList::ValueTypeFields,
        "ScratchOrgInfo",
        "DurationDays",
        InapplicableReason::DescribeTypeNotAccepted,
    );
}

#[test]
fn an_org_valued_entry_whose_field_is_not_described_stops_the_read() {
    refused(
        changed("User", without("CurrencyIsoCode")),
        StatedList::OrgValuedPicklists,
        "User",
        "CurrencyIsoCode",
        InapplicableReason::FieldNotDescribed,
    );
}

#[test]
fn an_org_valued_entry_on_a_picklist_that_is_not_restricted_stops_the_read() {
    refused(
        changed(
            "User",
            set("CurrencyIsoCode", json!({"restrictedPicklist": false})),
        ),
        StatedList::OrgValuedPicklists,
        "User",
        "CurrencyIsoCode",
        InapplicableReason::NotRestrictedPicklist,
    );
}

#[test]
fn every_entry_of_every_stated_list_names_a_listed_object() {
    let listed = |object: &str| SOBJECTS.iter().any(|l| l.api_name == object);
    let entries = SECRET_FIELDS
        .iter()
        .map(|e| (StatedList::SecretFields, e.object, e.field))
        .chain(
            VALUE_TYPE_FIELDS
                .iter()
                .map(|e| (StatedList::ValueTypeFields, e.object, e.field)),
        )
        .chain(
            ORG_VALUED_PICKLISTS
                .iter()
                .map(|e| (StatedList::OrgValuedPicklists, e.object, e.field)),
        );
    for (list, object, field) in entries {
        assert!(listed(object), "{list} {object}.{field}: UnlistedObject");
    }
}

#[test]
fn a_run_over_other_objects_does_not_check_their_entries() {
    // One object at a time: the entries of every other object are not checked.
    for input in committed_inputs() {
        let name = input.1.name.clone();
        read(&[input]).unwrap_or_else(|e| panic!("a read of {name} alone: {e}"));
    }
    // A run without `ScratchOrgInfo`, which most entries name, passes.
    read(&[committed("User"), committed("PermissionSet")]).expect("a run without ScratchOrgInfo");
}

#[test]
fn no_committed_entry_is_inapplicable_in_a_full_read() {
    read(&committed_inputs()).unwrap_or_else(|e| panic!("the committed describes: {e}"));
}

#[test]
fn no_committed_entry_is_inapplicable_to_the_real_describes() {
    let Some(inputs) = real_inputs("no_committed_entry_is_inapplicable_to_the_real_describes")
    else {
        return;
    };
    let filtered: Vec<(SObjectApi, DescribeSObject)> = inputs
        .into_iter()
        .map(|(api, name, raw)| {
            let kept = filter(&raw, api, SObjectTarget::BusbarSfTypes)
                .unwrap_or_else(|e| panic!("the filter refused {name}: {e}"));
            (api, kept.describe)
        })
        .collect();
    read(&filtered).unwrap_or_else(|e| panic!("the real describes: {e}"));
}
