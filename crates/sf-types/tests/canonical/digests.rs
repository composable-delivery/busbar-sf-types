//! The text of a digest and the serialised digests.

use super::{workflow, WORKFLOW};
use busbar_sf_types::canonical::{Digest, Digests, VERSION};

#[test]
fn a_digest_reads_back_from_its_text() {
    let digests = workflow(WORKFLOW);
    let text = digests.ordered().to_string();
    assert!(text.starts_with(&format!("sf-canonical-v{VERSION}:blake3:")));
    assert_eq!(text.len(), "sf-canonical-v1:blake3:".len() + 64);
    let read: Digest = text.parse().expect("a digest's own text");
    assert_eq!(read, digests.ordered());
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
    assert_eq!(json["ordered"], digests.ordered().to_string());
    assert_eq!(json["unclassified"][0]["path"], "Workflow/alerts/ccEmails");
    let read: Digests = serde_json::from_value(json).expect("digests read back");
    assert_eq!(read, digests);
}
