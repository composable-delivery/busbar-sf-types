//! [`filter`]: what it keeps, drops and refuses, on the synthetic describes.

use super::describes::{
    entries, field, filtered, member_names, org_data_in, raw_organization, raw_user, strings, with,
};
use serde_json::{json, Value};
use sf_typegen::sobjects::{filter, FilterError, SObjectApi, SObjectTarget};
use std::collections::BTreeSet;

const REST: SObjectApi = SObjectApi::Rest;
const OURS: SObjectTarget = SObjectTarget::BusbarSfTypes;

fn refusal(raw: &Value, api: SObjectApi) -> FilterError {
    match filter(&raw.to_string(), api, OURS) {
        Ok(kept) => panic!("{} was kept: {:?}", raw["name"], kept.describe.name),
        Err(error) => error,
    }
}

/// `raw_organization()` with `changes` applied to its field `name`.
fn organization_with_field(name: &str, changes: Value) -> Value {
    let mut raw = raw_organization();
    for f in raw["fields"].as_array_mut().expect("fields") {
        if f["name"] == name {
            *f = with(f.take(), changes.clone());
        }
    }
    raw
}

fn field_names(describe: &sf_typegen::sobjects::DescribeSObject) -> BTreeSet<&str> {
    describe.fields.iter().map(|f| f.name.as_str()).collect()
}

#[test]
fn the_synthetic_describe_keeps_every_standard_field_of_the_26_types() {
    let kept = filtered(&raw_organization(), REST);
    assert_eq!(kept.api, REST);
    let names = field_names(&kept.describe);
    for (name, _) in super::describes::ONE_OF_EACH_TYPE {
        assert!(names.contains(name), "{name} was dropped");
    }
    assert!(names.contains("Kind") && names.contains("ParentId"));
    assert_eq!(kept.describe.key_prefix.as_deref(), Some("00D"));
}

#[test]
fn custom_and_namespaced_fields_custom_targets_and_custom_or_unnamed_children_are_dropped() {
    let kept = filtered(&raw_organization(), REST);
    let names = field_names(&kept.describe);
    assert!(!names.contains("Region__c") && !names.contains("ns__Score__c"));
    let dropped: BTreeSet<&str> = kept.dropped.fields.iter().map(String::as_str).collect();
    assert_eq!(dropped, BTreeSet::from(["Region__c", "ns__Score__c"]));

    let parent = kept
        .describe
        .fields
        .iter()
        .find(|f| f.name == "ParentId")
        .expect("ParentId");
    assert_eq!(parent.reference_to, ["Organization"]);
    assert_eq!(
        kept.dropped.reference_targets,
        [("ParentId".to_owned(), "Thing__c".to_owned())]
    );
    let owner = kept
        .describe
        .fields
        .iter()
        .find(|f| f.name == "OwnerId")
        .expect("OwnerId");
    assert_eq!(owner.reference_to, ["User", "Group"]);
    assert!(owner.polymorphic_foreign_key);

    let children: Vec<Option<&str>> = kept
        .describe
        .child_relationships
        .iter()
        .map(|c| c.relationship_name.as_deref())
        .collect();
    assert_eq!(children, [Some("Users")]);
    assert_eq!(kept.dropped.unnamed_child_relationships, 1);
    assert_eq!(kept.dropped.custom_child_relationships, ["Thing__c.Org__c"]);
}

#[test]
fn unrestricted_and_org_valued_picklists_lose_their_values_and_restricted_ones_keep_them() {
    let kept = filtered(&raw_organization(), REST);
    let values = |name: &str| -> Vec<String> {
        kept.describe
            .fields
            .iter()
            .find(|f| f.name == name)
            .map(|f| f.picklist_values.iter().map(|v| v.value.clone()).collect())
            .unwrap_or_else(|| panic!("{name} kept"))
    };
    assert_eq!(values("Status"), ["New", "Active"]);
    assert!(values("Kind").is_empty());
    assert!(values("Tags").is_empty());
    let emptied: BTreeSet<&str> = kept
        .dropped
        .emptied_picklists
        .iter()
        .map(String::as_str)
        .collect();
    assert!(
        emptied.contains("Kind") && emptied.contains("Tags"),
        "{emptied:?}"
    );
    assert!(!emptied.contains("Status"));

    let user = filtered(&raw_user(), REST);
    let user_values = |name: &str| -> usize {
        user.describe
            .fields
            .iter()
            .find(|f| f.name == name)
            .map(|f| f.picklist_values.len())
            .unwrap_or_else(|| panic!("{name} kept"))
    };
    assert_eq!(
        user_values("CurrencyIsoCode"),
        0,
        "an org-valued picklist keeps no value"
    );
    assert_eq!(user_values("TimeZoneSidKey"), 2);
    assert!(user
        .dropped
        .emptied_picklists
        .contains(&"CurrencyIsoCode".to_owned()));
}

