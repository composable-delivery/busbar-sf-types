//! Parses every metadata document of the retrieves of one org at three API versions and pins
//! what happens to each.
//!
//! The tables below record the behaviour of the parsers as it is. A document that does not
//! parse appears in a refused row; a change in any row fails the test with every difference
//! and with the path, reason and error chain of every document behind a new or changed row.
//!
//! A strictly parsed document is written back and compared with the original element by
//! element: the path, the attributes and, for an element with no child element, the exact text.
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

use analysis::{Analysis, Strict, ANALYSES};
use tables::{
    cause_counts, differences, differing_rows, fidelity_counts, lenient_rows, refused_rows, totals,
    whitespace_only_counts, RefusedRow,
};

/// `(corpus, documents, parsed strictly)`.
const EXPECTED_TOTALS: &[(&str, usize, usize)] = &[
    ("66.0", 5987, 5978),
    ("67.0", 5997, 5988),
    ("68.0", 6031, 6016),
];

/// `(corpus, root element, reason, count)` of the documents strict parsing refuses.
///
/// Every row is a document an org returned that its type does not read: a known defect of the
/// crate, pinned so that it cannot grow unnoticed.
///
/// | Root element | Why it is refused |
/// |---|---|
/// | `BusinessHoursSettings` | a time of day, `00:00:00.000Z`, is declared as a date |
/// | `InstalledPackage`, `DebugLevel` | an empty element is declared as a boolean |
/// | `ManagedContentType` | `MCNodeType` does not declare the value `MEDIA` |
/// | the settings types of 68.0 | the type does not declare an element the org returns |
const EXPECTED_REFUSED: &[(&str, &str, &str, usize)] = &[
    ("66.0", "BusinessHoursSettings", "not valid", 1),
    ("66.0", "InstalledPackage", "not valid", 6),
    ("66.0", "ManagedContentType", "undeclared values: ManagedContentType/managedContentNodeTypes/nodeType (MCNodeType)", 2),
    ("67.0", "BusinessHoursSettings", "not valid", 1),
    ("67.0", "InstalledPackage", "not valid", 6),
    ("67.0", "ManagedContentType", "undeclared values: ManagedContentType/managedContentNodeTypes/nodeType (MCNodeType)", 2),
    ("68.0", "AnalyticsSettings", "undeclared: AnalyticsSettings/enableDmoCreation, AnalyticsSettings/enableSdmCreation", 1),
    ("68.0", "BusinessHoursSettings", "not valid", 1),
    ("68.0", "CaseSettings", "undeclared: CaseSettings/enableSwarmContributionAnalysis, CaseSettings/enableSwarmSummarization", 1),
    ("68.0", "DebugLevel", "not valid", 1),
    ("68.0", "IndustriesLoyaltySettings", "undeclared: IndustriesLoyaltySettings/enableMbrEngagementAttributeRetainProgress", 1),
    ("68.0", "InstalledPackage", "not valid", 6),
    ("68.0", "ManagedContentType", "undeclared values: ManagedContentType/managedContentNodeTypes/nodeType (MCNodeType)", 2),
    ("68.0", "ServiceCloudNotificationOrchestratorSettings", "undeclared: ServiceCloudNotificationOrchestratorSettings/enablePortalNotifications", 1),
    ("68.0", "ServiceItsmIntelligenceUddSettings", "undeclared: ServiceItsmIntelligenceUddSettings/enableProActnSearchConfig", 1),
];

/// `(corpus, root element, count)` of the documents strict parsing refuses as undeclared that
/// `parse_component` also refuses.
const EXPECTED_LENIENT_REFUSED: &[(&str, &str, usize)] = &[
    ("66.0", "ManagedContentType", 2),
    ("67.0", "ManagedContentType", 2),
    ("68.0", "ManagedContentType", 2),
];

/// `(corpus, [same elements in the same order, same elements in another order, content differs,
/// write failed, unreadable])` for the documents that parse strictly. The third count is a
/// known loss: the written document differs from the original in an element, an attribute or
/// the text of a leaf.
const EXPECTED_FIDELITY: &[(&str, [usize; 5])] = &[
    ("66.0", [5896, 20, 62, 0, 0]),
    ("67.0", [5906, 20, 62, 0, 0]),
    ("68.0", [5927, 27, 62, 0, 0]),
];

/// `(corpus, root element, count)` of the documents whose content differs after a write; each
/// row is a known loss.
const EXPECTED_DIFFERING: &[(&str, &str, usize)] = &[
    ("66.0", "CustomMetadata", 1),
    ("66.0", "CustomObjectTranslation", 27),
    ("66.0", "DuplicateRule", 5),
    ("66.0", "EmployeeUserSettings", 1),
    ("66.0", "IdentityProviderSettings", 1),
    ("66.0", "LightningComponentBundle", 24),
    ("66.0", "ProfilePasswordPolicy", 1),
    ("66.0", "ProfileSessionSetting", 1),
    ("66.0", "Territory2Settings", 1),
    ("67.0", "CustomMetadata", 1),
    ("67.0", "CustomObjectTranslation", 27),
    ("67.0", "DuplicateRule", 5),
    ("67.0", "EmployeeUserSettings", 1),
    ("67.0", "IdentityProviderSettings", 1),
    ("67.0", "LightningComponentBundle", 24),
    ("67.0", "ProfilePasswordPolicy", 1),
    ("67.0", "ProfileSessionSetting", 1),
    ("67.0", "Territory2Settings", 1),
    ("68.0", "CustomMetadata", 1),
    ("68.0", "CustomObjectTranslation", 27),
    ("68.0", "DuplicateRule", 5),
    ("68.0", "EmployeeUserSettings", 1),
    ("68.0", "IdentityProviderSettings", 1),
    ("68.0", "LightningComponentBundle", 24),
    ("68.0", "ProfilePasswordPolicy", 1),
    ("68.0", "ProfileSessionSetting", 1),
    ("68.0", "Territory2Settings", 1),
];

fn describe(analysis: &Analysis) -> String {
    match &analysis.strict {
        Strict::Parsed => format!("    {}: parsed", analysis.path),
        Strict::Refused(refusal) => {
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
fn strict_parsing_is_pinned() {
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
            if let Strict::Refused(refusal) = &analysis.strict {
                let key = (&analysis.corpus.to_owned(), &analysis.root, &refusal.reason);
                if changed.contains(&key) {
                    findings.push(describe(analysis));
                }
            }
        }
    }

    assert!(
        findings.is_empty(),
        "strict parsing differs from the pinned tables:\n{}",
        findings.join("\n")
    );
}

#[test]
fn lenient_parsing_of_undeclared_documents_is_pinned() {
    let expected: Vec<_> = EXPECTED_LENIENT_REFUSED
        .iter()
        .map(|&(corpus, root, count)| (corpus.to_owned(), root.to_owned(), count))
        .collect();
    let computed = lenient_rows();
    let mut findings = differences(&expected, &computed);
    if !findings.is_empty() {
        let changed: Vec<_> = computed
            .iter()
            .filter(|row| !expected.contains(row))
            .map(|(corpus, root, _)| (corpus, root))
            .collect();
        findings.push("  documents behind a computed row that is not pinned:".to_owned());
        for analysis in ANALYSES.iter() {
            if let Some(failure) = &analysis.lenient_failure {
                if changed.contains(&(&analysis.corpus.to_owned(), &analysis.root)) {
                    findings.push(format!("    {}: {failure}", analysis.path));
                }
            }
        }
    }
    assert!(
        findings.is_empty(),
        "lenient parsing differs from the pinned table:\n{}",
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
