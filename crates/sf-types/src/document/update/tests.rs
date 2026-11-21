//! Tests of the merge that need the state of a [`Merge`] after it ends.

use super::Merge;
use crate::document::{Document, DocumentError, Limits, UpdateError};
use std::collections::hash_map::RandomState;

/// The bytes a merge has added to a copy of `old` when it ends, and how it ended.
fn merged_within(
    old: &str,
    (base, new): (&str, &str),
    limits: &Limits,
) -> (usize, Result<(), UpdateError>) {
    let old = Document::parse_within(old, limits).expect("old parses");
    let base = Document::parse_within(base, limits).expect("base parses");
    let written = Document::parse_within(new, limits).expect("new parses");
    let mut result = old.clone();
    let outcome = Merge::new(&mut result, &base, &written, &RandomState::new())
        .run()
        .map(|_| ());
    (result.added_bytes, outcome)
}

#[test]
fn a_merge_that_adds_more_than_the_limit_stops_before_building_the_rest() {
    let old = "<r>\n  <a><b>0</b></a>\n</r>";
    let base = "<r><a><b>0</b></a></r>";
    let new = format!("<r>{}</r>", "<a><b>1</b></a>".repeat(2000));
    let roomy = merged_within(old, (base, &new), &Limits::DEFAULT);
    assert!(roomy.1.is_ok(), "{:?}", roomy.1);
    let limit = new.len() + 100;
    assert!(
        roomy.0 > limit + 1_000,
        "the whole merge adds {} bytes",
        roomy.0
    );

    let (added, outcome) = merged_within(
        old,
        (base, &new),
        &Limits::DEFAULT.with_max_input_bytes(limit),
    );
    assert!(
        matches!(
            outcome,
            Err(UpdateError::ExceedsLimits(DocumentError::InputTooLarge { limit: found })) if found == limit
        ),
        "{outcome:?}"
    );
    assert!(
        added <= limit + 64,
        "the merge stopped after adding {added} bytes of a limit of {limit}"
    );
}
