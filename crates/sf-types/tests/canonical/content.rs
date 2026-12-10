//! Changes of what a document holds change its digests.

use super::{against_retrieved_workflow, against_workflow, edited, edited_retrieved};
use busbar_sf_types::canonical::Comparison;

fn assert_different(from: &str, to: &str) {
    assert_eq!(
        against_workflow(&edited(from, to)),
        Comparison::Different,
        "{from:?} -> {to:?}"
    );
}

/// Asserts that the retrieved workflow with `from` replaced by `to` differs from it.
fn assert_retrieved_different(from: &str, to: &str) {
    assert_eq!(
        against_retrieved_workflow(&edited_retrieved(from, to)),
        Comparison::Different,
        "{from:?} -> {to:?}"
    );
}

#[test]
fn text_is_compared_exactly() {
    let text = "Opportunity Email Acknowledgment<";
    assert_retrieved_different(text, "Opportunity Email acknowledgment<");
    assert_retrieved_different(text, "Opportunity Email Acknowledgment <");
    assert_retrieved_different(text, " Opportunity Email Acknowledgment<");
    assert_retrieved_different(text, "Opportunity Email\nAcknowledgment<");
}

#[test]
fn values_of_other_kinds_are_compared_by_value() {
    assert_retrieved_different(
        "<protected>false</protected>",
        "<protected>true</protected>",
    );
    assert_retrieved_different(
        "<triggerType>onCreateOrTriggeringUpdate<",
        "<triggerType>onAllChanges<",
    );
    assert_retrieved_different("<value>0</value>", "<value>0.0</value>");
}

#[test]
fn an_absent_element_differs_from_an_empty_one() {
    let template = "<template>NPSP_Email_Templates/NPSP_Opportunity_Acknowledgment</template>";
    assert_retrieved_different(template, &format!("{template}<senderAddress/>"));
    assert_retrieved_different("<formula>Today()</formula>", "");
    assert_retrieved_different("<formula>Today()</formula>", "<formula/>");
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
    let declared = edited_retrieved(
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">"#,
        xsi,
    );
    assert_eq!(against_retrieved_workflow(&declared), Comparison::Same);
    let nil = declared.replacen(
        "<formula>Today()</formula>",
        r#"<formula xsi:nil="true"/>"#,
        1,
    );
    assert_eq!(against_retrieved_workflow(&nil), Comparison::Different);
    let not_nil = declared.replacen(
        "<formula>Today()</formula>",
        r#"<formula xsi:nil="false">Today()</formula>"#,
        1,
    );
    assert_eq!(against_retrieved_workflow(&not_nil), Comparison::Same);
}
