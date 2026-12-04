//! `references::*` and `children::*`, as `busbar_sf_types::sobjects::{Reference, Children}`
//! state them, on the committed describes.

use super::committed_generation::{cfg_features, item_attrs, item_name, Committed};
use sf_typegen::categories::SOBJECTS;
use std::collections::{BTreeMap, BTreeSet};

fn listed_feature(api_name: &str) -> Option<&'static str> {
    SOBJECTS
        .iter()
        .find(|l| l.api_name == api_name)
        .map(|l| l.feature)
}

/// Each struct of `object`'s inline module `inner`, with the features its `cfg` names.
fn structs_of(
    committed: &Committed,
    object: &str,
    inner: &str,
) -> BTreeMap<String, BTreeSet<String>> {
    committed
        .inline_items(object, inner)
        .into_iter()
        .filter(|item| matches!(item, syn::Item::Struct(_)))
        .filter_map(|item| Some((item_name(item)?, cfg_features(item_attrs(item)))))
        .collect()
}

/// Whether `field` gives a typed association: a `reference` field with a `relationshipName`
/// and exactly one target, which is a listed object.
fn is_typed(field: &sf_typegen::sobjects::DescribeField) -> bool {
    field.field_type == sf_typegen::sobjects::DescribeFieldType::Reference
        && field.relationship_name.is_some()
        && field.reference_to.len() == 1
        && listed_feature(&field.reference_to[0]).is_some()
}

#[test]
fn only_a_reference_with_one_listed_target_is_typed_and_every_other_keeps_its_names() {
    let committed = Committed::generate();
    let mut typed_seen = 0;
    let mut untyped_seen = 0;
    for describe in committed.generated_objects() {
        let mut expected: BTreeMap<String, String> = BTreeMap::new();
        let found = structs_of(&committed, &describe.name, "references");
        let record = committed
            .fields(&describe.name, &describe.name)
            .expect("the record");
        for field in describe
            .fields
            .iter()
            .filter(|f| !f.reference_to.is_empty())
        {
            let Some(relationship) = &field.relationship_name else {
                continue;
            };
            if is_typed(field) {
                expected.insert(relationship.clone(), field.reference_to[0].clone());
                typed_seen += 1;
            } else {
                // Polymorphic, unlisted, or not a `reference`: names only, as described,
                // even when one of several targets is listed.
                untyped_seen += 1;
                for target in &field.reference_to {
                    let to = format!("{relationship}To{target}");
                    assert!(
                        !found.contains_key(&to),
                        "{}::references::{to}: a field of {} targets is not typed",
                        describe.name,
                        field.reference_to.len()
                    );
                }
                if field.field_type != sf_typegen::sobjects::DescribeFieldType::Reference {
                    assert!(
                        !found.contains_key(relationship),
                        "{}.{}: a {:?} field is not typed",
                        describe.name,
                        field.name,
                        field.field_type
                    );
                    // It keeps its describe type.
                    assert_ne!(
                        record.get(&field.name).map(String::as_str),
                        Some("Option<RecordId>"),
                        "{}.{}",
                        describe.name,
                        field.name
                    );
                }
            }
        }
        assert_eq!(
            found.keys().collect::<BTreeSet<_>>(),
            expected.keys().collect::<BTreeSet<_>>(),
            "{}::references",
            describe.name
        );
        for (name, target) in &expected {
            let feature = listed_feature(target).expect("listed");
            if target != &describe.name {
                assert!(
                    found[name].contains(feature),
                    "{}::references::{name} is not behind {feature}: {:?}",
                    describe.name,
                    found[name]
                );
            }
        }
    }
    assert!(
        typed_seen > 0 && untyped_seen > 0,
        "{typed_seen} typed, {untyped_seen} untyped"
    );
}

#[test]
fn a_text_field_that_names_a_target_keeps_its_type_and_has_no_typed_reference() {
    let committed = Committed::generate();
    let Some(trigger) = committed
        .generated_objects()
        .find(|d| d.name == "ApexTrigger")
    else {
        panic!("ApexTrigger is not committed");
    };
    let field = trigger
        .fields
        .iter()
        .find(|f| f.name == "EntityDefinitionId")
        .expect("ApexTrigger.EntityDefinitionId");
    assert_eq!(
        field.field_type,
        sf_typegen::sobjects::DescribeFieldType::String
    );
    assert_eq!(field.reference_to, ["EntityDefinition"]);
    let record = committed
        .fields("ApexTrigger", "ApexTrigger")
        .expect("the record");
    assert_eq!(
        record.get("EntityDefinitionId").map(String::as_str),
        Some("Option<String>")
    );
    let references = structs_of(&committed, "ApexTrigger", "references");
    assert!(
        !references.keys().any(|n| n.starts_with("EntityDefinition")),
        "{references:?}"
    );
}