#[test]
fn urls_record_types_labels_and_every_default_are_dropped() {
    let kept = filtered(&raw_organization(), REST);
    let written = serde_json::to_value(&kept.describe).expect("serializes");
    let members: BTreeSet<String> = member_names(&written).into_iter().collect();
    for unread in [
        "urls",
        "recordTypeInfos",
        "label",
        "labelPlural",
        "defaultValue",
        "inlineHelpText",
        "active",
        "validFor",
        "deprecatedAndHidden",
    ] {
        assert!(!members.contains(unread), "{unread} survived the filter");
    }
}

#[test]
fn nothing_kept_names_a_host_is_a_record_id_or_contains_a_double_underscore() {
    for raw in [raw_organization(), raw_user()] {
        let kept = filtered(&raw, REST);
        let mut found = Vec::new();
        strings(
            &serde_json::to_value(&kept.describe).expect("serializes"),
            "$",
            &mut found,
        );
        let org_data: Vec<(String, Vec<String>)> = found
            .into_iter()
            .map(|(path, text)| (path, org_data_in(&text)))
            .filter(|(_, words)| !words.is_empty())
            .collect();
        assert!(org_data.is_empty(), "{}: {org_data:?}", raw["name"]);
    }
}

#[test]
fn the_filter_is_idempotent() {
    for raw in [raw_organization(), raw_user()] {
        let once = filtered(&raw, REST);
        let text = serde_json::to_string(&once.describe).expect("serializes");
        let twice = filter(&text, REST, OURS).expect("a filtered describe is kept");
        assert_eq!(twice.describe, once.describe);
        assert_eq!(twice.dropped, Default::default());
        assert_eq!(
            serde_json::to_string(&twice.describe).expect("serializes"),
            text,
            "a second filter writes the same bytes"
        );
    }
}

#[test]
fn text_that_is_not_a_describe_is_refused_as_parse() {
    for raw in [
        json!("not a describe"),
        json!({"name": "Organization"}),
        json!([]),
    ] {
        assert!(
            matches!(refusal(&raw, REST), FilterError::Parse { .. }),
            "{raw}"
        );
    }
    assert!(matches!(
        filter("{", REST, OURS),
        Err(FilterError::Parse { .. })
    ));
}

#[test]
fn a_field_type_outside_the_26_is_refused_and_named_not_mapped_to_text() {
    let raw = organization_with_field("Name", json!({"type": "fancytext"}));
    match refusal(&raw, REST) {
        FilterError::UnknownFieldType {
            object,
            member,
            type_name,
        } => {
            assert_eq!(object, "Organization");
            assert_eq!(member, "fields[3].type");
            assert_eq!(type_name.as_ref().map(|n| n.as_str()), Some("fancytext"));
        }
        other => panic!("refused as {other:?}"),
    }
}

#[test]
fn an_unknown_type_that_is_not_a_describe_type_name_is_not_held() {
    let too_long = "a".repeat(33);
    for text in [
        "MARKER.my.salesforce.com",
        "MARKER-type",
        "MARKER2",
        too_long.as_str(),
    ] {
        let raw = organization_with_field("Name", json!({ "type": text }));
        let error = refusal(&raw, REST);
        match &error {
            FilterError::UnknownFieldType {
                member, type_name, ..
            } => {
                assert_eq!(member, "fields[3].type");
                assert_eq!(type_name, &None, "{text}");
            }
            other => panic!("{text}: refused as {other:?}"),
        }
        assert!(!error.to_string().contains(text), "{error}");
        assert!(!format!("{error:?}").contains(text), "{error:?}");
    }
}

