//! The generated `documentation_table.rs`: the title of the documentation guide and the URL
//! of the page of each metadata type.

use super::model::Model;
use super::TypeKind;
use crate::documentation_pages::DocumentationPages;
use std::collections::BTreeSet;

/// The file of the documentation table, which the generated `lib.rs` declares as the private
/// module `documentation_table` and the hand-written `descriptor` module reads.
pub(super) const DOCUMENTATION_TABLE: &str = "documentation_table.rs";

/// Whether a type of `kind` has the page that the guide lists under the type's Salesforce
/// name: every kind has but a Tooling API record and an index of documents, which are no types
/// of the Metadata API whatever their names.
pub(super) fn has_page(kind: TypeKind) -> bool {
    match kind {
        TypeKind::MetadataComponent
        | TypeKind::Settings
        | TypeKind::MetadataBase
        | TypeKind::NestedValue
        | TypeKind::Enum => true,
        TypeKind::ToolingRecord | TypeKind::Index => false,
    }
}

/// The start that every one of `urls` has, up to and including its last `/`; empty when they
/// share none, and without a URL.
fn common_base<'u>(mut urls: impl Iterator<Item = &'u str>) -> &'u str {
    let Some(first) = urls.next() else {
        return "";
    };
    let shared = urls.fold(first.len(), |shared, url| {
        let same = first
            .bytes()
            .zip(url.bytes())
            .take_while(|(a, b)| a == b)
            .count();
        shared.min(same)
    });
    // `/` is one byte, so the cut is on a character boundary whatever follows it.
    let prefix = &first.as_bytes()[..shared];
    let end = prefix
        .iter()
        .rposition(|byte| *byte == b'/')
        .map_or(0, |slash| slash + 1);
    &first[..end]
}

/// The text of `documentation_table.rs`: one invocation of the generated crate's
/// `documentation_statics` macro, with the title of the guide, the start that every URL
/// shares, and a line for each page: the name of the type and the rest of its URL, in
/// ascending order of name. Without pages the guide and the start are empty.
pub(super) fn text(header: &str, pages: Option<&DocumentationPages>) -> String {
    let rows: Vec<(&str, &str)> = pages
        .into_iter()
        .flat_map(|pages| {
            pages
                .type_names()
                .filter_map(|name| Some((name, pages.url(name)?)))
        })
        .collect();
    let base = common_base(rows.iter().map(|(_, url)| *url));
    let guide = pages.map_or("", DocumentationPages::guide);
    let mut text = format!(
        "//{header}\n//! The title of the guide that documents the Metadata API, and the URL \
         of its page for each\n//! metadata type, by the name of the \
         type.\ncrate::descriptor::documentation_statics! {{\n    guide {guide:?}\n    base \
         {base:?}\n"
    );
    if rows.is_empty() {
        text.push_str("    pages {}\n");
    } else {
        text.push_str("    pages {\n");
        for (name, url) in rows {
            let rest = &url[base.len()..];
            text.push_str(&format!("        {name:?} {rest:?},\n"));
        }
        text.push_str("    }\n");
    }
    text.push_str("}\n");
    text
}

/// The names of `pages` that are the Salesforce name of no type of `model` whose descriptor
/// states a page, in ascending order. The generated crate finds such a page by its name alone.
///
/// A descriptor states a page for the kinds of type that [`has_page`] holds for.
pub(super) fn pages_of_no_type(model: &Model, pages: Option<&DocumentationPages>) -> Vec<String> {
    let Some(pages) = pages else {
        return Vec::new();
    };
    let named: BTreeSet<&str> = model
        .types
        .iter()
        .filter(|t| has_page(t.kind))
        .filter_map(|t| t.salesforce_name.as_deref())
        .collect();
    pages
        .type_names()
        .filter(|name| !named.contains(name))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_is_the_shared_start_up_to_its_last_slash() {
        let base = |urls: &[&'static str]| common_base(urls.iter().copied());
        assert_eq!(
            base(&["https://a.test/x/one.html", "https://a.test/x/only.html"]),
            "https://a.test/x/"
        );
        assert_eq!(
            base(&["https://a.test/x/one.html", "https://a.test/y/one.html"]),
            "https://a.test/"
        );
        assert_eq!(base(&["https://a.test/x/one.html"]), "https://a.test/x/");
        assert_eq!(base(&["https://a.test/x", "ftp://b.test/x"]), "");
        assert_eq!(base(&[]), "");
    }

    #[test]
    fn a_table_without_pages_has_an_empty_guide_and_no_page() {
        assert_eq!(
            text(" Generated.", None),
            "// Generated.\n//! The title of the guide that documents the Metadata API, and the \
             URL of its page for each\n//! metadata type, by the name of the \
             type.\ncrate::descriptor::documentation_statics! {\n    guide \"\"\n    base \
             \"\"\n    pages {}\n}\n"
        );
    }
}
