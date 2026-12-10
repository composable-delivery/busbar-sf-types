//! Lists are read by their semantics: a set by its keys, an unclassified list in both orders.

use super::{against_workflow, digests_as, edited, workflow, workflow_error, WORKFLOW};
use busbar_sf_types::canonical::{Comparison, Options, ProblemKind};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::objects::CustomObject;

#[test]
fn reordering_an_unclassified_list_is_the_same_up_to_its_order() {
    let swapped = edited(
        "        <ccEmails>first@example.com</ccEmails>\n        <ccEmails>second@example.com</ccEmails>",
        "        <ccEmails>second@example.com</ccEmails>\n        <ccEmails>first@example.com</ccEmails>",
    );
    assert_eq!(
        against_workflow(&swapped),
        Comparison::SameUpToOrder {
            lists: vec!["Workflow/alerts/ccEmails".into()]
        }
    );
}

#[test]
fn each_reordered_list_is_named_by_its_schema_path() {
    let first = WORKFLOW.find("        <criteriaItems>").expect("criteria");
    let end = WORKFLOW.find("        <formula>").expect("formula");
    let block = &WORKFLOW[first..end];
    let second = block[1..]
        .find("        <criteriaItems>")
        .expect("a second item")
        + 1;
    let swapped_criteria = format!(
        "{}{}{}{}",
        &WORKFLOW[..first],
        &block[second..],
        &block[..second],
        &WORKFLOW[end..]
    );
    let both = swapped_criteria.replacen(
        "        <ccEmails>first@example.com</ccEmails>\n        <ccEmails>second@example.com</ccEmails>",
        "        <ccEmails>second@example.com</ccEmails>\n        <ccEmails>first@example.com</ccEmails>",
        1,
    );
    assert_eq!(
        against_workflow(&both),
        Comparison::SameUpToOrder {
            lists: vec![
                "Workflow/alerts/ccEmails".into(),
                "Workflow/rules/criteriaItems".into()
            ]
        }
    );
}

#[test]
fn the_digests_name_every_unclassified_list_of_more_than_one_item() {
    let digests = workflow(WORKFLOW);
    let paths: Vec<(&str, usize)> = digests
        .unclassified()
        .iter()
        .map(|list| (list.path(), list.lists()))
        .collect();
    assert_eq!(
        paths,
        [
            ("Workflow/alerts/ccEmails", 1),
            ("Workflow/rules/criteriaItems", 1)
        ]
    );
    assert_ne!(digests.ordered(), digests.order_free());
}

#[test]
fn a_document_without_unclassified_lists_of_two_items_lists_none() {
    let single = edited("        <ccEmails>second@example.com</ccEmails>\n", "");
    let single = single.replacen(
        "        <criteriaItems>\n            <field>Order__c.Status__c</field>\n            <operation>equals</operation>\n            <value>Open</value>\n        </criteriaItems>\n",
        "",
        1,
    );
    assert!(workflow(&single).unclassified().is_empty());
}

#[test]
fn two_items_of_a_set_with_the_same_key_are_a_problem() {
    let duplicated = edited(
        "<fullName>Notify_Team</fullName>",
        "<fullName>Notify_Owner</fullName>",
    );
    let error = workflow_error(&duplicated);
    let found: Vec<(&str, &ProblemKind)> = error
        .problems()
        .iter()
        .map(|problem| (problem.path(), problem.kind()))
        .collect();
    assert_eq!(found, [("Workflow/alerts", &ProblemKind::DuplicateKey)]);
}

/// The fields and validation rules of a custom object are written as files of their own in
/// source format, so they are sets keyed by `fullName`.
#[test]
fn the_child_components_of_a_custom_object_may_be_in_any_order() {
    let object = |children: &str| {
        format!(
            r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
    <label>Order</label>{children}
</CustomObject>"#
        )
    };
    let amount = "\n    <fields><fullName>Amount__c</fullName><type>Currency</type></fields>";
    let status = "\n    <fields><fullName>Status__c</fullName><type>Text</type></fields>";
    let rule = "\n    <validationRules><fullName>Positive</fullName><active>true</active>\
        <errorConditionFormula>Amount__c &lt; 0</errorConditionFormula>\
        <errorMessage>The amount is negative</errorMessage></validationRules>";
    let read = |xml: &str| digests_as(xml, CustomObject::DESCRIPTOR, &Options::new());
    let written = read(&object(&format!("{amount}{status}{rule}")));
    let reordered = read(&object(&format!("{rule}{status}{amount}")));
    assert_eq!(written.compare(&reordered), Comparison::Same);
    assert!(written.unclassified().is_empty());

    let without_status = read(&object(&format!("{amount}{rule}")));
    assert_eq!(written.compare(&without_status), Comparison::Different);
}

#[test]
fn an_item_of_a_set_without_its_key_is_a_problem() {
    let keyless = edited("<fullName>Notify_Team</fullName>", "");
    let error = workflow_error(&keyless);
    assert_eq!(error.problems().len(), 1);
    assert_eq!(error.problems()[0].path(), "Workflow/alerts[1]");
    assert_eq!(
        error.problems()[0].kind(),
        &ProblemKind::MissingKey {
            key: "fullName".into()
        }
    );
}
