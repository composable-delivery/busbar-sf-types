//! Parses every metadata document of the retrieves of one org at three API versions and pins
//! what happens to each.
//!
//! The tables below record the behaviour of `parse_component` as it is. It refuses a document
//! that holds an element or an enum value its type does not declare, or `xsi:nil` on an
//! element whose field needs a value, so a refused row is a document an org returned that the
//! generated types do not describe. A document that does not parse appears in a refused row; a
//! change in any row fails the test with every difference and with the path, reason and error
//! chain of every document behind a new or changed row.
//!
//! A parsed document is written back and compared with the original element by
//! element: the path, the attributes and, for an element with no child element, the exact text.
//! An element that states `xsi:nil="true"` compares as no element, because the org the
//! documents came from deploys the two alike.
//! A row that counts documents whose content differs after the write, or that lists the types
//! of such documents, is a known loss of the crate, not an accepted behaviour: the tables pin
//! it so that it cannot grow unnoticed.

#[path = "../corpus_files/mod.rs"]
mod corpus_files;

mod analysis;
mod documents;
mod elements;
mod tables;
mod updates;
// The check as an API version needs `api-versions`, which the fixtures job enables.
#[cfg(feature = "api-versions")]
mod versions;

use analysis::{Analysis, Parse, ANALYSES};
use tables::{
    cause_counts, differences, differing_rows, fidelity_counts, refused_rows, totals,
    whitespace_only_counts, RefusedRow,
};

/// `(corpus, documents, parsed)`.
const EXPECTED_TOTALS: &[(&str, usize, usize)] = &[
    ("66.0", 6020, 6020),
    ("67.0", 6034, 6034),
    ("68.0", 6068, 6068),
];

/// `(corpus, root element, reason, count)` of the documents parsing refuses: none. A row here
/// would be a document an org returned that its type does not read.
const EXPECTED_REFUSED: &[(&str, &str, &str, usize)] = &[];

/// `(corpus, [same elements in the same order, same elements in another order, content differs,
/// write failed, unreadable])` for the documents that parse. The third count is a
/// known loss: the written document differs from the original in an element, an attribute or
/// the text of a leaf.
const EXPECTED_FIDELITY: &[(&str, [usize; 5])] = &[
    ("66.0", [5969, 22, 29, 0, 0]),
    ("67.0", [5983, 22, 29, 0, 0]),
    ("68.0", [6004, 35, 29, 0, 0]),
];

/// `(corpus, root element, count)` of the documents whose content differs after a write; each
/// row is a known loss.
///
/// Every row is an element with no value, which the type reads as an absent value and writes
/// as no element: a translation holds `<gender>` or `<startsWith>` with a comment and no value,
/// and a report type holds `<baseObject></baseObject>`.
const EXPECTED_DIFFERING: &[(&str, &str, usize)] = &[
    ("66.0", "CustomObjectTranslation", 26),
    ("66.0", "ReportType", 3),
    ("67.0", "CustomObjectTranslation", 26),
    ("67.0", "ReportType", 3),
    ("68.0", "CustomObjectTranslation", 26),
    ("68.0", "ReportType", 3),
];

fn describe(analysis: &Analysis) -> String {
    match &analysis.parse {
        Parse::Parsed => format!("    {}: parsed", analysis.path),
        Parse::Refused(refusal) => {
            let mut line = format!("    {}: {}", analysis.path, refusal.reason);
            for cause in &refusal.chain {
                line.push_str("\n        caused by: ");
                line.push_str(cause);
            }
            line
        }
    }
}

#[test]
fn parsing_is_pinned() {
    let mut findings = Vec::new();

    let expected_totals: Vec<_> = EXPECTED_TOTALS
        .iter()
        .map(|&(corpus, documents, parsed)| (corpus.to_owned(), documents, parsed))
        .collect();
    let computed_totals = totals();
    findings.extend(differences(&expected_totals, &computed_totals));

    let expected: Vec<RefusedRow> = EXPECTED_REFUSED
        .iter()
        .map(|&(corpus, root, reason, count)| {
            (corpus.to_owned(), root.to_owned(), reason.to_owned(), count)
        })
        .collect();
    let computed = refused_rows();
    let row_differences = differences(&expected, &computed);
    if !row_differences.is_empty() {
        let changed: Vec<_> = computed
            .iter()
            .filter(|row| !expected.contains(row))
            .map(|(corpus, root, reason, _)| (corpus, root, reason))
            .collect();
        findings.extend(row_differences);
        findings.push("  documents behind a computed row that is not pinned:".to_owned());
        for analysis in ANALYSES.iter() {
            if let Parse::Refused(refusal) = &analysis.parse {
                let key = (&analysis.corpus.to_owned(), &analysis.root, &refusal.reason);
                if changed.contains(&key) {
                    findings.push(describe(analysis));
                }
            }
        }
    }

    assert!(
        findings.is_empty(),
        "parsing differs from the pinned tables:\n{}",
        findings.join("\n")
    );
}

/// The most frequent causes listed per corpus when the fidelity rows differ.
const CAUSES_LISTED: usize = 60;

/// Pins, per corpus, how many written documents are the same as their original, the same in
/// another order, or differ in content, and the types of the documents that differ.
#[test]
fn written_document_fidelity_is_pinned() {
    let mut findings = Vec::new();

    let expected: Vec<_> = EXPECTED_FIDELITY
        .iter()
        .map(|&(corpus, counts)| (corpus.to_owned(), counts))
        .collect();
    findings.extend(differences(&expected, &fidelity_counts()));

    let expected: Vec<_> = EXPECTED_DIFFERING
        .iter()
        .map(|&(corpus, root, count)| (corpus.to_owned(), root.to_owned(), count))
        .collect();
    findings.extend(differences(&expected, &differing_rows()));

    if !findings.is_empty() {
        findings.push("  documents that differ, by corpus and cause:".to_owned());
        for (corpus, count) in whitespace_only_counts() {
            findings.push(format!(
                "    {corpus}: {count} documents differ only by leaf whitespace"
            ));
        }
        let mut listed: Vec<(&str, usize)> = Vec::new();
        for (corpus, cause, count) in &cause_counts() {
            match listed.iter_mut().find(|(name, _)| name == corpus) {
                Some((_, shown)) => *shown += 1,
                None => listed.push((corpus, 1)),
            }
            let shown = listed
                .iter()
                .find(|(name, _)| name == corpus)
                .map_or(0, |(_, shown)| *shown);
            if shown <= CAUSES_LISTED {
                findings.push(format!("    {corpus}: {count} documents: {cause:?}"));
            }
        }
    }

    assert!(
        findings.is_empty(),
        "written documents differ from the pinned tables:\n{}",
        findings.join("\n")
    );
}