#[test]
fn the_first_unknown_type_in_fields_order_is_named() {
    let mut raw = organization_with_field("Name", json!({"type": "fancytext"}));
    for f in raw["fields"].as_array_mut().expect("fields") {
        if f["name"] == "Website" {
            *f = with(f.take(), json!({"type": "othertext"}));
        }
    }
    assert!(matches!(
        refusal(&raw, REST),
        FilterError::UnknownFieldType { member, .. } if member == "fields[3].type"
    ));
}

#[test]
fn a_parse_refusal_holds_only_line_column_and_category() {
    let marker = "MARKER-acme.my.salesforce.com";
    // A wrong type of member (`custom` is a boolean) on line 3.
    let data = format!("{{\n  \"name\": \"Organization\",\n  \"custom\": \"{marker}\"\n}}");
    // Text that is not JSON, and text that ends early.
    let syntax = format!("{{\"name\": {marker}}}");
    let eof = format!("{{\"name\": \"{marker}");
    for (text, category) in [
        (
            data.as_str(),
            sf_typegen::sobjects::ParseErrorCategory::Data,
        ),
        (
            syntax.as_str(),
            sf_typegen::sobjects::ParseErrorCategory::Syntax,
        ),
        (eof.as_str(), sf_typegen::sobjects::ParseErrorCategory::Eof),
    ] {
        let error = filter(text, REST, OURS).expect_err("refused");
        match &error {
            FilterError::Parse {
                line,
                column,
                category: found,
            } => {
                assert_eq!(*found, category, "{text}");
                assert!(*line >= 1 && *column >= 1, "{line}:{column}");
            }
            other => panic!("{text}: refused as {other:?}"),
        }
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("MARKER"), "{shown}");
        let mut source = std::error::Error::source(&error);
        while let Some(inner) = source {
            assert!(!format!("{inner} {inner:?}").contains("MARKER"));
            source = inner.source();
        }
    }
    let error = filter(&data, REST, OURS).expect_err("refused");
    assert!(
        matches!(error, FilterError::Parse { line: 3, .. }),
        "{error:?}"
    );
}

/// The member path of a step-5 refusal.
fn member_of(error: &FilterError) -> &str {
    match error {
        FilterError::HostInValue { member, .. }
        | FilterError::RecordIdInValue { member, .. }
        | FilterError::NamespacedName { member, .. } => member,
        other => panic!("not a step-5 refusal: {other:?}"),
    }
}

#[test]
fn member_paths_index_the_raw_arrays_before_filtering() {
    // A dropped custom field first moves `Status` from index 5 to 6 in `raw`.
    let mut raw = organization_with_field(
        "Status",
        json!({"picklistValues": entries(&["New", "https://example.invalid"])}),
    );
    let fields = raw["fields"].as_array_mut().expect("fields");
    fields.insert(
        0,
        with(field("First__c", "string"), json!({"custom": true})),
    );
    let error = refusal(&raw, REST);
    assert!(
        matches!(error, FilterError::HostInValue { .. }),
        "{error:?}"
    );
    assert_eq!(member_of(&error), "fields[6].picklistValues[1].value");

    let target = organization_with_field(
        "OwnerId",
        json!({"referenceTo": ["User", "acme.my.salesforce.com"]}),
    );
    assert_eq!(
        member_of(&refusal(&target, REST)),
        "fields[1].referenceTo[1]"
    );

    let mut child = raw_organization();
    child["childRelationships"][0]["childSObject"] = json!("acme.my.salesforce.com");
    assert_eq!(
        member_of(&refusal(&child, REST)),
        "childRelationships[0].childSObject"
    );

    let parent = with(
        raw_organization(),
        json!({"associateParentEntity": "acme.my.salesforce.com"}),
    );
    assert_eq!(member_of(&refusal(&parent, REST)), "associateParentEntity");
}

