//! Parses every metadata document of three public repositories and pins what happens to each.
//!
//! The tables below record the behaviour of the parsers as it is. A document that does not
//! parse appears in a refused row; a change in any row fails the test with every difference
//! and with the path, reason and error chain of every document behind a new or changed row.

mod analysis;
mod leaves;
mod tables;

use analysis::{Analysis, Strict, ANALYSES};
use tables::{
    differences, differing_rows, fidelity_counts, lenient_rows, refused_rows, totals, RefusedRow,
};

/// `(corpus, documents, parsed strictly)`.
const EXPECTED_TOTALS: &[(&str, usize, usize)] = &[
    ("npsp-source", 9651, 3118),
    ("npsp-mdapi", 791, 712),
    ("sdr", 686, 564),
];

/// `(corpus, root element, reason, count)` of the documents strict parsing refuses.
const EXPECTED_REFUSED: &[(&str, &str, &str, usize)] = &[
    ("npsp-mdapi", "CustomApplication", "not valid", 3),
    ("npsp-mdapi", "CustomObject", "not valid", 1),
    ("npsp-mdapi", "FlexiPage", "undeclared: FlexiPage/flexiPageRegions/componentInstances", 15),
    ("npsp-mdapi", "Profile", "undeclared: Profile/fieldPermissions/hidden", 1),
    ("npsp-mdapi", "Report", "not valid", 58),
    ("npsp-mdapi", "SecuritySettings", "undeclared: SecuritySettings/sessionSettings/enableXssProtection", 1),
    ("npsp-source", "CustomApplication", "not valid", 1),
    ("npsp-source", "CustomField", "undeclared: CustomField/displayLocationInDecimal", 1),
    ("npsp-source", "CustomFieldTranslation", "no type", 6492),
    ("npsp-source", "FeatureParameterBoolean", "no type", 18),
    ("npsp-source", "FeatureParameterDate", "no type", 1),
    ("npsp-source", "FeatureParameterInteger", "no type", 8),
    ("npsp-source", "LightningComponentBundle", "undeclared: LightningComponentBundle/targetConfigs/targetConfig", 10),
    ("npsp-source", "Report", "not valid", 2),
    ("sdr", "AiAgentDefinitionVersion", "undeclared: AiAgentDefinitionVersion/masterLabel, AiAgentDefinitionVersion/relatedAiAgentDefinition, AiAgentDefinitionVersion/versionNumber", 6),
    ("sdr", "ApplicationVisibility", "no type", 1),
    ("sdr", "ClassAccess", "no type", 3),
    ("sdr", "CustomField", "undeclared: CustomField/displayLocationInDecimal", 1),
    ("sdr", "CustomFieldTranslation", "no type", 2),
    ("sdr", "CustomObject", "undeclared: CustomObject/fields/displayLocationInDecimal", 2),
    ("sdr", "CustomObjectTranslation", "undeclared: CustomObjectTranslation/quickActions/quickActionParametersTranslation", 3),
    ("sdr", "CustomSite", "undeclared: CustomSite/allowGuestPaymentsApi", 15),
    ("sdr", "DigitalExperienceConfig", "no type", 6),
    ("sdr", "FieldPermission", "no type", 66),
    ("sdr", "ObjectPermission", "no type", 4),
    ("sdr", "TabSetting", "no type", 10),
    ("sdr", "WebApplication", "no type", 3),
];

/// `(corpus, root element, count)` of the documents strict parsing refuses as undeclared that
/// `parse_component` also refuses.
const EXPECTED_LENIENT_REFUSED: &[(&str, &str, usize)] = &[
    ("npsp-source", "LightningComponentBundle", 10),
    ("sdr", "CustomSite", 15),
];

/// `(corpus, [same leaves in the same order, same leaves in another order, leaves differ,
/// write failed, unreadable])` for the documents that parse strictly.
const EXPECTED_FIDELITY: &[(&str, [usize; 5])] = &[
    ("npsp-source", [1315, 381, 1422, 0, 0]),
    ("npsp-mdapi", [536, 111, 65, 0, 0]),
    ("sdr", [425, 30, 109, 0, 0]),
];

/// `(corpus, root element, count)` of the documents whose leaves differ after a write.
const EXPECTED_DIFFERING: &[(&str, &str, usize)] = &[
    ("npsp-mdapi", "ApexClass", 5),
    ("npsp-mdapi", "ApexPage", 1),
    ("npsp-mdapi", "CompanySettings", 1),
    ("npsp-mdapi", "CustomMetadata", 55),
    ("npsp-mdapi", "CustomObject", 1),
    ("npsp-mdapi", "PermissionSet", 1),
    ("npsp-mdapi", "StandardValueSet", 1),
    ("npsp-source", "ApexClass", 1035),
    ("npsp-source", "ApexComponent", 19),
    ("npsp-source", "ApexPage", 79),
    ("npsp-source", "ApexTrigger", 26),
    ("npsp-source", "AuraDefinitionBundle", 53),
    ("npsp-source", "CustomMetadata", 42),
    ("npsp-source", "CustomObjectTranslation", 56),
    ("npsp-source", "LightningComponentBundle", 112),
    ("sdr", "ApexClass", 33),
    ("sdr", "ApexPage", 6),
    ("sdr", "CustomObjectTranslation", 3),
    ("sdr", "LightningComponentBundle", 3),
    ("sdr", "PermissionSet", 20),
    ("sdr", "SharingCriteriaRule", 20),
    ("sdr", "SharingRules", 11),
    ("sdr", "Workflow", 11),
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

#[test]
fn written_documents_keep_their_leaves() {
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

    assert!(
        findings.is_empty(),
        "written documents differ from the pinned tables:\n{}",
        findings.join("\n")
    );
}
