//! What the `documentation-links` feature adds: the URL of the page of the Metadata API
//! Developer Guide that documents a type, compared with the committed
//! `sf-typegen/schema/documentation-pages.json` over the whole catalog and the whole registry.

use busbar_sf_types::descriptor::{
    catalog, documentation_guide_title, documentation_page_url, Described, TypeDescriptor, TypeKind,
};
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::packaging::packages::InstalledPackageBundleVersion;
use busbar_sf_types::registry;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The committed file of the pages.
fn pages_file() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sf-typegen/schema/documentation-pages.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is JSON: {error}", path.display()))
}

/// The URL of each page of the committed file, by the name of its type.
fn pages() -> BTreeMap<String, String> {
    pages_file()["pages"]
        .as_object()
        .expect("pages is an object")
        .iter()
        .map(|(name, url)| {
            let url = url.as_str().expect("a page is a URL");
            (name.clone(), url.to_owned())
        })
        .collect()
}

#[test]
fn the_guide_and_every_page_are_those_of_the_committed_file() {
    assert_eq!(
        Some(documentation_guide_title()),
        pages_file()["guide"].as_str(),
        "the title of the guide"
    );
    let pages = pages();
    assert!(!pages.is_empty());
    for (name, url) in &pages {
        assert_eq!(documentation_page_url(name), Some(url.as_str()), "{name}");
    }
}

#[test]
fn a_name_the_file_does_not_list_has_no_page() {
    let pages = pages();
    for name in [
        "",
        "NoSuchType",
        "apexclass",
        "ApexClass ",
        "ApexClas",
        "ApexClasss",
    ] {
        assert!(!pages.contains_key(name), "{name:?} is not in the file");
        assert_eq!(documentation_page_url(name), None, "{name:?}");
    }
}

#[test]
fn every_descriptor_states_the_page_under_its_salesforce_name_unless_it_is_no_metadata_type() {
    let pages = pages();
    // The numbers of descriptors with a page, of no Metadata API kind under the name of a
    // page, and of a Metadata API kind with no page.
    let (mut with_page, mut excluded, mut without_page) = (0_usize, 0_usize, 0_usize);
    for descriptor in catalog().types() {
        let listed = descriptor
            .salesforce_name()
            .and_then(|name| pages.get(name))
            .map(String::as_str);
        let no_metadata_type =
            matches!(descriptor.kind(), TypeKind::ToolingRecord | TypeKind::Index);
        let expected = if no_metadata_type { None } else { listed };
        assert_eq!(
            descriptor.documentation_url(),
            expected,
            "{}",
            descriptor.rust_name()
        );
        match (expected, listed) {
            (Some(_), _) => with_page += 1,
            (None, Some(_)) => excluded += 1,
            (None, None) => without_page += 1,
        }
    }
    assert!(with_page > 0, "a descriptor states a page");
    assert!(
        without_page > 0,
        "a descriptor of a Metadata API kind has no page"
    );
    // No generated Tooling record or index has the name of a page; the hand-built descriptors
    // of the next test show the rule.
    assert_eq!(excluded, 0);
}

#[test]
fn a_type_that_is_no_metadata_type_has_no_page_whatever_its_name() {
    assert!(documentation_page_url("ApexClass").is_some());
    assert_eq!(
        ApexClass::DESCRIPTOR.documentation_url(),
        documentation_page_url("ApexClass")
    );
    for kind in [TypeKind::ToolingRecord, TypeKind::Index] {
        let descriptor =
            TypeDescriptor::new("ApexClass", Some("ApexClass"), kind, "tests", "tests");
        assert_eq!(descriptor.documentation_url(), None, "{kind:?}");
    }
    let nested = TypeDescriptor::new(
        "ApexClass",
        Some("ApexClass"),
        TypeKind::NestedValue,
        "tests",
        "tests",
    );
    assert_eq!(
        nested.documentation_url(),
        documentation_page_url("ApexClass")
    );
    let unnamed = TypeDescriptor::new(
        "ApexClass",
        None,
        TypeKind::MetadataComponent,
        "tests",
        "tests",
    );
    assert_eq!(unnamed.documentation_url(), None);
    assert_eq!(
        InstalledPackageBundleVersion::DESCRIPTOR.kind(),
        TypeKind::ToolingRecord
    );
    assert_eq!(
        InstalledPackageBundleVersion::DESCRIPTOR.documentation_url(),
        None
    );
}

#[test]
fn every_registry_type_states_the_page_under_its_name() {
    let pages = pages();
    let mut with_page = 0_usize;
    for registered in registry::types() {
        let listed = pages.get(registered.name()).map(String::as_str);
        assert_eq!(
            registered.documentation_url(),
            listed,
            "{}",
            registered.name()
        );
        with_page += usize::from(listed.is_some());
    }
    assert!(with_page > 0, "a registry type has a page");
    // `Settings` is a registry type and the name of no generated type.
    assert_eq!(catalog().types_named("Settings").count(), 0);
    let settings = registry::type_named("Settings").expect("the registry lists Settings");
    assert_eq!(
        settings.documentation_url(),
        pages.get("Settings").map(String::as_str)
    );
    assert!(settings.documentation_url().is_some());
}
