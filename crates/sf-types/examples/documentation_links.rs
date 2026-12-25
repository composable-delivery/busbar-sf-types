//! Link a metadata type to the page of Salesforce's Metadata API Developer Guide that
//! documents it, from a generated type, from a name or from a type of the registry.
//!
//! ```sh
//! cargo run -p busbar-sf-types --example documentation_links --features documentation-links,registry,apex
//! ```
//!
//! Limits:
//!
//! - The crate holds URLs and the title of the guide, and no text of the guide. It fetches
//!   nothing, so this program does not show that a page still exists.
//! - The URLs are a snapshot of the guide's index of pages, taken when the crate was
//!   generated.
//! - A type the index does not list by name has no URL. That does not say that Salesforce
//!   documents it nowhere.
//! - A page is per type. There is no URL for a field or an enum value, or per API version.

// region: link
/// Returns a Markdown link to the page of the type `name`, or `None` when the guide lists no
/// page under the name.
fn link(name: &str) -> Option<String> {
    use busbar_sf_types::descriptor::{documentation_guide_title, documentation_page_url};

    let url = documentation_page_url(name)?;
    Some(format!("[{name}, {}]({url})", documentation_guide_title()))
}
// endregion

const APEX_CLASS: &str = "https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html";

fn a_generated_type() {
    // region: generated-type
    use busbar_sf_types::descriptor::{documentation_guide_title, Described};
    use busbar_sf_types::metadata::apex::ApexClass;

    assert_eq!(
        ApexClass::DESCRIPTOR.documentation_url(),
        Some("https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html")
    );
    assert_eq!(documentation_guide_title(), "Metadata API Developer Guide");
    // endregion
}

fn a_registry_type() {
    // region: registry-type
    use busbar_sf_types::descriptor::documentation_page_url;
    use busbar_sf_types::registry;

    // From the suffix of a file to the page of its type, with no category feature.
    let class = registry::type_with_suffix("cls").expect("cls is the suffix of ApexClass");
    assert_eq!(
        class.documentation_url(),
        documentation_page_url("ApexClass")
    );
    let field = registry::type_with_suffix("field").expect("field is the suffix of CustomField");
    assert!(field
        .documentation_url()
        .is_some_and(|url| url.ends_with("/metadata-customfield.html")));

    // Some types of the registry have no page under their name.
    let without = registry::types()
        .iter()
        .filter(|t| t.documentation_url().is_none())
        .count();
    assert!(without > 0 && without < registry::types().len());
    // endregion
}

fn settings() {
    // region: settings
    use busbar_sf_types::descriptor::{documentation_page_url, settings_types};

    // `settings_types` lists every settings type, so no category feature is needed. Many have
    // a page of their own; this program sends the others to the page of `Settings`.
    let general = documentation_page_url("Settings").expect("the guide has a page for Settings");
    let pages: Vec<(&str, &str)> = settings_types()
        .iter()
        .map(|listing| {
            let own = documentation_page_url(listing.name());
            (listing.member(), own.unwrap_or(general))
        })
        .collect();
    let page_of = |member| {
        pages
            .iter()
            .find(|(m, _)| *m == member)
            .map(|(_, url)| *url)
    };
    assert!(page_of("Security").is_some_and(|url| url.ends_with("/metadata-securitysettings.html")));
    assert!(pages.iter().any(|(_, url)| *url == general));
    // endregion
}

fn main() {
    a_generated_type();
    a_registry_type();
    settings();

    let class = link("ApexClass").expect("the guide has a page for ApexClass");
    assert_eq!(
        class,
        format!("[ApexClass, Metadata API Developer Guide]({APEX_CLASS})")
    );
    // The name is matched as the guide writes it.
    assert_eq!(link("apexclass"), None);
    assert_eq!(link("NoSuchType"), None);
    println!("{class}");
}