#[test]
fn each_refusal_comes_before_the_next_in_the_documented_order() {
    // 1 before 2: the field type is unknown and the describe lacks `custom`.
    let mut both = organization_with_field("Name", json!({"type": "fancytext"}));
    both.as_object_mut().expect("an object").remove("custom");
    assert!(matches!(refusal(&both, REST), FilterError::Parse { .. }));

    // 2 before 3: an unknown field type on a custom object.
    let custom_unknown = with(
        organization_with_field("Name", json!({"type": "fancytext"})),
        json!({"custom": true}),
    );
    assert!(matches!(
        refusal(&custom_unknown, REST),
        FilterError::UnknownFieldType { .. }
    ));

    // 3 before 4: an unlisted custom object.
    for unlisted_custom in [
        with(
            raw_organization(),
            json!({"name": "Widget", "custom": true}),
        ),
        with(raw_organization(), json!({"name": "Thing__c"})),
    ] {
        assert!(matches!(
            refusal(&unlisted_custom, REST),
            FilterError::CustomObject { .. }
        ));
    }

    // 4 before 5: an unlisted object that holds a host.
    let unlisted_host = with(
        organization_with_field(
            "Status",
            json!({"picklistValues": entries(&["https://example.invalid"])}),
        ),
        json!({"name": "Widget"}),
    );
    assert!(matches!(
        refusal(&unlisted_host, REST),
        FilterError::Unlisted { .. }
    ));

    // Within 5, the first kept text in `raw` order is named, whatever its check.
    let earlier_namespaced = organization_with_field(
        "Status",
        json!({"picklistValues": entries(&["ns__Value", "https://example.invalid"])}),
    );
    let error = refusal(&earlier_namespaced, REST);
    assert!(
        matches!(error, FilterError::NamespacedName { .. }),
        "{error:?}"
    );
    assert_eq!(member_of(&error), "fields[5].picklistValues[0].value");

    let earlier_field = organization_with_field("OwnerId", json!({"relationshipName": "Owner__r"}));
    let earlier_field = {
        let mut raw = earlier_field;
        for f in raw["fields"].as_array_mut().expect("fields") {
            if f["name"] == "Status" {
                *f = with(
                    f.take(),
                    json!({"picklistValues": entries(&["001000000000001AAA"])}),
                );
            }
        }
        raw
    };
    let error = refusal(&earlier_field, REST);
    assert!(
        matches!(error, FilterError::NamespacedName { .. }),
        "{error:?}"
    );
    assert_eq!(member_of(&error), "fields[1].relationshipName");

    // One text that fails two checks is named by the first: host before `__`.
    let host_and_namespace = organization_with_field(
        "Status",
        json!({"picklistValues": entries(&["ns__x.my.salesforce.com"])}),
    );
    assert!(matches!(
        refusal(&host_and_namespace, REST),
        FilterError::HostInValue { .. }
    ));
}

#[test]
fn an_object_not_listed_for_its_api_is_refused_as_unlisted() {
    let widget = with(raw_organization(), json!({"name": "Widget"}));
    assert!(matches!(
        refusal(&widget, REST),
        FilterError::Unlisted { object, api: SObjectApi::Rest } if object == "Widget"
    ));
    // Listed for the Tooling API, not for REST; and the reverse.
    let request = with(raw_organization(), json!({"name": "PackageInstallRequest"}));
    assert!(matches!(
        refusal(&request, REST),
        FilterError::Unlisted {
            api: SObjectApi::Rest,
            ..
        }
    ));
    assert!(matches!(
        refusal(&raw_organization(), SObjectApi::Tooling),
        FilterError::Unlisted {
            api: SObjectApi::Tooling,
            ..
        }
    ));
}

#[test]
fn a_listed_name_whose_describe_says_custom_is_refused_as_a_custom_object() {
    let custom = with(raw_organization(), json!({"custom": true}));
    assert!(matches!(
        refusal(&custom, REST),
        FilterError::CustomObject { object } if object == "Organization"
    ));
    // A custom name is also unlisted; `CustomObject` (3) comes before `Unlisted` (4).
    let thing = with(
        raw_organization(),
        json!({"name": "Thing__c", "custom": true}),
    );
    assert!(matches!(
        refusal(&thing, REST),
        FilterError::CustomObject { object } if object == "Thing__c"
    ));
}

#[test]
fn a_kept_text_that_names_a_host_is_refused() {
    for host in [
        "https://example.invalid/x",
        "ftp://example.invalid",
        "acme.my.salesforce.com",
        "acme.lightning.force.com",
        "acme.salesforce-sites.com",
        "acme.my.site.com",
    ] {
        let raw =
            organization_with_field("Status", json!({"picklistValues": entries(&["New", host])}));
        match refusal(&raw, REST) {
            FilterError::HostInValue { object, member } => {
                assert_eq!(object, "Organization");
                assert_eq!(member, "fields[5].picklistValues[1].value", "{host}");
                assert!(
                    !member.contains(host),
                    "the member path holds the host: {member}"
                );
            }
            other => panic!("{host}: refused as {other:?}"),
        }
    }
    // A host in a member the filter drops is dropped, not refused.
    let raw = organization_with_field(
        "Website",
        json!({"defaultValue": "https://example.invalid"}),
    );
    assert!(filter(&raw.to_string(), REST, OURS).is_ok());
}

