//! The generated `documentation_table.rs` and the pages that no generated type is named for,
//! on two pages written here and on the committed documentation pages.

use crate::generated::{committed_generation, committed_sources, fixture_source, sources};
use proc_macro2::{Delimiter, TokenTree};
use sf_typegen::declarations::{DeclarationSources, Generation, OutputCrate};
use sf_typegen::documentation_pages::DocumentationPages;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The file the generator writes.
const TABLE_FILE: &str = "documentation_table.rs";

/// What generating `sources` reports, and the text of the table it writes.
fn generated(sources: &DeclarationSources) -> (Generation, String) {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|e| panic!("{TABLE_FILE}: {e}"));
    (generation, text)
}

/// The string the literal `token` holds.
fn string(token: Option<TokenTree>) -> String {
    let Some(TokenTree::Literal(literal)) = token else {
        panic!("a string literal was expected, not {token:?}");
    };
    let literal: syn::LitStr = syn::parse_str(&literal.to_string()).expect("a string literal");
    literal.value()
}

/// Skips the word `word`.
fn word(token: Option<TokenTree>, word: &str) {
    assert!(
        matches!(&token, Some(TokenTree::Ident(ident)) if ident == word),
        "{word} was expected, not {token:?}"
    );
}

/// What the table text states: the title of the guide, and the URL of each page by name. The
/// text is one invocation of the macro `documentation_statics`, and a URL is the `base`
/// followed by what the page's line holds.
fn table(text: &str) -> (String, BTreeMap<String, String>) {
    let file = syn::parse_file(text).expect("the table is a Rust file");
    let [syn::Item::Macro(invocation)] = file.items.as_slice() else {
        panic!("the table is one macro invocation");
    };
    let path = &invocation.mac.path;
    assert_eq!(
        quote::quote!(#path).to_string(),
        "crate :: descriptor :: documentation_statics"
    );
    let mut tokens = invocation.mac.tokens.clone().into_iter();
    word(tokens.next(), "guide");
    let guide = string(tokens.next());
    word(tokens.next(), "base");
    let base = string(tokens.next());
    word(tokens.next(), "pages");
    let Some(TokenTree::Group(group)) = tokens.next() else {
        panic!("the pages are a group");
    };
    assert_eq!(group.delimiter(), Delimiter::Brace);
    assert!(tokens.next().is_none(), "the table ends after its pages");
    let mut pages = BTreeMap::new();
    let mut names = Vec::new();
    let mut rows = group.stream().into_iter();
    while let Some(first) = rows.next() {
        let name = string(Some(first));
        let url = format!("{base}{}", string(rows.next()));
        assert!(
            matches!(rows.next(), Some(TokenTree::Punct(comma)) if comma.as_char() == ','),
            "{name}"
        );
        names.push(name.clone());
        assert!(pages.insert(name.clone(), url).is_none(), "{name}");
    }
    assert!(
        names.windows(2).all(|pair| pair[0] < pair[1]),
        "the pages are in strictly ascending order of name"
    );
    (guide, pages)
}

/// Every page of `pages`, by name.
fn urls(pages: &DocumentationPages) -> BTreeMap<String, String> {
    pages
        .type_names()
        .map(|name| {
            let url = pages.url(name).expect("a listed type has a page");
            (name.to_owned(), url.to_owned())
        })
        .collect()
}

/// Two pages of one guide: of `ZzWidget`, which the fixture `additions` declares, and of
/// `ZzNowhere`, which it does not.
const TWO_PAGES: &str = r#"{
  "guide": "A Guide",
  "pages": {
    "ZzNowhere": "https://example.test/meta/results/nowhere.html",
    "ZzWidget": "https://example.test/meta/types/metadata-zzwidget.html"
  }
}"#;

#[test]
fn the_table_holds_every_page_and_the_page_of_no_generated_type_is_reported() {
    let pages = DocumentationPages::from_json(TWO_PAGES).expect("two pages");
    let (generation, text) =
        generated(&sources([fixture_source("additions")]).with_documentation_pages(pages));
    assert_eq!(
        text.lines().skip(3).collect::<Vec<&str>>(),
        [
            "crate::descriptor::documentation_statics! {",
            "    guide \"A Guide\"",
            "    base \"https://example.test/meta/\"",
            "    pages {",
            "        \"ZzNowhere\" \"results/nowhere.html\",",
            "        \"ZzWidget\" \"types/metadata-zzwidget.html\",",
            "    }",
            "}",
        ]
    );
    assert_eq!(generation.documentation_pages_of_no_type, ["ZzNowhere"]);
}

#[test]
fn without_documentation_pages_the_table_is_empty_and_nothing_is_reported() {
    let (generation, text) = generated(&sources([fixture_source("additions")]));
    assert_eq!(table(&text), (String::new(), BTreeMap::new()));
    assert_eq!(
        generation.documentation_pages_of_no_type,
        Vec::<String>::new()
    );
}

#[test]
fn the_committed_table_states_every_committed_page() {
    let sources = committed_sources();
    let pages = sources
        .documentation_pages()
        .expect("the committed documentation pages");
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/sf-types/src")
        .join(TABLE_FILE);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (guide, stated) = table(&text);
    assert_eq!(guide, pages.guide());
    assert_eq!(stated, urls(pages));
    assert_eq!(stated.len(), pages.len());
}

/// The committed pages whose name no generated type of the Metadata API has. The table holds
/// them, and `documentation_page_url` of the generated crate finds them by name; a change of this
/// list is a page that a descriptor starts or stops leading to.
const PAGES_OF_NO_TYPE: &[&str] = &[
    "AIConvSummarizationConfig",
    "AccountInsightsSettings",
    "AffinityScoreDefinition",
    "AiAgentScorerDefinition",
    "AllOrNoneHeader",
    "ArticleType",
    "AssessmentQuestion",
    "AssessmentQuestionSet",
    "BaseSharingRule",
    "CallOptions",
    "CriteriaBasedSharingRule",
    "DebuggingHeader",
    "EmbeddedServiceFieldService",
    "ExternalServicesSettings",
    "FieldMappingConfig",
    "FlexHierConfig",
    "FunctionReference",
    "FundraisingConfig",
    "GenAiPlanner",
    "GenAiPromptTemplate",
    "GenAiPromptTemplateActv",
    "GiftEntryGridTemplate",
    "MarketingObject",
    "OcrSampleDocument",
    "OcrTemplate",
    "OpportunityInsightsSettings",
    "OwnerSharingRule",
    "SessionHeader",
    "Settings",
    "SocialProfileSettings",
    "StageAssignment",
    "StageDefinition",
    "SurveyStyleSet",
    "SvcCatalogItemDef",
    "UiWidgetBundle",
    "UserAccessPolicy",
    "UserProfileSearchScope",
    "WorkSkillRouting",
];

#[test]
fn the_committed_pages_of_no_generated_type_are_these() {
    let generation = committed_generation();
    assert_eq!(generation.documentation_pages_of_no_type, PAGES_OF_NO_TYPE);
    // Every other page is the Salesforce name of a generated type.
    let sources = committed_sources();
    let pages = sources
        .documentation_pages()
        .expect("the committed documentation pages");
    let named = pages
        .type_names()
        .filter(|name| {
            generation
                .types
                .iter()
                .any(|t| t.salesforce_name.as_deref() == Some(name))
        })
        .count();
    assert_eq!(named + PAGES_OF_NO_TYPE.len(), pages.len());
}
