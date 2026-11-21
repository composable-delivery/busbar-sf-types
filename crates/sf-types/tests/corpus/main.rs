//! Parses every metadata document of three public repositories and pins what happens to each.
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
mod elements;
mod tables;

use analysis::{Analysis, Strict, ANALYSES};
use tables::{
    cause_counts, differences, differing_rows, fidelity_counts, lenient_rows, refused_rows, totals,
    whitespace_only_counts, RefusedRow,
};

/// `(corpus, documents, parsed strictly)`.
const EXPECTED_TOTALS: &[(&str, usize, usize)] = &[
    ("npsp-source", 9651, 9613),
    ("npsp-mdapi", 791, 773),
    ("sdr", 686, 572),
];

/// `(corpus, root element, reason, count)` of the documents strict parsing refuses.
const EXPECTED_REFUSED: &[(&str, &str, &str, usize)] = &[
    ("npsp-mdapi", "CustomObject", "not valid", 1),
    ("npsp-mdapi", "FlexiPage", "undeclared: FlexiPage/flexiPageRegions/componentInstances", 15),
    ("npsp-mdapi", "Profile", "undeclared: Profile/fieldPermissions/hidden", 1),
    ("npsp-mdapi", "SecuritySettings", "undeclared: SecuritySettings/sessionSettings/enableXssProtection", 1),
    ("npsp-source", "CustomField", "undeclared: CustomField/displayLocationInDecimal", 1),
    ("npsp-source", "FeatureParameterBoolean", "no type", 18),
    ("npsp-source", "FeatureParameterDate", "no type", 1),
    ("npsp-source", "FeatureParameterInteger", "no type", 8),
    ("npsp-source", "LightningComponentBundle", "undeclared: LightningComponentBundle/targetConfigs/targetConfig", 10),
    ("sdr", "AiAgentDefinitionVersion", "undeclared: AiAgentDefinitionVersion/masterLabel, AiAgentDefinitionVersion/relatedAiAgentDefinition, AiAgentDefinitionVersion/versionNumber", 6),
    ("sdr", "ApplicationVisibility", "no type", 1),
    ("sdr", "ClassAccess", "no type", 3),
    ("sdr", "CustomField", "undeclared: CustomField/displayLocationInDecimal", 1),
    ("sdr", "CustomObject", "undeclared: CustomObject/fields/displayLocationInDecimal", 2),
    ("sdr", "CustomObjectTranslation", "undeclared: CustomObjectTranslation/quickActions/quickActionParametersTranslation", 3),
    ("sdr", "CustomSite", "undeclared: CustomSite/allowGuestPaymentsApi", 15),
    ("sdr", "FieldPermission", "no type", 66),
    ("sdr", "ObjectPermission", "no type", 4),
    ("sdr", "TabSetting", "no type", 10),
    ("sdr", "WebApplication", "no type", 3),
];

/// `(corpus, root element, count)` of the documents strict parsing refuses as undeclared that
/// `parse_component` also refuses.
const EXPECTED_LENIENT_REFUSED: &[(&str, &str, usize)] =
    &[("npsp-source", "LightningComponentBundle", 10)];

/// `(corpus, [same elements in the same order, same elements in another order, content differs,
/// write failed, unreadable])` for the documents that parse strictly. The third count is a
/// known loss: the written document differs from the original in an element, an attribute or
/// the text of a leaf.
const EXPECTED_FIDELITY: &[(&str, [usize; 5])] = &[
    ("npsp-source", [2488, 5688, 1437, 0, 0]),
    ("npsp-mdapi", [650, 111, 12, 0, 0]),
    ("sdr", [433, 30, 109, 0, 0]),
];

/// `(corpus, root element, count)` of the documents whose content differs after a write; each
/// row is a known loss.
const EXPECTED_DIFFERING: &[(&str, &str, usize)] = &[
    ("npsp-mdapi", "ApexClass", 5),
    ("npsp-mdapi", "ApexPage", 1),
    ("npsp-mdapi", "CompanySettings", 1),
    ("npsp-mdapi", "CustomMetadata", 1),
    ("npsp-mdapi", "CustomObject", 1),
    ("npsp-mdapi", "PermissionSet", 1),
    ("npsp-mdapi", "Report", 1),
    ("npsp-mdapi", "StandardValueSet", 1),
    ("npsp-source", "ApexClass", 1035),
    ("npsp-source", "ApexComponent", 19),
    ("npsp-source", "ApexPage", 79),
    ("npsp-source", "ApexTrigger", 26),
    ("npsp-source", "AuraDefinitionBundle", 53),
    ("npsp-source", "CustomFieldTranslation", 1),
    ("npsp-source", "CustomMetadata", 1),
    ("npsp-source", "CustomObjectTranslation", 111),
    ("npsp-source", "LightningComponentBundle", 112),
    ("sdr", "ApexClass", 33),
    ("sdr", "ApexPage", 6),
    ("sdr", "CustomLabel", 3),
    ("sdr", "CustomObjectTranslation", 3),
    ("sdr", "LightningComponentBundle", 3),
    ("sdr", "PermissionSet", 20),
    ("sdr", "SharingCriteriaRule", 20),
    ("sdr", "SharingRules", 10),
    ("sdr", "Workflow", 9),
    ("sdr", "WorkflowOutboundMessage", 2),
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
