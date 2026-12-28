---
title: Link a metadata type to its documentation page
description: Get the URL of the page of the Metadata API Developer Guide that documents a type, from a descriptor, a name or a registry type.
---

# Link a metadata type to its documentation page

With the `documentation-links` feature, the crate holds the URL of the page of Salesforce's Metadata API Developer Guide for each metadata type the guide lists. Use it for a hover in an editor, a link beside a finding, or a reference an agent can follow.

The crate holds URLs and the title of the guide, and no text of the guide. It fetches nothing.

## Enable the features

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = [
    "documentation-links",
    "registry", "apex",
] }
```

`registry` adds `documentation_url` to the types of the [registry](./look-up-a-metadata-type.md). `apex` stands for the [category features](./choose-features.md) of the generated types you ask about. `documentation_page_url` needs neither.

## From a generated type

<!-- example: crates/sf-types/examples/documentation_links.rs#generated-type -->
```rust
use busbar_sf_types::descriptor::{documentation_guide_title, Described};
use busbar_sf_types::metadata::apex::ApexClass;

assert_eq!(
    ApexClass::DESCRIPTOR.documentation_url(),
    Some("https://developer.salesforce.com/docs/platform/api-metadata/references/meta-types/metadata-apexclass.html")
);
assert_eq!(documentation_guide_title(), "Metadata API Developer Guide");
```

`documentation_url` is `None` when the type has no Salesforce name, when the guide lists no page under the name, and for a Tooling API record or an index, which are not types of the Metadata API.

## From a name

The name is matched exactly. This function makes a Markdown link, or nothing:

<!-- example: crates/sf-types/examples/documentation_links.rs#link -->
```rust
/// Returns a Markdown link to the page of the type `name`, or `None` when the guide lists no
/// page under the name.
fn link(name: &str) -> Option<String> {
    use busbar_sf_types::descriptor::{documentation_guide_title, documentation_page_url};

    let url = documentation_page_url(name)?;
    Some(format!("[{name}, {}]({url})", documentation_guide_title()))
}
```

## From the registry

A registry type needs no category feature, so a tool that only walks files can link each one.

<!-- example: crates/sf-types/examples/documentation_links.rs#registry-type -->
```rust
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
```

## For every settings type

<!-- example: crates/sf-types/examples/documentation_links.rs#settings -->
```rust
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
```

The whole program is [`examples/documentation_links.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/documentation_links.rs).

## What it does not do

- It does not give a page for a field or an enum value, or for an API version.
- It does not check that a page exists. The URLs are those of the guide's index of pages when the crate was generated.
- It does not say that a type without a URL is undocumented. The index lists no page under its name.
- It does not give descriptions. For the text of a page, open it.
