//! The text of a digest and the serialised digests.

use super::{edited_retrieved, retrieved_workflow, workflow, WORKFLOW};
use busbar_sf_types::canonical::{self, Comparison, Digest, Digests, Options, VERSION};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::metadata::automation::{Workflow, WorkflowAlert};

#[test]
fn a_digest_reads_back_from_its_text() {
    let digests = workflow(&retrieved_workflow());
    let text = digests.ordered().to_string();
    assert!(text.starts_with(&format!("sf-canonical-v{VERSION}:blake3:")));
    assert_eq!(text.len(), "sf-canonical-v1:blake3:".len() + 64);
    let read: Digest = text.parse().expect("a digest's own text");
    assert_eq!(read, digests.ordered());
}

/// The digests of [`WORKFLOW`] as version 1 of the canonical form gives them.
///
/// A change of what the form holds or of how it is hashed changes these and is a new
/// [`VERSION`]. A change of the facts of the types of a workflow, such as the semantics of one
/// of its lists, also changes them, and changes [`Digests::basis`] with them.
#[test]
fn the_digests_of_a_document_are_those_of_version_1() {
    let digests = workflow(WORKFLOW);
    assert_eq!(VERSION, 1);
    assert_eq!(
        digests.ordered().to_string(),
        "sf-canonical-v1:blake3:415a06072ec48be3410dc47b68482fe233c00f1fc1d4f28f022644b0687b3cdf"
    );
    assert_eq!(
        digests.order_free().to_string(),
        "sf-canonical-v1:blake3:05d954192066479815fe3d8339ade6caf9f8e56ede0c2adec9061fde3447ff62"
    );
    let lists: Vec<(&str, String)> = digests
        .unclassified()
        .iter()
        .map(|list| (list.path(), list.ordered().to_string()))
        .collect();
    assert_eq!(
        lists,
        [
            (
                "Workflow/alerts/ccEmails",
                "sf-canonical-v1:blake3:cdbd526057565ca69f5248a79b8d51d4ecdcaf05b0c1e170ea453b4f36726cc7".to_owned()
            ),
            (
                "Workflow/rules/criteriaItems",
                "sf-canonical-v1:blake3:e52d99f02437a9580d7d834120056d2b158e4edcc6b4925884ac1a46900f55cd".to_owned()
            ),
        ]
    );
}

#[test]
fn the_basis_is_of_the_type_and_the_options_and_not_of_the_document() {
    let plain = Options::new();
    let digests = workflow(&retrieved_workflow());
    assert_eq!(
        digests.basis(),
        canonical::basis(Workflow::DESCRIPTOR, &plain)
    );
    let other = workflow(&edited_retrieved(
        "Opportunity Email Acknowledgment<",
        "Something else<",
    ));
    assert_eq!(other.basis(), digests.basis());
    assert_eq!(digests.compare(&other), Comparison::Different);

    let alert = canonical::basis(WorkflowAlert::DESCRIPTOR, &plain);
    assert_ne!(alert, digests.basis());
    let without_alerts = plain
        .clone()
        .leave_out(Workflow::DESCRIPTOR, "alerts")
        .expect("alerts is an element of a workflow");
    assert_ne!(
        canonical::basis(Workflow::DESCRIPTOR, &without_alerts),
        digests.basis()
    );
}

#[test]
fn digests_of_another_basis_are_not_compared() {
    let digests = workflow(&retrieved_workflow());
    let mut json = serde_json::to_value(&digests).expect("digests serialise");
    json["basis"] = canonical::basis(WorkflowAlert::DESCRIPTOR, &Options::new())
        .to_string()
        .into();
    let read_otherwise: Digests = serde_json::from_value(json).expect("digests read back");
    assert_eq!(read_otherwise.ordered(), digests.ordered());
    assert_eq!(digests.compare(&read_otherwise), Comparison::DifferentBasis);
}

#[test]
fn text_of_another_form_is_not_a_digest() {
    let hex = "0".repeat(64);
    for text in [
        format!("sf-canonical-v2:blake3:{hex}"),
        format!("sf-canonical-v1:sha256:{hex}"),
        format!("sf-canonical-v1:blake3:{}", "0".repeat(63)),
        format!("sf-canonical-v1:blake3:{}", "A".repeat(64)),
        hex,
    ] {
        assert!(text.parse::<Digest>().is_err(), "{text}");
    }
}

#[test]
fn digests_serialise_as_text_and_read_back() {
    let digests = workflow(WORKFLOW);
    let json = serde_json::to_value(&digests).expect("digests serialise");
    assert_eq!(json["basis"], digests.basis().to_string());
    assert_eq!(json["ordered"], digests.ordered().to_string());
    assert_eq!(json["unclassified"][0]["path"], "Workflow/alerts/ccEmails");
    let read: Digests = serde_json::from_value(json).expect("digests read back");
    assert_eq!(read, digests);
}
