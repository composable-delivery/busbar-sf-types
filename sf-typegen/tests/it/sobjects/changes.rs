//! [`SObjectChanges`]: the changes report between two synthetic snapshots.

use super::describes::{filtered, raw_organization, raw_user};
use sf_typegen::sobjects::{
    Compatibility, DescribeFieldType, DescribeSObject, FieldChange, FieldFlag, NewFieldRole,
    SObjectApi, SObjectChanges,
};
use std::collections::BTreeSet;

const REST: SObjectApi = SObjectApi::Rest;

fn old_snapshot() -> Vec<(SObjectApi, DescribeSObject)> {
    vec![
        (REST, filtered(&raw_organization(), REST).describe),
        (REST, filtered(&raw_user(), REST).describe),
    ]
}

/// The older snapshot with one change of each kind to `Organization`, and `User` removed.
fn new_snapshot() -> Vec<(SObjectApi, DescribeSObject)> {
    let mut organization = filtered(&raw_organization(), REST).describe;
    organization.fields.retain(|f| f.name != "Notes");
    let mut added = organization
        .fields
        .iter()
        .find(|f| f.name == "Name")
        .cloned()
        .expect("Name");
    added.name = "Nickname".to_owned();
    organization.fields.push(added);
    for f in &mut organization.fields {
        match f.name.as_str() {
            "Count" => f.field_type = DescribeFieldType::Long,
            "Website" => f.createable = false,
            "Email" => f.filterable = !f.filterable,
            "Status" => {
                f.picklist_values.retain(|v| v.value != "New");
                f.picklist_values
                    .push(sf_typegen::sobjects::DescribePicklistValue {
                        value: "Archived".to_owned(),
                    });
            }
            "OwnerId" => {
                f.reference_to.retain(|t| t != "Group");
                f.reference_to.push("Queue".to_owned());
            }
            _ => {}
        }
    }
    organization.child_relationships.clear();
    organization
        .child_relationships
        .push(sf_typegen::sobjects::DescribeChildRelationship {
            relationship_name: Some("Members".to_owned()),
            child_sobject: "User".to_owned(),
            field: "OrganizationId".to_owned(),
            cascade_delete: false,
            restricted_delete: false,
        });
    vec![(REST, organization)]
}

fn expected_changes() -> BTreeSet<String> {
    [
        FieldChange::FieldAdded {
            field: "Nickname".to_owned(),
        },
        FieldChange::FieldRemoved {
            field: "Notes".to_owned(),
        },
        FieldChange::TypeChanged {
            field: "Count".to_owned(),
            from: DescribeFieldType::Int,
            to: DescribeFieldType::Long,
        },
        FieldChange::FlagChanged {
            field: "Website".to_owned(),
            flag: FieldFlag::Createable,
            now: false,
            new_before: NewFieldRole::Optional,
            new_after: NewFieldRole::Absent,
        },
        FieldChange::FlagChanged {
            field: "Email".to_owned(),
            flag: FieldFlag::Filterable,
            now: false,
            new_before: NewFieldRole::Optional,
            new_after: NewFieldRole::Optional,
        },
        FieldChange::PicklistValueAdded {
            field: "Status".to_owned(),
            value: "Archived".to_owned(),
        },
        FieldChange::PicklistValueRemoved {
            field: "Status".to_owned(),
            value: "New".to_owned(),
        },
        FieldChange::ReferenceTargetAdded {
            field: "OwnerId".to_owned(),
            target: "Queue".to_owned(),
        },
        FieldChange::ReferenceTargetRemoved {
            field: "OwnerId".to_owned(),
            target: "Group".to_owned(),
        },
        FieldChange::ChildRelationshipAdded {
            relationship_name: "Members".to_owned(),
        },
        FieldChange::ChildRelationshipRemoved {
            relationship_name: "Users".to_owned(),
        },
    ]
    .iter()
    .map(|c| format!("{c:?}"))
    .collect()
}

#[test]
fn compare_lists_each_added_removed_and_changed_member() {
    let changes = SObjectChanges::compare(&old_snapshot(), &new_snapshot());
    assert_eq!(changes.added_objects, []);
    assert_eq!(changes.removed_objects, [(REST, "User".to_owned())]);
    assert_eq!(changes.objects.len(), 1);
    let organization = &changes.objects[0];
    assert_eq!(
        (organization.api, organization.api_name.as_str()),
        (REST, "Organization")
    );
    let found: BTreeSet<String> = organization
        .changes
        .iter()
        .map(|c| format!("{c:?}"))
        .collect();
    assert_eq!(found, expected_changes());

    let reverse = SObjectChanges::compare(&new_snapshot(), &old_snapshot());
    assert_eq!(reverse.added_objects, [(REST, "User".to_owned())]);
    assert!(reverse.removed_objects.is_empty());
}

