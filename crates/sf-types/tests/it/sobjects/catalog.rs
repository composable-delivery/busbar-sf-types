//! [`catalog()`], [`SObjectCatalog`] and the lookups of [`SObjectDescriptor`].
//!
//! The lookups are checked over every object compiled in, so they hold for the exemplar and
//! for each generated object alike.

use busbar_sf_types::record_id::KeyPrefix;
use busbar_sf_types::sobjects::{catalog, FieldType, SObjectApi, SObjectDescriptor};
use std::collections::BTreeSet;

fn objects() -> &'static [&'static SObjectDescriptor] {
    catalog().objects()
}

#[test]
fn the_source_is_api_version_68() {
    assert_eq!(catalog().source().api_version, "68.0");
}

#[test]
fn the_objects_are_ordered_by_api_then_api_name_and_unique() {
    let keys: Vec<(SObjectApi, &str)> = objects().iter().map(|o| (o.api, o.api_name)).collect();
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(keys, sorted);
}

#[test]
fn object_finds_each_object_by_its_api_and_exact_name_only() {
    for object in objects() {
        let found = catalog().object(object.api, object.api_name);
        assert!(
            found.is_some_and(|found| std::ptr::eq(found, *object)),
            "{}",
            object.api_name
        );
        let lower = object.api_name.to_lowercase();
        if lower != object.api_name {
            assert!(catalog().object(object.api, &lower).is_none(), "{lower}");
        }
        let other = match object.api {
            SObjectApi::Rest => SObjectApi::Tooling,
            _ => SObjectApi::Rest,
        };
        let twin = objects()
            .iter()
            .any(|o| o.api == other && o.api_name == object.api_name);
        assert_eq!(catalog().object(other, object.api_name).is_some(), twin);
    }
    assert!(catalog().object(SObjectApi::Rest, "NoSuchObject").is_none());
    assert!(catalog().object(SObjectApi::Rest, "").is_none());
}

#[test]
fn objects_with_key_prefix_lists_exactly_the_objects_with_that_prefix() {
    let prefixes: BTreeSet<KeyPrefix> = objects().iter().filter_map(|o| o.key_prefix).collect();
    for prefix in &prefixes {
        let found: Vec<&str> = catalog()
            .objects_with_key_prefix(*prefix)
            .iter()
            .map(|o| o.api_name)
            .collect();
        let expected: Vec<&str> = objects()
            .iter()
            .filter(|o| o.key_prefix == Some(*prefix))
            .map(|o| o.api_name)
            .collect();
        assert_eq!(found, expected, "{prefix}");
    }
    let unused = KeyPrefix::from_static("zz9");
    assert!(!prefixes.contains(&unused));
    assert!(catalog().objects_with_key_prefix(unused).is_empty());
}

#[test]
fn field_finds_each_field_by_its_exact_api_name_only() {
    for object in objects() {
        for field in object.fields {
            let found = object.field(field.api_name);
            assert!(
                found.is_some_and(|found| std::ptr::eq(found, field)),
                "{}.{}",
                object.api_name,
                field.api_name
            );
            let upper = field.api_name.to_uppercase();
            if upper != field.api_name {
                assert!(
                    object.field(&upper).is_none(),
                    "{}.{upper}",
                    object.api_name
                );
            }
        }
        assert!(object.field("NoSuchField").is_none());
        assert!(object.field("").is_none());
    }
}

#[test]
fn child_relationship_finds_each_named_relationship_exactly() {
    for object in objects() {
        for relationship in object.child_relationships {
            let found = object.child_relationship(relationship.relationship_name);
            assert!(
                found.is_some_and(|found| std::ptr::eq(found, relationship)),
                "{}.{}",
                object.api_name,
                relationship.relationship_name
            );
        }
        assert!(object.child_relationship("NoSuchRelationship").is_none());
    }
}

