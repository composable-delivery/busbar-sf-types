//! Leaving elements out and substituting the text of a field.

use super::{digests_as, edited, edited_retrieved, parse, retrieved_workflow, WORKFLOW};
use busbar_sf_types::canonical::{
    self, child_element_names, Comparison, Normalizer, Options, OptionsError, ProblemKind,
};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::automation::{Workflow, WorkflowRule};

/// A normaliser that removes every space, under a tag that names its version.
struct Unspaced(&'static str);

impl Normalizer for Unspaced {
    fn tag(&self) -> &str {
        self.0
    }

    fn normalize(&self, text: &str) -> Option<String> {
        Some(text.replace(' ', ""))
    }
}

/// A normaliser that reads nothing.
struct Refusing;

impl Normalizer for Refusing {
    fn tag(&self) -> &str {
        "refusing-v1"
    }

    fn normalize(&self, _: &str) -> Option<String> {
        None
    }
}

fn unspaced(tag: &'static str) -> Options {
    Options::new()
        .substitute(WorkflowRule::DESCRIPTOR, "formula", Unspaced(tag))
        .expect("formula holds text")
}

#[test]
fn a_substituted_field_is_compared_by_its_normal_form() {
    let retrieved = retrieved_workflow();
    let respaced = edited_retrieved(
        "Acknowledgment_Status__c) = $Label",
        "Acknowledgment_Status__c)=$Label",
    );
    let plain = Options::new();
    let a = digests_as(&retrieved, Workflow::DESCRIPTOR, &plain);
    let b = digests_as(&respaced, Workflow::DESCRIPTOR, &plain);
    assert_eq!(a.compare(&b), Comparison::Different);

    let options = unspaced("unspaced-v1");
    let a = digests_as(&retrieved, Workflow::DESCRIPTOR, &options);
    let b = digests_as(&respaced, Workflow::DESCRIPTOR, &options);
    assert_eq!(a.compare(&b), Comparison::Same);
}

#[test]
fn the_tag_of_a_normaliser_is_part_of_the_form() {
    let retrieved = retrieved_workflow();
    let first = digests_as(&retrieved, Workflow::DESCRIPTOR, &unspaced("unspaced-v1"));
    let second = digests_as(&retrieved, Workflow::DESCRIPTOR, &unspaced("unspaced-v2"));
    assert_ne!(first.ordered(), second.ordered());
    assert_ne!(first.order_free(), second.order_free());
    assert_eq!(first.compare(&second), Comparison::DifferentBasis);
}

#[test]
fn a_normaliser_that_refuses_the_text_is_a_problem() {
    let options = Options::new()
        .substitute(WorkflowRule::DESCRIPTOR, "formula", Refusing)
        .expect("formula holds text");
    let error = canonical::digest(
        &parse(&retrieved_workflow()),
        Workflow::DESCRIPTOR,
        &options,
    )
    .expect_err("the normaliser refuses");
    assert_eq!(error.problems()[0].path(), "Workflow/rules[1]/formula");
    assert_eq!(
        error.problems()[0].kind(),
        &ProblemKind::NormalizerRefused {
            tag: "refusing-v1".into()
        }
    );
}

#[test]
fn an_option_must_name_a_field_it_applies_to() {
    let missing = Options::new().leave_out(Workflow::DESCRIPTOR, "nothing");
    assert!(matches!(missing, Err(OptionsError::NoField { .. })));
    let not_text = Options::new().substitute(WorkflowRule::DESCRIPTOR, "active", Refusing);
    assert!(matches!(not_text, Err(OptionsError::NotText { .. })));
    let twice = Options::new()
        .leave_out(Workflow::DESCRIPTOR, "alerts")
        .and_then(|options| options.leave_out(Workflow::DESCRIPTOR, "alerts"));
    assert!(matches!(twice, Err(OptionsError::Twice { .. })));
}

#[test]
fn a_left_out_element_does_not_count_and_the_form_says_it_was_left_out() {
    let options = child_element_names(Workflow::DESCRIPTOR)
        .into_iter()
        .try_fold(Options::new(), |options, name| {
            options.leave_out(Workflow::DESCRIPTOR, name)
        })
        .expect("every child element is a field of a workflow");

    let changed_alert = edited("Tell the team<", "Something else<");
    let a = digests_as(WORKFLOW, Workflow::DESCRIPTOR, &options);
    let b = digests_as(&changed_alert, Workflow::DESCRIPTOR, &options);
    assert_eq!(a.compare(&b), Comparison::Same);

    let empty = r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata"/>"#;
    let left_out = digests_as(empty, Workflow::DESCRIPTOR, &options);
    let whole = digests_as(empty, Workflow::DESCRIPTOR, &Options::new());
    assert_ne!(left_out.ordered(), whole.ordered());
    assert_eq!(left_out.compare(&whole), Comparison::DifferentBasis);
    assert_eq!(a.compare(&left_out), Comparison::Same);
}

#[test]
fn the_registry_names_the_child_elements_of_a_workflow() {
    let mut names = child_element_names(Workflow::DESCRIPTOR);
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "alerts",
            "fieldUpdates",
            "flowActions",
            "knowledgePublishes",
            "outboundMessages",
            "rules",
            "send",
            "tasks"
        ]
    );
}