#[test]
fn identical_snapshots_have_no_change() {
    let changes = SObjectChanges::compare(&old_snapshot(), &old_snapshot());
    assert_eq!(changes, SObjectChanges::default());
    assert!(!changes.is_breaking());
}

#[test]
fn each_change_has_its_documented_compatibility() {
    let field = || "F".to_owned();
    let cases = [
        (
            FieldChange::FieldAdded { field: field() },
            Compatibility::Additive,
        ),
        (
            FieldChange::FieldRemoved { field: field() },
            Compatibility::Breaking,
        ),
        (
            FieldChange::TypeChanged {
                field: field(),
                from: DescribeFieldType::Int,
                to: DescribeFieldType::Long,
            },
            Compatibility::Breaking,
        ),
        (
            FieldChange::FlagChanged {
                field: field(),
                flag: FieldFlag::Createable,
                now: false,
                new_before: NewFieldRole::Optional,
                new_after: NewFieldRole::Absent,
            },
            Compatibility::Breaking,
        ),
        (
            FieldChange::FlagChanged {
                field: field(),
                flag: FieldFlag::Filterable,
                now: false,
                new_before: NewFieldRole::Optional,
                new_after: NewFieldRole::Optional,
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::FlagChanged {
                field: field(),
                flag: FieldFlag::Updateable,
                now: true,
                new_before: NewFieldRole::Optional,
                new_after: NewFieldRole::Optional,
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::PicklistValueAdded {
                field: field(),
                value: "V".to_owned(),
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::PicklistValueRemoved {
                field: field(),
                value: "V".to_owned(),
            },
            Compatibility::Breaking,
        ),
        (
            FieldChange::ReferenceTargetAdded {
                field: field(),
                target: "T".to_owned(),
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::ReferenceTargetRemoved {
                field: field(),
                target: "T".to_owned(),
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::ChildRelationshipAdded {
                relationship_name: "R".to_owned(),
            },
            Compatibility::Additive,
        ),
        (
            FieldChange::ChildRelationshipRemoved {
                relationship_name: "R".to_owned(),
            },
            Compatibility::Breaking,
        ),
    ];
    for (change, compatibility) in cases {
        assert_eq!(change.compatibility(), compatibility, "{change:?}");
    }
}

#[test]
fn a_removed_object_or_a_breaking_field_change_makes_the_report_breaking() {
    assert!(SObjectChanges::compare(&old_snapshot(), &new_snapshot()).is_breaking());
    let mut only_added = old_snapshot();
    only_added[0]
        .1
        .child_relationships
        .push(sf_typegen::sobjects::DescribeChildRelationship {
            relationship_name: Some("Members".to_owned()),
            child_sobject: "User".to_owned(),
            field: "OrganizationId".to_owned(),
            cascade_delete: false,
            restricted_delete: false,
        });
    let additive = SObjectChanges::compare(&old_snapshot(), &only_added);
    assert_eq!(additive.objects.len(), 1);
    assert!(!additive.is_breaking());
}

#[test]
fn the_changes_of_an_object_are_ordered_by_field_name() {
    let changes = SObjectChanges::compare(&old_snapshot(), &new_snapshot());
    let names: Vec<String> = changes.objects[0]
        .changes
        .iter()
        .filter_map(|c| match c {
            FieldChange::FieldAdded { field }
            | FieldChange::FieldRemoved { field }
            | FieldChange::TypeChanged { field, .. }
            | FieldChange::FlagChanged { field, .. }
            | FieldChange::PicklistValueAdded { field, .. }
            | FieldChange::PicklistValueRemoved { field, .. }
            | FieldChange::ReferenceTargetAdded { field, .. }
            | FieldChange::ReferenceTargetRemoved { field, .. } => Some(field.clone()),
            _ => None,
        })
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
}

fn flag(before: NewFieldRole, after: NewFieldRole) -> FieldChange {
    FieldChange::FlagChanged {
        field: "F".to_owned(),
        flag: FieldFlag::Nillable,
        now: true,
        new_before: before,
        new_after: after,
    }
}

#[test]
fn a_flag_change_is_breaking_exactly_when_the_role_changes_other_than_absent_to_optional() {
    use NewFieldRole::{Absent, Optional, Required};
    for (before, after, compatibility) in [
        (Absent, Absent, Compatibility::Additive),
        (Optional, Optional, Compatibility::Additive),
        (Required, Required, Compatibility::Additive),
        (Absent, Optional, Compatibility::Additive),
        (Absent, Required, Compatibility::Breaking),
        (Optional, Absent, Compatibility::Breaking),
        (Optional, Required, Compatibility::Breaking),
        (Required, Absent, Compatibility::Breaking),
        (Required, Optional, Compatibility::Breaking),
    ] {
        // Decided from the roles alone: the flag and its value do not matter.
        for flag_name in [
            FieldFlag::Nillable,
            FieldFlag::Createable,
            FieldFlag::DefaultedOnCreate,
            FieldFlag::Updateable,
            FieldFlag::Filterable,
        ] {
            for now in [false, true] {
                let change = FieldChange::FlagChanged {
                    field: "F".to_owned(),
                    flag: flag_name,
                    now,
                    new_before: before,
                    new_after: after,
                };
                assert_eq!(change.compatibility(), compatibility, "{change:?}");
            }
        }
    }
}

#[test]
fn compare_gives_each_flag_change_the_roles_of_the_whole_describes() {
    let old = vec![(REST, filtered(&raw_organization(), REST).describe)];
    let mut organization = filtered(&raw_organization(), REST).describe;
    for f in &mut organization.fields {
        match f.name.as_str() {
            // Not nillable, createable, not defaulted: required, and now optional.
            "Name" => f.nillable = true,
            // A createable secret is absent from `New…` before and after.
            "Token" => f.createable = false,
            _ => {}
        }
    }
    let changes = SObjectChanges::compare(&old, &[(REST, organization)]);
    let found: BTreeSet<String> = changes.objects[0]
        .changes
        .iter()
        .map(|c| format!("{c:?}"))
        .collect();
    let expected: BTreeSet<String> = [
        FieldChange::FlagChanged {
            field: "Name".to_owned(),
            flag: FieldFlag::Nillable,
            now: true,
            new_before: NewFieldRole::Required,
            new_after: NewFieldRole::Optional,
        },
        FieldChange::FlagChanged {
            field: "Token".to_owned(),
            flag: FieldFlag::Createable,
            now: false,
            new_before: NewFieldRole::Absent,
            new_after: NewFieldRole::Absent,
        },
    ]
    .iter()
    .map(|c| format!("{c:?}"))
    .collect();
    assert_eq!(found, expected);
    assert!(changes.is_breaking());
}

#[test]
fn the_flag_serializes_as_the_describe_member_name() {
    for (flag_name, text) in [
        (FieldFlag::Nillable, "nillable"),
        (FieldFlag::Createable, "createable"),
        (FieldFlag::DefaultedOnCreate, "defaultedOnCreate"),
        (FieldFlag::Updateable, "updateable"),
        (FieldFlag::Filterable, "filterable"),
    ] {
        assert_eq!(
            serde_json::to_value(flag_name).expect("writes"),
            serde_json::json!(text)
        );
    }
}

#[test]
fn each_change_writes_its_documented_line() {
    let s = ToOwned::to_owned;
    for (change, line) in [
        (FieldChange::FieldAdded { field: s("F") }, "field `F` added"),
        (
            FieldChange::FieldRemoved { field: s("F") },
            "field `F` removed",
        ),
        (
            FieldChange::TypeChanged {
                field: s("F"),
                from: DescribeFieldType::Int,
                to: DescribeFieldType::Long,
            },
            "field `F` type `int` to `long`",
        ),
        (
            FieldChange::TypeChanged {
                field: s("F"),
                from: DescribeFieldType::DateTime,
                to: DescribeFieldType::EncryptedString,
            },
            "field `F` type `datetime` to `encryptedstring`",
        ),
        (
            FieldChange::FlagChanged {
                field: s("F"),
                flag: FieldFlag::Createable,
                now: false,
                new_before: NewFieldRole::Optional,
                new_after: NewFieldRole::Absent,
            },
            "field `F` `createable` now `false`",
        ),
        (
            FieldChange::FlagChanged {
                field: s("F"),
                flag: FieldFlag::DefaultedOnCreate,
                now: true,
                new_before: NewFieldRole::Required,
                new_after: NewFieldRole::Optional,
            },
            "field `F` `defaultedOnCreate` now `true`",
        ),
        (
            FieldChange::PicklistValueAdded {
                field: s("F"),
                value: s("V"),
            },
            "field `F` value `V` added",
        ),
        (
            FieldChange::PicklistValueRemoved {
                field: s("F"),
                value: s("V"),
            },
            "field `F` value `V` removed",
        ),
        (
            FieldChange::ReferenceTargetAdded {
                field: s("F"),
                target: s("T"),
            },
            "field `F` target `T` added",
        ),
        (
            FieldChange::ReferenceTargetRemoved {
                field: s("F"),
                target: s("T"),
            },
            "field `F` target `T` removed",
        ),
        (
            FieldChange::ChildRelationshipAdded {
                relationship_name: s("R"),
            },
            "child relationship `R` added",
        ),
        (
            FieldChange::ChildRelationshipRemoved {
                relationship_name: s("R"),
            },
            "child relationship `R` removed",
        ),
    ] {
        assert_eq!(change.to_string(), line);
    }
}

#[test]
fn is_breaking_follows_removed_objects_and_breaking_changes_only() {
    let object = |changes| sf_typegen::sobjects::ObjectChanges {
        api: REST,
        api_name: "Organization".to_owned(),
        changes,
    };
    let added = SObjectChanges {
        added_objects: vec![(REST, "User".to_owned())],
        ..SObjectChanges::default()
    };
    assert!(!added.is_breaking());
    let removed = SObjectChanges {
        removed_objects: vec![(REST, "User".to_owned())],
        ..SObjectChanges::default()
    };
    assert!(removed.is_breaking());
    let additive = SObjectChanges {
        objects: vec![object(vec![flag(
            NewFieldRole::Absent,
            NewFieldRole::Optional,
        )])],
        ..SObjectChanges::default()
    };
    assert!(!additive.is_breaking());
    let breaking = SObjectChanges {
        objects: vec![object(vec![
            flag(NewFieldRole::Absent, NewFieldRole::Optional),
            flag(NewFieldRole::Optional, NewFieldRole::Required),
        ])],
        ..SObjectChanges::default()
    };
    assert!(breaking.is_breaking());
}

#[test]
fn the_markdown_is_the_documented_text() {
    assert_eq!(
        SObjectChanges::default().to_markdown("68.0", "69.0"),
        "# sObject changes, API 68.0 to 69.0\n\nBreaking: no"
    );
    let report = SObjectChanges {
        added_objects: vec![(SObjectApi::Tooling, "PackageInstallRequest".to_owned())],
        removed_objects: vec![(REST, "User".to_owned())],
        objects: vec![sf_typegen::sobjects::ObjectChanges {
            api: REST,
            api_name: "Organization".to_owned(),
            changes: vec![
                FieldChange::FieldAdded {
                    field: "Nickname".to_owned(),
                },
                flag(NewFieldRole::Optional, NewFieldRole::Required),
            ],
        }],
    };
    assert_eq!(
        report.to_markdown("68.0", "69.0"),
        "# sObject changes, API 68.0 to 69.0\n\
         \n\
         Breaking: yes\n\
         \n\
         ## Added objects\n\
         - tooling PackageInstallRequest\n\
         \n\
         ## Removed objects\n\
         - **breaking** rest User\n\
         \n\
         ## rest Organization\n\
         - additive field `Nickname` added\n\
         - **breaking** field `F` `nillable` now `true`"
    );
    let only_added = SObjectChanges {
        added_objects: vec![(REST, "User".to_owned())],
        ..SObjectChanges::default()
    };
    assert_eq!(
        only_added.to_markdown("68.0", "69.0"),
        "# sObject changes, API 68.0 to 69.0\n\nBreaking: no\n\n## Added objects\n- rest User"
    );
}

#[test]
fn the_markdown_names_both_versions_each_object_and_each_change_with_its_compatibility() {
    let changes = SObjectChanges::compare(&old_snapshot(), &new_snapshot());
    let markdown = changes.to_markdown("68.0", "69.0");
    let first = markdown.lines().next().unwrap_or_default();
    assert!(first.contains("68.0") && first.contains("69.0"), "{first}");
    assert!(
        markdown
            .lines()
            .any(|l| l.starts_with('#') && l.contains("Organization")),
        "{markdown}"
    );
    assert!(markdown.contains("User"), "the removed object is named");
    for name in [
        "Nickname", "Notes", "Count", "Website", "Email", "Archived", "Queue", "Members",
    ] {
        let line = markdown
            .lines()
            .find(|l| l.contains(name))
            .unwrap_or_else(|| panic!("{name} is not in the report:\n{markdown}"));
        let lower = line.to_lowercase();
        assert!(
            lower.contains("breaking") || lower.contains("additive"),
            "{name}: {line}"
        );
    }
}
