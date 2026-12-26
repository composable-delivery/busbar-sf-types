---
id: documentation-links
name: Links from a metadata type to its documentation page
status: preview
cargo_features: [documentation-links]
in_default: false
in_full: true
modules: ["busbar_sf_types::descriptor", "busbar_sf_types::registry"]
introduced: { release: 0.0.2, prs: [pending] }
changed:
  - { release: 0.0.2, pr: pending, summary: "feature added: the generator writes the table of pages; documentation_page_url, documentation_guide_title, TypeDescriptor::documentation_url and, with registry, RegisteredType::documentation_url" }
docs: [docs/how-to/link-a-type-to-its-documentation.md, docs/reference/features.md, docs/reference/modules.md, docs/how-to/choose-features.md, docs/explanation/how-the-types-are-generated.md, docs/index.md, CHANGES-0.0.2.md, README.md, crates/sf-types/README.md]
examples: [crates/sf-types/examples/documentation_links.rs]
tests: [crates/sf-types/tests/documentation_links.rs, sf-typegen/tests/it/documentation_table.rs, sf-typegen/tests/it/documentation_pages.rs]
benches: []
depends_on: [descriptor-and-org-support, type-generation-and-coverage, registry]
---
# Links from a metadata type to its documentation page

## What it is

With the opt-in Cargo feature `documentation-links`, the crate holds the title of Salesforce's Metadata API Developer Guide and the URL of each page its index lists, 748 pages in the committed `sf-typegen/schema/documentation-pages.json`. It holds no text of the guide. The table is generated (`crates/sf-types/src/documentation_table.rs`) and the lookup is by exact name. The feature only adds items.

It is a record of its own because it has its own Cargo feature and input. It adds one method to types of the `registry` record, which `registry` must enable.

API surface:
- `descriptor::documentation_page_url(name)`, `descriptor::documentation_guide_title()`.
- `TypeDescriptor::documentation_url()`: the page under the Salesforce name; `None` for `ToolingRecord` and `Index` kinds.
- With `registry`: `registry::RegisteredType::documentation_url()`.

In a build of `all-types`, 496 of 694 metadata component descriptors, 185 of 306 settings types and 415 of 568 top-level registry types have a page (counted at 0.0.2 with a temporary program).

## Jobs to be done

The users and the value here are inference; no user request is on record.

1. **Editor or language-server author.** When a user has a metadata file open, I want the page for its type, so hover and "open documentation" work without my keeping a table of URLs.
2. **AI agent builder.** When an agent reads or writes a type, I want a URL it can fetch for that type, so it does not guess one.
3. **Tool builder** (busbar-sf-api and others). When I report a finding or an unsupported type, I want to attach the reference.
4. **Documentation tooling.** When I generate an inventory of a project, I want each type linked.

## What you can build on it

- Hover and command-palette links in an editor.
- A `docs` field in the output of a lint or MCP tool.
- A project inventory in Markdown with a link per type, from file suffixes through the registry, with no category feature.

busbar-sf-api does not use it: a search of its `crates/` for these names found nothing.

## How it compares

The same links can be built by hand from the guide's index. The generated types' rustdoc also carries them, but a program cannot read rustdoc. No survey of other tools was made.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | pending | Feature added |

## Evidence

- `crates/sf-types/tests/documentation_links.rs` (needs `all-types` and `registry`): every page against the committed file, every descriptor and registry type.
- Unit tests in `descriptor/documentation/page.rs`; generator tests in `sf-typegen/tests/it/documentation_table.rs` and `documentation_pages.rs`.
- Example `examples/documentation_links.rs`, run by `scripts/run-examples.mjs`.
- `.github/workflows/update-types.yml` refreshes the file of pages.

## Documentation state

As of 0.0.2: guide `docs/how-to/link-a-type-to-its-documentation.md`, its blocks taken from the example; rustdoc; the release notes.

## Gaps and risks

- URLs are a snapshot. Nothing in the tests or the example requests one, so a moved page is not seen until the index is downloaded again.
- The match is by name alone: a nested type or a base type gets the page of the same name, for example `Error`, `DeployResult` and `SharedTo`. Whether each such page documents that type was not checked.
- A descriptor built by hand under a listed name gets its URL, unlike `declared_by`, which answers only for generated descriptors.
- No page for a field, an enum value or an API version.

## Benchmark needs

- Binary size: 748 URLs, about 87 KB of URL text before names and references; compiled size not measured. `benchmarks/scripts/compile-cost.mjs` has a set for the feature.
- Lookup is a binary search; not worth a benchmark.

## Open questions

1. Should something check the URLs, for example in the nightly update workflow?
2. Should a type without a page of its own, such as many settings types, fall back to a parent page in the library? Today the caller decides.
