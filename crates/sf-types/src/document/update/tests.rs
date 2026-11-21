//! Tests of the merge that need the state of a [`Merge`] after it ends.

use super::probe::{self, Probe};
use super::Merge;
use crate::document::{Document, DocumentError, Limits, UpdateError};
use std::collections::hash_map::RandomState;

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const XSD: &str = "http://www.w3.org/2001/XMLSchema";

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
    let mut merge = Merge::new(&mut result, &base, &written, &RandomState::new());
    let outcome = merge.run();
    (merge.accounts.budget.added(), outcome)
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

/// Asserts that the merge under `limit` is refused for its size, and that the bytes it counted
/// are within the limit and `one_line` more, while the merge under the default limits counts
/// more than `unbounded_at_least`.
fn assert_stops_at_the_limit(
    (old, base, new): (&str, &str, &str),
    (limit, one_line, unbounded_at_least): (usize, usize, usize),
) {
    let roomy = merged_within(old, (base, new), &Limits::DEFAULT);
    assert!(roomy.1.is_ok(), "{:?}", roomy.1);
    assert!(
        roomy.0 > unbounded_at_least,
        "the whole merge adds {} bytes",
        roomy.0
    );
    let (added, outcome) = merged_within(
        old,
        (base, new),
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
        added <= limit + one_line,
        "the merge counted {added} bytes under a limit of {limit} and lines of {one_line}"
    );
}

#[test]
fn an_element_with_many_children_under_a_long_indentation_stops_at_the_limit() {
    const DEPTH: usize = 100;
    const UNIT: usize = 16;
    const CHILDREN: usize = 5_000;
    let indent = |level: usize| " ".repeat(level * UNIT);
    let open: String = (1..=DEPTH)
        .map(|level| format!("\n{}<e>", indent(level)))
        .collect();
    let close: String = (1..=DEPTH)
        .rev()
        .map(|level| format!("\n{}</e>", indent(level)))
        .collect();
    let old = format!("<r>{open}\n{}<p>x</p>{close}\n</r>", indent(DEPTH + 1));
    let nest = |inner: &str| {
        format!(
            "<r>{}<p>x</p>{inner}{}</r>",
            "<e>".repeat(DEPTH),
            "</e>".repeat(DEPTH)
        )
    };
    let base = nest("");
    let new = nest(&format!("<a>{}</a>", "<c/>".repeat(CHILDREN)));
    let limit = old.len() + 100_000;
    // The longest line the merge writes: a line ending, the indentation of the neighbour and
    // two more units.
    let one_line = 1 + (DEPTH + 3) * UNIT;
    assert_stops_at_the_limit(
        (&old, &base, &new),
        (limit, one_line, limit + CHILDREN * DEPTH * UNIT / 2),
    );
}

#[test]
fn a_run_of_inserted_elements_with_a_long_prefix_stops_at_the_limit() {
    const ITEMS: usize = 20_000;
    let prefix = "p".repeat(200);
    let old = format!("<{prefix}:R xmlns:{prefix}=\"NS\"/>");
    let base = "<R xmlns=\"NS\"/>";
    let new = format!("<R xmlns=\"NS\">{}</R>", "<a/>".repeat(ITEMS));
    let limit = old.len() + 100_000;
    // The longest node the merge adds: an element name with the prefix, twice.
    let one_line = 2 * (prefix.len() + 8);
    assert_stops_at_the_limit(
        (&old, base, &new),
        (limit, one_line, limit + ITEMS * prefix.len() / 2),
    );
}

#[test]
fn a_lookup_in_a_deep_chain_of_declarations_takes_steps_in_proportion_to_their_logarithm() {
    const DEPTH: usize = 100;
    const DECLARED: usize = 64;
    const ATTRIBUTES: usize = 600;
    // The root declares `u0` to `u63` once. Each of the 99 elements below it declares `s0` to
    // `s63` again, so a lookup of an `s` prefix has 99 declarations of it to choose from, and
    // a lookup of a `u` prefix has 99 elements of 64 declarations between it and its
    // declaration. A walk over the elements, or a scan of their declarations, takes steps in
    // proportion to those numbers for every attribute.
    let top: String = (0..DECLARED)
        .map(|i| format!(" xmlns:u{i}=\"urn:u:{i}\""))
        .collect();
    let level = |level: usize| -> String {
        (0..DECLARED)
            .map(|i| format!(" xmlns:s{i}=\"urn:s:{level}:{i}\""))
            .collect()
    };
    let attributes: String = (0..ATTRIBUTES)
        .map(|j| {
            let prefix = if j % 2 == 0 { "u" } else { "s" };
            format!(" {prefix}{}:a{j}=\"{j}\"", j % DECLARED)
        })
        .collect();
    let document = |text: &str| {
        let open: String = (1..DEPTH).map(|n| format!("<e{}>", level(n))).collect();
        format!(
            "<r{top}>{open}<v{attributes}>{text}</v>{}</r>",
            "</e>".repeat(DEPTH - 1)
        )
    };
    let limits = Limits::DEFAULT.with_max_attributes(1_000);
    let (old, base, new) = (document("1"), document("1"), document("2"));
    probe::take(Probe::Lookup);
    probe::take(Probe::Comparison);
    let (_, outcome) = merged_within(&old, (&base, &new), &limits);
    assert!(outcome.is_ok(), "{outcome:?}");
    let (lookups, comparisons) = (probe::take(Probe::Lookup), probe::take(Probe::Comparison));
    // The attributes of `base` and of `new` are looked up once each.
    assert!(lookups >= 2 * ATTRIBUTES, "{lookups} lookups");
    assert!(
        lookups <= 4 * ATTRIBUTES,
        "{lookups} lookups for {ATTRIBUTES} attributes"
    );
    // Binary search of at most 198 changes takes at most 8 comparisons.
    assert!(
        comparisons <= 9 * lookups,
        "{comparisons} comparisons for {lookups} lookups"
    );
}

#[test]
fn an_update_scans_the_start_tag_of_a_large_root_a_bounded_number_of_times() {
    const ITEMS: usize = 150;
    let side = |extra: &str, kind: &str| {
        let mut xml = format!("<r xmlns:xsi=\"{XSI}\" xmlns:xsd=\"{XSD}\"{extra}>\n");
        for index in 0..ITEMS {
            xml.push_str(&format!(
                "  <values>\n    <field>F{index}</field>\n    <value xsi:type=\"xsd:{kind}\">a</value>\n  </values>\n"
            ));
        }
        xml.push_str("</r>\n");
        xml
    };
    let big = format!(" big=\"{}\"", "x".repeat(1 << 16));
    let (old, base, new) = (side(&big, "string"), side("", "string"), side("", "double"));
    probe::take(Probe::TagByte);
    let (_, outcome) = merged_within(&old, (&base, &new), &Limits::DEFAULT);
    assert!(outcome.is_ok(), "{outcome:?}");
    let scanned = probe::take(Probe::TagByte);
    // The start tag of the root is a large part of `old`. Each of the passes over the
    // document reads it once, so the bytes scanned are a small multiple of the size of
    // `old`; a scan of the root for each of the elements would be about `ITEMS` times as many.
    assert!(
        scanned <= 8 * old.len(),
        "{scanned} bytes of start tags for a document of {} bytes",
        old.len()
    );
}
