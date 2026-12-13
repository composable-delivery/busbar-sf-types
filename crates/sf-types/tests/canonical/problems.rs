//! A document that does not hold together with its type has no canonical form, and the error
//! lists every problem by path, never a value.

use super::{edited, parse, workflow_error, WORKFLOW};
use busbar_sf_types::canonical::{self, Options, ProblemKind};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::automation::{Workflow, WorkflowAlert};

#[test]
fn every_problem_is_listed_with_its_path() {
    let broken = edited(
        "<protected>false</protected>",
        "<protected>maybe</protected>",
    );
    let broken = broken.replacen("<senderType>CurrentUser<", "<senderType>Nobody<", 1);
    let broken = broken.replacen(
        "<template>Templates/Team_Notice</template>",
        "<template>Templates/Team_Notice</template><unknownElement>x</unknownElement>",
        1,
    );
    let broken = broken.replacen(
        "<description>Tell the team</description>",
        "<description>Tell the team</description><description>Again</description>",
        1,
    );
    let broken = broken.replacen("<active>true</active>", "<active>true</active>stray", 1);
    let broken = broken.replacen("<alerts>", r#"<alerts colour="red">"#, 1);

    let error = workflow_error(&broken);
    let found: Vec<(&str, &ProblemKind)> = error
        .problems()
        .iter()
        .map(|problem| (problem.path(), problem.kind()))
        .collect();
    let expected: Vec<(&str, ProblemKind)> = vec![
        (
            "Workflow/alerts[0]",
            ProblemKind::UndeclaredAttribute {
                name: "colour".into(),
            },
        ),
        (
            "Workflow/alerts[0]/protected",
            ProblemKind::InvalidValue {
                expected: "xsd:boolean".into(),
            },
        ),
        (
            "Workflow/alerts[0]/senderType",
            ProblemKind::InvalidValue {
                expected: "ActionEmailSenderType".into(),
            },
        ),
        ("Workflow/alerts[1]/description", ProblemKind::Repeated),
        (
            "Workflow/alerts[1]/unknownElement",
            ProblemKind::UndeclaredElement {
                name: "unknownElement".into(),
            },
        ),
        ("Workflow/rules[0]", ProblemKind::MixedContent),
    ];
    let expected: Vec<(&str, &ProblemKind)> =
        expected.iter().map(|(path, kind)| (*path, kind)).collect();
    assert_eq!(found, expected);
    let message = error.to_string();
    for value in ["maybe", "Nobody", "Again", "stray", "red"] {
        assert!(!message.contains(value), "{message}");
    }
}

#[test]
fn an_element_of_another_namespace_is_a_problem() {
    let foreign = edited(
        "<formula>Amount__c + Tax__c</formula>",
        r#"<formula xmlns="urn:example:other">Amount__c + Tax__c</formula>"#,
    );
    let error = workflow_error(&foreign);
    assert_eq!(error.problems().len(), 1);
    assert_eq!(error.problems()[0].path(), "Workflow/rules[0]/formula");
    assert_eq!(error.problems()[0].kind(), &ProblemKind::ForeignNamespace);
}

#[test]
fn a_document_read_as_another_type_is_a_problem() {
    let error = canonical::digest(&parse(WORKFLOW), WorkflowAlert::DESCRIPTOR, &Options::new())
        .expect_err("a workflow is not an alert");
    assert_eq!(error.problems()[0].kind(), &ProblemKind::RootName);
}

#[test]
fn an_xsi_type_naming_no_subtype_is_a_problem() {
    let typed = edited(
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">"#,
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
    )
    .replacen("<rules>", r#"<rules xsi:type="WorkflowAlert">"#, 1);
    let error = workflow_error(&typed);
    assert_eq!(error.problems()[0].path(), "Workflow/rules[0]");
    assert_eq!(error.problems()[0].kind(), &ProblemKind::UnknownXsiType);

    let named = typed.replacen(
        r#"<rules xsi:type="WorkflowAlert">"#,
        r#"<rules xsi:type="WorkflowRule">"#,
        1,
    );
    let named = canonical::digest(&parse(&named), Workflow::DESCRIPTOR, &Options::new())
        .expect("xsi:type names the declared type");
    let plain = canonical::digest(&parse(WORKFLOW), Workflow::DESCRIPTOR, &Options::new())
        .expect("the workflow has a form");
    assert_ne!(named.ordered(), plain.ordered());
}

#[test]
fn a_nil_element_with_content_is_a_problem() {
    let nil = edited(
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">"#,
        r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
    )
    .replacen("<formula>", r#"<formula xsi:nil="true">"#, 1);
    let error = workflow_error(&nil);
    assert_eq!(error.problems()[0].kind(), &ProblemKind::NilWithContent);
}