#[test]
fn every_descriptor_states_only_facts_of_standard_schema() {
    for object in objects() {
        let names: Vec<&str> = object.fields.iter().map(|f| f.api_name).collect();
        let unique: BTreeSet<&str> = names.iter().copied().collect();
        assert_eq!(
            names.len(),
            unique.len(),
            "{}: a field is listed twice",
            object.api_name
        );
        let relationships: Vec<&str> = object
            .child_relationships
            .iter()
            .map(|r| r.relationship_name)
            .collect();
        let mut sorted = relationships.clone();
        sorted.sort_unstable();
        assert_eq!(
            relationships, sorted,
            "{}: child relationships are ordered by name",
            object.api_name
        );
        assert!(
            object.feature.starts_with("sobject-") && object.module.starts_with("sobjects::"),
            "{}: {} {}",
            object.api_name,
            object.feature,
            object.module
        );
        assert!(!object.api_name.contains("__"), "{}", object.api_name);
        for field in object.fields {
            let path = format!("{}.{}", object.api_name, field.api_name);
            assert!(!field.api_name.contains("__"), "{path}");
            assert!(
                field.reference_to.iter().all(|t| !t.contains("__")),
                "{path}"
            );
            assert!(
                field.picklist_values.iter().all(|v| !v.contains("__")),
                "{path}"
            );
            // The describe is the fact: a reference states its targets, and a field of another
            // type may name targets too (`ApexTrigger.EntityDefinitionId`), recorded as given.
            if field.field_type == FieldType::Reference {
                assert!(
                    !field.reference_to.is_empty(),
                    "{path}: a reference states its targets"
                );
            }
            assert_eq!(
                field.supplied_at_send,
                field.secret && field.createable,
                "{path}: supplied at send is a createable secret"
            );
            if field.field_type == FieldType::EncryptedString {
                assert!(field.secret, "{path}: an encryptedstring field is secret");
            }
            if !field.picklist_values.is_empty() {
                assert!(
                    field.restricted_picklist,
                    "{path}: only a restricted picklist keeps its values"
                );
            }
        }
        for relationship in object.child_relationships {
            assert!(!relationship.child_sobject.contains("__"));
            assert!(!relationship.field.contains("__"));
            assert!(!relationship.relationship_name.is_empty());
        }
    }
}

#[cfg(feature = "sobject-permission-set-assignment")]
#[test]
fn the_permission_set_assignment_record_is_in_the_catalog_and_its_lookups_hold() {
    use busbar_sf_types::sobjects::permission_set_assignment::PermissionSetAssignment;
    use busbar_sf_types::sobjects::Record;
    let descriptor = <PermissionSetAssignment as Record>::DESCRIPTOR;

    let found = catalog().object(SObjectApi::Rest, "PermissionSetAssignment");
    assert!(found.is_some_and(|o| std::ptr::eq(o, descriptor)));
    assert!(catalog()
        .object(SObjectApi::Tooling, "PermissionSetAssignment")
        .is_none());
    let by_prefix = catalog().objects_with_key_prefix(KeyPrefix::from_static("0Pa"));
    assert_eq!(
        by_prefix.iter().map(|o| o.api_name).collect::<Vec<_>>(),
        ["PermissionSetAssignment"]
    );
    let expiration = descriptor.field("ExpirationDate");
    assert!(expiration.is_some_and(|field| field.updateable));
    assert!(descriptor.child_relationship("Assignments").is_none());
}

#[cfg(feature = "sobject-apex-trigger")]
#[test]
fn a_text_field_that_names_a_target_keeps_its_type_and_its_targets_as_described() {
    use busbar_sf_types::sobjects::apex_trigger::{ApexTrigger, ApexTriggerField};
    use busbar_sf_types::sobjects::RecordField;
    let field = ApexTriggerField::EntityDefinitionId.descriptor();
    assert_eq!(field.field_type, FieldType::String);
    assert_eq!(field.reference_to, ["EntityDefinition"]);
    assert_eq!(field.relationship_name, Some("EntityDefinition"));
    // The record keeps the describe type: text, not a record ID.
    fn text(record: &ApexTrigger) -> &Option<String> {
        &record.entity_definition_id
    }
    let _ = text;
}

#[test]
fn the_catalog_states_its_snapshot_and_each_object_its_described_capabilities() {
    let source = catalog().source();
    assert!(!source.api_version.is_empty());
    for object in objects() {
        // A field the snapshot does not describe as createable is never supplied at send.
        for field in object.fields {
            assert!(
                !field.supplied_at_send || field.createable,
                "{}",
                field.api_name
            );
        }
    }
}