#[test]
fn a_polymorphic_field_keeps_its_targets_as_data_when_one_target_is_listed() {
    let committed = Committed::generate();
    let mut checked = 0;
    for describe in committed.generated_objects() {
        let found = structs_of(&committed, &describe.name, "references");
        for field in describe.fields.iter().filter(|f| {
            f.reference_to.len() > 1 && f.reference_to.iter().any(|t| listed_feature(t).is_some())
        }) {
            let Some(relationship) = field.relationship_name.as_deref() else {
                continue;
            };
            let named = |n: &str| {
                n == relationship
                    || field
                        .reference_to
                        .iter()
                        .any(|t| n == format!("{relationship}To{t}"))
            };
            assert!(
                !found.keys().any(|n| named(n)),
                "{}.{}: {found:?}",
                describe.name,
                field.name
            );
            checked += 1;
        }
    }
    // `OwnerId` of `ActiveScratchOrg` and `ScratchOrgInfo`: `Group` and the listed `User`.
    assert!(checked >= 2, "{checked}");
}

#[test]
fn each_named_child_relationship_to_a_listed_child_gives_a_type_behind_the_childs_feature() {
    let committed = Committed::generate();
    for describe in committed.generated_objects() {
        let expected: BTreeMap<String, String> = describe
            .child_relationships
            .iter()
            .filter(|c| listed_feature(&c.child_sobject).is_some())
            .filter_map(|c| Some((c.relationship_name.clone()?, c.child_sobject.clone())))
            .collect();
        let found = structs_of(&committed, &describe.name, "children");
        assert_eq!(
            found.keys().collect::<BTreeSet<_>>(),
            expected.keys().collect::<BTreeSet<_>>(),
            "{}::children",
            describe.name
        );
        for (name, child) in &expected {
            let feature = listed_feature(child).expect("listed");
            if child != &describe.name {
                assert!(
                    found[name].contains(feature),
                    "{}::children::{name} is not behind {feature}",
                    describe.name
                );
            }
        }
    }
}

#[test]
fn a_reference_to_an_unlisted_object_is_named_only_in_the_descriptor() {
    let committed = Committed::generate();
    let user = committed
        .generated_objects()
        .find(|d| d.name == "User")
        .expect("User is committed");
    let profile = user
        .fields
        .iter()
        .find(|f| f.name == "ProfileId")
        .expect("User.ProfileId");
    assert_eq!(profile.reference_to, ["Profile"]);
    assert!(listed_feature("Profile").is_none());
    let references = structs_of(&committed, "User", "references");
    assert!(
        !references.keys().any(|name| name.contains("Profile")),
        "{references:?}"
    );
}

