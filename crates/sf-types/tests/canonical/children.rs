//! A child held in its parent's document has the digests of the same child written as a
//! document of its own.

use super::{digests_as, parse, retrieved_workflow, WORKFLOW};
use busbar_sf_types::canonical::{self, Comparison, Options, ProblemKind};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::automation::{Workflow, WorkflowAlert};

const ALERT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<WorkflowAlert xmlns="http://soap.sforce.com/2006/04/metadata">
    <ccEmails>first@example.com</ccEmails>
    <ccEmails>second@example.com</ccEmails>
    <description><![CDATA[Tell the owner & the team]]></description>
    <fullName>Notify_Owner</fullName>
    <protected>0</protected>
    <recipients>
        <type>owner</type>
    </recipients>
    <senderType>CurrentUser</senderType>
    <template>Templates/Owner_Notice</template>
</WorkflowAlert>
"#;

#[test]
fn a_child_in_its_parent_is_the_child_as_a_document() {
    let options = Options::new();
    let children =
        canonical::digest_children(&parse(WORKFLOW), Workflow::DESCRIPTOR, "alerts", &options)
            .expect("alerts hold components");
    assert_eq!(children.len(), 2);
    let in_parent = children[0].as_ref().expect("the first alert has a form");
    let alone = digests_as(ALERT, WorkflowAlert::DESCRIPTOR, &options);
    assert_eq!(in_parent.compare(&alone), Comparison::Same);
    assert_eq!(in_parent, &alone);

    let other = children[1].as_ref().expect("the second alert has a form");
    assert_eq!(other.compare(&alone), Comparison::Different);
}

#[test]
fn a_child_with_a_problem_does_not_hide_the_others() {
    let broken = WORKFLOW.replacen(
        "<protected>true</protected>",
        "<protected>no</protected>",
        1,
    );
    let children = canonical::digest_children(
        &parse(&broken),
        Workflow::DESCRIPTOR,
        "alerts",
        &Options::new(),
    )
    .expect("alerts hold components");
    assert!(children[0].is_ok());
    let error = children[1]
        .as_ref()
        .expect_err("the second alert is not valid");
    assert_eq!(error.problems()[0].path(), "WorkflowAlert/protected");
}

#[test]
fn a_field_that_holds_no_components_is_refused() {
    let retrieved = retrieved_workflow();
    let rules = canonical::digest_children(
        &parse(&retrieved),
        Workflow::DESCRIPTOR,
        "rules",
        &Options::new(),
    )
    .expect("rules hold components");
    assert_eq!(rules.len(), 2);
    let rule = canonical::digest_children(
        &parse(&retrieved),
        Workflow::DESCRIPTOR,
        "nothing",
        &Options::new(),
    )
    .expect_err("no such field");
    assert_eq!(rule.problems()[0].kind(), &ProblemKind::NotComponents);
}
