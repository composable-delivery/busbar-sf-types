//! `DeclarationSources::with_documentation_pages`: a generated type whose Salesforce name has
//! a page gets a doc comment that links to it, and the committed pages match the committed
//! types as pinned.

use crate::generated::{committed_generation, fixture_source, generate_from, sources, Generated};
use sf_typegen::declarations::TypeKind;
use sf_typegen::documentation_pages::DocumentationPages;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use syn::{Attribute, Expr, Item, Lit, Meta};

/// Pages for `types`, each named `<type>.htm`, of a guide titled `The Guide`.
fn pages(types: &[&str]) -> DocumentationPages {
    let entries: Vec<String> = types
        .iter()
        .map(|name| format!(r#"{{"text": "{name}", "a_attr": {{"href": "{name}.htm"}}}}"#))
        .collect();
    let guide = format!(
        r#"{{"deliverable": "guide", "doc_title": "The Guide",
            "version": {{"release_version": "68.0", "version_url": "atlas.guide"}},
            "toc": [{{"text": "Metadata Types", "children": [{}]}}]}}"#,
        entries.join(",")
    );
    DocumentationPages::from_guide(&guide).expect("a guide")
}

/// The lines of the doc comment `attributes` hold, each without its leading space.
fn doc_lines(attributes: &[Attribute]) -> Vec<String> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"))
        .filter_map(|attribute| match &attribute.meta {
            Meta::NameValue(pair) => match &pair.value {
                Expr::Lit(literal) => match &literal.lit {
                    Lit::Str(text) => Some(text.value().trim_start().to_owned()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The doc comment of the one generated struct or enum named `name`.
fn doc_of(generated: &Generated, name: &str) -> Vec<String> {
    let found: Vec<Vec<String>> = generated
        .items()
        .filter_map(|item| match item {
            Item::Struct(item) if item.ident == name => Some(doc_lines(&item.attrs)),
            Item::Enum(item) if item.ident == name => Some(doc_lines(&item.attrs)),
            _ => None,
        })
        .collect();
    match found.as_slice() {
        [one] => one.clone(),
        other => panic!("{} items are named {name}", other.len()),
    }
}

fn exemplar_with(types: &[&str]) -> Generated {
    generate_from(sources([fixture_source("exemplar")]).with_documentation_pages(pages(types)))
}

#[test]
fn a_type_with_a_page_names_itself_and_links_to_the_page() {
    let generated = exemplar_with(&["ApexTrigger"]);
    assert_eq!(
        doc_of(&generated, "ApexTrigger"),
        [
            "The Metadata API type `ApexTrigger`.",
            "",
            "Salesforce documents it in the [The Guide](https://developer.salesforce.com/docs/atlas.guide/guide/ApexTrigger.htm).",
        ]
    );
}

#[test]
fn an_enum_with_a_page_links_to_it() {
    let generated = exemplar_with(&["ApexCodeUnitStatus"]);
    assert_eq!(
        doc_of(&generated, "ApexCodeUnitStatus").last().map(String::as_str),
        Some("Salesforce documents it in the [The Guide](https://developer.salesforce.com/docs/atlas.guide/guide/ApexCodeUnitStatus.htm).")
    );
}

#[test]
fn a_type_without_a_page_and_every_type_without_pages_has_no_doc_comment() {
    let generated = exemplar_with(&["ApexTrigger"]);
    assert_eq!(doc_of(&generated, "ApexCodeUnitStatus"), [""; 0]);
    let without = generate_from(sources([fixture_source("exemplar")]));
    assert_eq!(doc_of(&without, "ApexTrigger"), [""; 0]);
}

/// `PackageVersion` is a record of the Tooling API in the exemplar, so a page of the Metadata
/// API guide with its name is the page of another type.
#[test]
fn a_tooling_record_is_not_linked_to_a_page_with_its_name() {
    let generated = exemplar_with(&["PackageVersion", "ApexTrigger"]);
    assert_eq!(
        generated.descriptor("PackageVersion").kind,
        TypeKind::ToolingRecord
    );
    assert_eq!(doc_of(&generated, "PackageVersion"), [""; 0]);
}

#[test]
fn a_description_of_the_overlays_comes_before_the_link() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let overlays = directory.path().join("overlays.toml");
    fs::write(&overlays, "[ApexTrigger]\ndescription = \"A trigger.\"\n").expect("an overlay file");
    let generated = generate_from(
        sources([fixture_source("exemplar")])
            .with_overlays(overlays)
            .with_documentation_pages(pages(&["ApexTrigger"])),
    );
    assert_eq!(
        doc_of(&generated, "ApexTrigger"),
        [
            "A trigger.",
            "",
            "Salesforce documents it in the [The Guide](https://developer.salesforce.com/docs/atlas.guide/guide/ApexTrigger.htm).",
        ]
    );
}

/// The pages of the committed file that name no generated type of the Metadata API. A name
/// that leaves this list is a type that is now generated; a name that joins it is a type
/// Salesforce documents and the declarations lack, or a page that is about no one type.
const PAGES_WITHOUT_A_TYPE: &[&str] = &[
    "AccountInsightsSettings",
    "AffinityScoreDefinition",
    "ArticleType",
    "AssessmentQuestion",
    "AssessmentQuestionSet",
    "BaseSharingRule",
    "CriteriaBasedSharingRule",
    "EmbeddedServiceFieldService",
    "EventDelivery",
    "EventSubscription",
    "ExternalDataTransportFieldTemplate",
    "ExternalDataTransportObjectTemplate",
    "ExternalServicesSettings",
    "FieldMappingConfig",
    "FunctionReference",
    "FundraisingConfig",
    "GenAiPlanner",
    "GenAiPromptTemplate",
    "GenAiPromptTemplateActv",
    "GiftEntryGridTemplate",
    "GlobalPicklist",
    "GlobalPicklistValue",
    "MapAndLocationSettings",
    "MarketingObject",
    "NamedFilter",
    "OcrSampleDocument",
    "OcrTemplate",
    "OpportunityInsightsSettings",
    "OrgPreferenceSettings",
    "OwnerSharingRule",
    "RpaRobotPoolMetadata",
    "Settings",
    "SocialProfileSettings",
    "StageAssignment",
    "StageDefinition",
    "SvcCatalogItemDef",
    "UserAccessPolicy",
    "UserProfileSearchScope",
    "WarrantyLifeCycleMgmtSettings",
    "WorkSkillRouting",
];

#[test]
fn the_committed_pages_name_the_committed_types_but_for_the_pinned_ones() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/documentation-pages.json");
    let text = fs::read_to_string(&file).expect("the committed documentation pages");
    let pages = DocumentationPages::from_json(&text).expect("a documentation pages file");
    assert_eq!(
        pages.to_json(),
        text,
        "the file is as the command writes it"
    );
    let generated: BTreeSet<&str> = committed_generation()
        .types
        .iter()
        .filter(|t| !matches!(t.kind, TypeKind::ToolingRecord | TypeKind::Index))
        .filter_map(|t| t.salesforce_name.as_deref())
        .collect();
    let without: Vec<&str> = pages
        .type_names()
        .filter(|name| !generated.contains(name))
        .collect();
    assert_eq!(without, PAGES_WITHOUT_A_TYPE);
    assert_eq!(pages.len(), 590);
}
