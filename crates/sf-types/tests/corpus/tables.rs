//! Aggregation of the analyses into the rows the tests pin, and the comparison of two tables.
use std::collections::BTreeMap;
use std::fmt::Debug;

use crate::analysis::{Fidelity, Strict, ANALYSES, CORPORA};

/// `(corpus, root element, reason, count)`.
pub type RefusedRow = (String, String, String, usize);

/// Counts the refused documents by corpus, root element and reason, sorted.
pub fn refused_rows() -> Vec<RefusedRow> {
    let mut counts: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for analysis in ANALYSES.iter() {
        if let Strict::Refused(refusal) = &analysis.strict {
            let key = (
                analysis.corpus.to_owned(),
                analysis.root.clone(),
                refusal.reason.clone(),
            );
            *counts.entry(key).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|((corpus, root, reason), count)| (corpus, root, reason, count))
        .collect()
}

/// `(corpus, documents, parsed)` for each corpus.
pub fn totals() -> Vec<(String, usize, usize)> {
    CORPORA
        .iter()
        .map(|(corpus, _)| {
            let own = || {
                ANALYSES
                    .iter()
                    .filter(|analysis| analysis.corpus == *corpus)
            };
            let parsed = own()
                .filter(|analysis| matches!(analysis.strict, Strict::Parsed))
                .count();
            ((*corpus).to_owned(), own().count(), parsed)
        })
        .collect()
}

/// For each corpus, the number of strictly parsed documents per [`Fidelity`] class, indexed by
/// [`Fidelity::index`].
pub fn fidelity_counts() -> Vec<(String, [usize; 5])> {
    CORPORA
        .iter()
        .map(|(corpus, _)| {
            let mut counts = [0; 5];
            for analysis in ANALYSES
                .iter()
                .filter(|analysis| analysis.corpus == *corpus)
            {
                if let Some(class) = analysis.fidelity {
                    counts[class.index()] += 1;
                }
            }
            ((*corpus).to_owned(), counts)
        })
        .collect()
}

/// `(corpus, root element, count)` of the documents whose leaves differ after a write.
pub fn differing_rows() -> Vec<(String, String, usize)> {
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for analysis in ANALYSES.iter() {
        if analysis.fidelity == Some(Fidelity::Differs) {
            *counts
                .entry((analysis.corpus.to_owned(), analysis.root.clone()))
                .or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|((corpus, root), count)| (corpus, root, count))
        .collect()
}

/// `(corpus, root element, count)` of the documents strict parsing refuses as undeclared that
/// the lenient parse also refuses.
pub fn lenient_rows() -> Vec<(String, String, usize)> {
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for analysis in ANALYSES.iter() {
        if analysis.lenient_failure.is_some() {
            *counts
                .entry((analysis.corpus.to_owned(), analysis.root.clone()))
                .or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|((corpus, root), count)| (corpus, root, count))
        .collect()
}

/// Lists every row present on only one side, expected rows first.
pub fn differences<T: Ord + Debug>(expected: &[T], computed: &[T]) -> Vec<String> {
    let mut lines: Vec<String> = expected
        .iter()
        .filter(|row| !computed.contains(row))
        .map(|row| format!("  pinned, not computed: {row:?}"))
        .collect();
    lines.extend(
        computed
            .iter()
            .filter(|row| !expected.contains(row))
            .map(|row| format!("  computed, not pinned: {row:?}")),
    );
    lines
}
