//! Changes of what a document holds change its digests.

use super::{against_workflow, edited};
use busbar_sf_types::canonical::Comparison;

fn assert_different(from: &str, to: &str) {
    assert_eq!(
        against_workflow(&edited(from, to)),
        Comparison::Different,
        "{from:?} -> {to:?}"
    );
}

#[test]
fn text_is_compared_exactly() {
    assert_different("Tell the team<", "Tell the Team<");
    assert_different("Tell the team<", "Tell the team <");
    assert_different("Tell the team<", " Tell the team<");
    assert_different("Tell the team<", "Tell the\nteam<");
}

#[test]
fn values_of_other_kinds_are_compared_by_value() {
    assert_different(
        "<protected>false</protected>",
        "<protected>true</protected>",
    );
    assert_different("<triggerType>onCreateOnly<", "<triggerType>onAllChanges<");
    assert_different("<value>100</value>", "<value>100.0</value>");
}

#[test]
fn an_absent_element_differs_from_an_empty_one() {
    assert_different(
        "<template>Templates/Team_Notice</template>",
        "<template>Templates/Team_Notice</template><senderAddress/>",
    );
    assert_different("<formula>Amount__c + Tax__c</formula>", "");
    assert_different("<formula>Amount__c + Tax__c</formula>", "<formula/>");
}

#[test]
fn an_item_added_or_removed_is_a_change() {
    assert_different("<ccEmails>second@example.com</ccEmails>", "");
    assert_different(
        "<ccEmails>second@example.com</ccEmails>",
        "<ccEmails>second@example.com</ccEmails><ccEmails>second@example.com</ccEmails>",
    );
}

#[test]
fn xsi_attributes_are_part_of_the_form() {
    let xsi = r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#;
    let declared = edited(
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">"#,
        xsi,
    );
    assert_eq!(against_workflow(&declared), Comparison::Same);
    let nil = declared.replacen(
        "<formula>Amount__c + Tax__c</formula>",
        r#"<formula xsi:nil="true"/>"#,
        1,
    );
    assert_eq!(against_workflow(&nil), Comparison::Different);
    let not_nil = declared.replacen(
        "<formula>Amount__c + Tax__c</formula>",
        r#"<formula xsi:nil="false">Amount__c + Tax__c</formula>"#,
        1,
    );
    assert_eq!(against_workflow(&not_nil), Comparison::Same);
}