/// The module appended to the generated crate: the documented examples and, for every
/// emitted type, that its constants agree with the descriptors.
fn relationship_checks(committed: &Committed) -> String {
    let mut out = String::from(
        r#"#[cfg(test)]
mod relationship_checks {
    use crate::sobjects::{Children, Record, RecordField, Reference};

    fn check_reference<R: Reference>(from: &str) {
        let field = R::FIELD.descriptor();
        assert_eq!(<R::From as Record>::DESCRIPTOR.api_name, from);
        assert!(field.reference_to.contains(&<R::To as Record>::DESCRIPTOR.api_name), "{field:?}");
        assert_eq!(field.relationship_name, Some(R::RELATIONSHIP_NAME));
    }

    fn check_children<C: Children>(parent: &str) {
        let parent_descriptor = <C::Parent as Record>::DESCRIPTOR;
        assert_eq!(parent_descriptor.api_name, parent);
        let child = <C::Child as Record>::DESCRIPTOR.api_name;
        assert!(C::FIELD.descriptor().reference_to.contains(&parent));
        assert!(parent_descriptor.child_relationships.iter().any(|r|
            r.relationship_name == C::RELATIONSHIP_NAME
            && r.child_sobject == child
            && r.field == C::FIELD.api_name()));
    }

    #[test]
    fn the_documented_examples() {
        use crate::sobjects::permission_set::{children::Assignments, PermissionSet};
        use crate::sobjects::permission_set_assignment::references::{Assignee, PermissionSet as ToPermissionSet};
        use crate::sobjects::permission_set_assignment::{PermissionSetAssignment, PermissionSetAssignmentField};
        use crate::sobjects::user::{User, UserField};
        fn to<R: Reference<From = PermissionSetAssignment>>() -> &'static str { R::RELATIONSHIP_NAME }
        fn same<T>(_: std::marker::PhantomData<T>, _: std::marker::PhantomData<T>) {}
        same(std::marker::PhantomData::<<ToPermissionSet as Reference>::To>, std::marker::PhantomData::<PermissionSet>);
        same(std::marker::PhantomData::<<Assignee as Reference>::To>, std::marker::PhantomData::<User>);
        same(std::marker::PhantomData::<<Assignments as Children>::Parent>, std::marker::PhantomData::<PermissionSet>);
        same(std::marker::PhantomData::<<Assignments as Children>::Child>, std::marker::PhantomData::<PermissionSetAssignment>);
        assert_eq!(to::<ToPermissionSet>(), "PermissionSet");
        assert_eq!(to::<Assignee>(), "Assignee");
        assert!(<ToPermissionSet as Reference>::FIELD == PermissionSetAssignmentField::PermissionSetId);
        assert!(<Assignee as Reference>::FIELD == PermissionSetAssignmentField::AssigneeId);
        assert!(<Assignments as Children>::FIELD == PermissionSetAssignmentField::PermissionSetId);
        assert_eq!(<Assignments as Children>::RELATIONSHIP_NAME, "Assignments");
        // `User.ProfileId`: the descriptor names the unlisted target and its relationship.
        let profile = UserField::ProfileId.descriptor();
        assert_eq!(profile.reference_to, ["Profile"]);
        assert_eq!(profile.relationship_name, Some("Profile"));
        // A polymorphic field keeps its targets as data, though `User` is listed.
        let owner = crate::sobjects::scratch_org_info::ScratchOrgInfoField::OwnerId.descriptor();
        assert_eq!(owner.reference_to, ["Group", "User"]);
        assert_eq!(owner.relationship_name, Some("Owner"));
    }
"#,
    );
    let mut calls = String::new();
    for describe in committed.generated_objects() {
        let module = &committed.krate.object(&describe.name).module;
        for (inner, check) in [
            ("references", "check_reference"),
            ("children", "check_children"),
        ] {
            for item in committed.inline_items(&describe.name, inner) {
                let (syn::Item::Struct(_), Some(name)) = (item, item_name(item)) else {
                    continue;
                };
                // The object's own feature and the target's (or child's).
                let mut features = cfg_features(item_attrs(item));
                features.insert(committed.krate.object(&describe.name).feature.clone());
                let list: Vec<String> = features
                    .iter()
                    .map(|f| format!("feature = \"{f}\""))
                    .collect();
                let cfg = format!("        #[cfg(all({}))]\n", list.join(", "));
                calls.push_str(&format!(
                    "{cfg}        {check}::<crate::{module}::{inner}::{name}>(\"{}\");\n",
                    describe.name
                ));
            }
        }
    }
    out.push_str(&format!(
        "\n    #[test]\n    fn every_emitted_type_agrees_with_the_descriptors() {{\n{calls}    }}\n}}\n"
    ));
    out
}

#[test]
fn the_emitted_relationship_types_agree_with_the_descriptors() {
    let committed = Committed::generate();
    committed
        .krate
        .append_to_lib(&relationship_checks(&committed));
    committed.krate.cargo(
        &["test", "--lib", "relationship_checks"],
        &[
            "sobject-permission-set",
            "sobject-permission-set-assignment",
            "sobject-scratch-org-info",
            "sobject-user",
        ],
    );
}

#[test]
fn with_the_targets_feature_off_its_reference_type_is_not_there() {
    let committed = Committed::generate();
    committed.krate.append_to_lib(
        "#[cfg(test)]\n#[allow(dead_code)]\nmod feature_off {\n    \
         fn with_the_target_on() -> crate::sobjects::permission_set_assignment::references::Assignee {\n        \
         crate::sobjects::permission_set_assignment::references::Assignee\n    }\n    \
         fn with_the_target_off() -> crate::sobjects::permission_set_assignment::references::PermissionSet {\n        \
         crate::sobjects::permission_set_assignment::references::PermissionSet\n    }\n}\n",
    );
    // `sobject-permission-set` off: `references::PermissionSet` is absent, `Assignee` is not.
    let output = committed.krate.cargo_output(
        &["check", "--lib", "--tests"],
        &["sobject-permission-set-assignment", "sobject-user"],
    );
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "a reference to an off target compiled"
    );
    let not_found: Vec<&str> = errors.lines().filter(|l| l.starts_with("error[")).collect();
    assert!(
        !not_found.is_empty()
            && not_found
                .iter()
                .all(|l| l.contains("`PermissionSet`") && l.contains("references")),
        "only references::PermissionSet is missing, as not found:\n{errors}"
    );
}