#[test]
fn a_kept_text_that_is_a_record_id_is_refused_and_an_id_shaped_word_is_not() {
    for id in ["001000000000001AAA", "001000000000001"] {
        let raw =
            organization_with_field("Status", json!({"picklistValues": entries(&["New", id])}));
        match refusal(&raw, REST) {
            FilterError::RecordIdInValue { object, member } => {
                assert_eq!(object, "Organization");
                assert_eq!(member, "fields[5].picklistValues[1].value");
                assert!(!member.contains(id));
            }
            other => panic!("{id}: refused as {other:?}"),
        }
    }
    // 15 letters (fewer than five digits), and 18 characters with a wrong checksum.
    for word in ["ABCDEFGHIJKLMNO", "001000000000001ZZZ"] {
        let raw =
            organization_with_field("Status", json!({"picklistValues": entries(&["New", word])}));
        assert!(
            filter(&raw.to_string(), REST, OURS).is_ok(),
            "{word} was refused"
        );
    }
}

#[test]
fn a_kept_name_or_value_with_a_double_underscore_is_refused() {
    let value = organization_with_field(
        "Status",
        json!({"picklistValues": entries(&["New", "ns__Value"])}),
    );
    let relationship = organization_with_field("OwnerId", json!({"relationshipName": "Owner__r"}));
    for (raw, path) in [
        (value, "fields[5].picklistValues[1].value"),
        (relationship, "fields[1].relationshipName"),
    ] {
        match refusal(&raw, REST) {
            FilterError::NamespacedName { object, member } => {
                assert_eq!(object, "Organization");
                assert_eq!(member, path);
            }
            other => panic!("refused as {other:?}"),
        }
    }
}

#[test]
fn no_refusal_holds_the_refused_text() {
    let host = "secret-host.my.salesforce.com";
    let raw = organization_with_field("Status", json!({"picklistValues": entries(&[host])}));
    let error = refusal(&raw, REST);
    assert!(!error.to_string().contains(host));
    assert!(!format!("{error:?}").contains(host));
}

#[test]
fn for_a_dependent_crate_custom_schema_is_kept_and_org_data_still_refused() {
    let dependent = SObjectTarget::DependentCrate;
    let kept = filter(&raw_organization().to_string(), REST, dependent).expect("kept");
    let names = field_names(&kept.describe);
    assert!(names.contains("Region__c") && names.contains("ns__Score__c"));
    let parent = kept
        .describe
        .fields
        .iter()
        .find(|f| f.name == "ParentId")
        .expect("ParentId");
    assert_eq!(parent.reference_to, ["Organization", "Thing__c"]);
    assert!(kept
        .describe
        .child_relationships
        .iter()
        .any(|c| c.relationship_name.as_deref() == Some("Things__r")));
    assert_eq!(kept.dropped.unnamed_child_relationships, 1);
    assert!(kept.dropped.fields.is_empty());

    let widget = with(
        raw_organization(),
        json!({"name": "Widget__c", "custom": true}),
    );
    assert!(filter(&widget.to_string(), REST, dependent).is_ok());

    let written = serde_json::to_value(&kept.describe).expect("serializes");
    assert!(!member_names(&written)
        .iter()
        .any(|m| m == "urls" || m == "defaultValue"));

    let host = organization_with_field(
        "Status",
        json!({"picklistValues": entries(&["https://example.invalid"])}),
    );
    assert!(matches!(
        filter(&host.to_string(), REST, dependent),
        Err(FilterError::HostInValue { .. })
    ));
}

#[test]
fn a_field_without_optional_members_reads() {
    // A describe of an older release lacks `encrypted` and the reference members.
    let mut bare = field("Plain", "string");
    if let Some(members) = bare.as_object_mut() {
        for optional in [
            "encrypted",
            "referenceTo",
            "relationshipName",
            "picklistValues",
        ] {
            members.remove(optional);
        }
    }
    let mut raw = raw_user();
    raw["fields"].as_array_mut().expect("fields").push(bare);
    assert!(field_names(&filtered(&raw, REST).describe).contains("Plain"));
}
