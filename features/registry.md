---
id: registry
name: Metadata type registry (source-deploy-retrieve table)
status: preview
cargo_features: [registry]
in_default: false
in_full: true
modules: ["busbar_sf_types::registry"]
introduced: { release: 0.0.2, prs: [113] }
changed:
  - { release: 0.0.2, pr: 113, summary: "child_components and type_with_id added; public API fixes; quick-xml 0.42 limits; settings types map to Settings via type_of; legacy-suffix semantics documented (commits 34fe1c6b, d72692a0, 12da7dee, ab5f2a04, 8d25694a, 62c3b1ea, 08ef4bc0)" }
  - { release: 0.0.2, pr: 128, summary: "canonical digests read registry child types through registry::type_of (carried to main by #113)" }
  - { release: 0.0.2, pr: 131, summary: "generator reads uniqueIdElement and the beta permission-set preset to mark 44 lists as sets (carried to main by #113)" }
  - { release: 0.0.2, pr: 132, summary: "registry tests read retrieved documents as inputs (carried to main by #113)" }
  - { release: 0.0.2, pr: pending, summary: "full now enables it: full is every feature of the crate, checked by sf-typegen/tests/it/feature_groups.rs" }
  - { release: 0.0.2, pr: pending, summary: "child_components refuses a document over Limits::DEFAULT.max_input_bytes() and a document type declaration" }
  - { release: 0.0.2, pr: pending, summary: "RegisteredType::documentation_url with documentation-links (record documentation-links)" }
  - { release: 0.0.2, pr: pending, summary: "source-deploy-retrieve 13.20.0: 25 more types; transport, exclude_from_manifest, enrichment and the computeApp, d360 and enrichment strategies" }
docs:
  - docs/how-to/look-up-a-metadata-type.md
  - docs/how-to/choose-features.md
  - docs/reference/features.md
  - docs/reference/modules.md
  - docs/explanation/documents-and-components.md
  - docs/explanation/how-the-types-are-generated.md
  - docs/how-to/upgrade-from-0-0-1.md
  - CHANGES-0.0.2.md
  - ATTRIBUTION.md
  - README.md
examples: [crates/sf-types/examples/registry.rs]
tests:
  - crates/sf-types/tests/hostile_input.rs
  - crates/sf-types/tests/registry.rs
  - crates/sf-types/tests/registry_full.rs
  - crates/sf-types/tests/registry_file/mod.rs
  - crates/sf-types/tests/canonical/main.rs
  - sf-typegen/tests/it/declarations/generation/registry_documents.rs
benches: []
depends_on: [descriptor-and-org-support]
---
# Metadata type registry (source-deploy-retrieve table)

## What it is

The `registry` module is a static Rust table generated from Salesforce's
source-deploy-retrieve (SDR) `metadataRegistry.json`. The file is vendored unchanged with
its Apache-2.0 licence under `sf-typegen/registry/source-deploy-retrieve/` and pinned at
the commit of SDR 13.20.0, `2360c8cabba48714bb79df2c75a8024d6da6751d` (`registry::SOURCE_COMMIT`,
`crates/sf-types/src/registry/table.rs:8`). It holds 568 top-level types with their child
types nested. For each type it gives the directory, suffix, folder, child, and strategy
facts that SDR uses. It names strategies but applies none of them. It does not resolve
files and does not convert between source and metadata formats (`docs/index.md:72`). The
feature is `registry = []`: it has no dependencies and needs no category feature
(`crates/sf-types/Cargo.toml`, `src/lib.rs:224-225`). It is outside `default`;
`full` enables it.

API surface (`crates/sf-types/src/registry/mod.rs`):
- Lookups: `types()`, `type_named`, `type_with_id`, `type_with_suffix` (legacy suffixes too; child indexes tried after top level), `types_in(dir)`, `strict_directory`, `parent_of`, `type_of(&TypeDescriptor)`.
- `RegisteredType` (`registered_type.rs`): `id`, `name`, `directory_name`, `suffix`, `meta_file_suffix`, `legacy_suffix`, `in_folder`, `folder_type`/`folder()`, `folder_content_type`/`folder_content()`, `strict_directory_name`, `version_separator`, `unique_id_element`, `xml_element_name`, `is_addressable`, `unaddressable_without_parent`, `supports_wildcard_and_name`, `supports_partial_delete`, `alias_for`/`alias()`, `ignore_parent_name`, `children()`, `adapter`, `transformer`, `decomposition`, `recomposition`, `transport`, `exclude_from_manifest`, `enrichment`, `descriptor()`.
- Strategy name enums: `Adapter`, `Transformer`, `Decomposition`, `Recomposition`, `Transport` (`strategy.rs`).
- `Enrichment` (`registered_type.rs`): what an enrichment type is attached to.
- `child_components(parent, xml) -> Result<_, XmlError>`, bounded by `CHILDREN_MAX_DEPTH` = 128, `CHILDREN_MAX_NAME_LEN` = 255 and `CHILDREN_MAX` = 100_000 (`children.rs:13-23`).
- `SOURCE_COMMIT`.

The generator side lives in `sf-typegen/src/registry/` (`raw`, `checked`, `command`,
`describe`, `describe_check`, `render`) with the `metadata_registry` binary. It validates
the raw JSON and compares it with a captured `describeMetadata` at API 68.0.

## Jobs to be done

1. **Rust tool builder.** When I write a Rust CLI or service that walks a Salesforce project, I want to classify each file by suffix and directory and find its parent type, so I can do it without shelling out to `sf` or copying SDR's JSON by hand. Evidence: SDR ships the registry only as a Node package ([SDR HANDBOOK](https://raw.githubusercontent.com/forcedotcom/source-deploy-retrieve/HEAD/HANDBOOK.md)). The search for a Rust equivalent was shallow, so that part is inference.
2. **Deploy-archive builder (busbar-sf-api).** When I hold typed components, I want each one's directory, suffix, adapter and parent, so I can lay it out in a deployable zip. Evidence: `busbar-sf-api/crates/sf-metadata/src/component_archive.rs` imports `registry::{self, Adapter, RegisteredType}` and calls `type_of`, `parent_of`, `type_named` and `types()` (12 `registry::` call sites, behind `typed = ["busbar-sf-types/registry", ...]` in `crates/sf-metadata/Cargo.toml:20`).
3. **CI / DevOps engineer.** When a change touches a parent document such as a CustomObject, I want to list the child components inside it (fields, list views), so I can build a precise `package.xml` or a targeted delta. Evidence: `child_components`. That a Rust delta tool is wanted is inference; sfdx-git-delta covers this job in Node today.
4. **Platform / ISV team.** When I target an org, I want to know which of my types it does not declare, so I can catch "unsupported type" deploy failures early. Evidence: `descriptor::OrgSupport` needs `metadata_api` + `registry` (`CHANGES-0.0.2.md:35,346`). Users hit missing-type errors in SDR itself ([forcedotcom/cli #2634](https://github.com/forcedotcom/cli/issues/2634); SDR's own [error text](https://cdn.jsdelivr.net/npm/@salesforce/source-deploy-retrieve@12.32.6/messages/sdr.md)).
5. **Agent / MCP tool builder.** When an agent writes metadata files, I want an exact table of directories and suffixes, so I can ground where files go without hallucinated paths. This job is inference.

## What you can build on it

- **Deploy archive assembly.** busbar-sf-api already does this in `sf-metadata::component_archive`. Its test asserts that `placed().count() + refused == registry::types().len()`, so every registry type is either placed or refused deliberately.
- **Path classifier CLI or library** ("what type is this file, what is its parent"). It needs only `type_with_suffix`, `types_in`, `strict_directory` and `parent_of`.
- **Delta `package.xml` generator** using `child_components` for child-level diffs. The decomposition rules (for example, decomposed CustomObject directories) must be written by the builder, because the crate only names them.
- **Org-readiness CI gate** using `OrgSupport` together with the registry.
- **MCP server** offering "type of path", "children of document" and "does org support type".
- **WASM viewer or linter.** The module has no dependencies apart from quick-xml for `child_components`. Whether it compiles to wasm32 has not been verified.
- **Registry drift monitor** that compares `SOURCE_COMMIT` with the latest SDR release. This would be maintainer tooling.

## How it compares

- **SDR (TypeScript)** is the canonical source and also implements the strategies (conversion, decomposition). This crate copies SDR's data, not its behaviour. "SDR's data for Rust" describes it accurately; "SDR for Rust" does not. ([SDR types.d.ts](https://cdn.jsdelivr.net/npm/@salesforce/source-deploy-retrieve@12.32.7/lib/src/registry/types.d.ts))
- **sfdx-git-delta** builds on SDR and inherits its type gaps (for example, issue #604, a missing type; [issue index](https://issues.ecosyste.ms/hosts/GitHub/repositories/scolladon%2Fsfdx-git-delta/issues?page=3)).
- **Rust crates:** [rustforce](https://docs.rs/rustforce) (REST only), [cirrus-metadata](https://docs.rs/cirrus-metadata) (SOAP client), and sfrx (wraps the CLI). None of them offers a type registry, based on one search, so this is not verified.
- **Salesforce DX MCP / Metadata API Context** ([docs](https://developer.salesforce.com/docs/platform/sfdx-dev/guide/sfdx-dev-mcp-use-core-tools.html)) run on the Node CLI.
- **Table stakes:** the directory, suffix and child data. Anyone can read SDR's JSON.
- **Differentiators (inference):** native Rust with no Node runtime. The same crate also holds the typed structs, the lossless `Document`, and `OrgSupport`. `type_of` links a generated type to its registry entry, including the `Settings` mapping.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | #113 (authored on the 0.0.2 branch; commits c1bea0bd, 34fe1c6b, d72692a0 appear in its commit list) | Feature introduced: table, lookups, `RegisteredType`, strategy enums; then `child_components`, `type_with_id`, API fixes |
| 0.0.2 | #113 | 12da7dee quick-xml 0.42.0 limits; ba3cb404 describeMetadata recaptured at 68.0 for the describe check |
| 0.0.2 | #113 | ab5f2a04 settings types map to `Settings`; `TypeDescriptor::registry_type_name()` / `settings_member()` |
| 0.0.2 | #113 | 8d25694a, 62c3b1ea, 08ef4bc0 legacy-suffix and `registry_type_name` documentation |
| 0.0.2 | pending | Registry taken from source-deploy-retrieve 13.20.0, with the fields and strategies it adds |
| 0.0.2 | #113 | 4052fb4f module docs corrected; 93f48794 docs site with the look-up how-to |
| 0.0.2 | #128 (into fix/generated-type-references, to main via #113) | Canonical digests use registry children through `type_of` |
| 0.0.2 | #131 (into fix/omissions-proved-by-the-retrieve, to main via #113) | Generator reads set semantics for 44 lists from `uniqueIdElement` and the beta preset |
| 0.0.2 | #132 (stacked on #131, to main via #113) | Registry tests read retrieved documents |

The early registry commits carry no PR number in their subjects. #113 is the PR whose
commit list contains them (`gh pr view 113 --json commits`). Its file list is truncated
at 100 by the API, so the file-level match was not checked.

## Evidence

- `crates/sf-types/tests/registry.rs`: 34 tests (ApexClass directory and adapter, CustomObject decomposition, child to parent, legacy suffixes, `child_components`). Requires `registry`.
- `crates/sf-types/tests/registry_full.rs` (`all-types` + `registry`): `WITHOUT_DESCRIPTOR = 81` registry types have no generated descriptor (line 7). This is a tripwire that changes whenever SDR or the generated types change. Every descriptor maps to a component of the same name.
- `tests/canonical` requires `registry`. `settings_types`, `org_support` and `org_support_baseline` exercise `type_of` and `OrgSupport`.
- CI runs `cargo test` with `all-types,...,registry,...` (`.github/workflows/ci.yml:195,200,219`).
- Doctests in `registry/mod.rs` and `children.rs`. Example: `examples/canonical_tree.rs`.
- Generator: `sf-typegen/tests/it/declarations/generation/registry_documents.rs` with fixtures `registry_children/` and `registry_shared_child_name/`.
- Benches: none. No file in `crates/sf-types/benches/` uses `registry`. The `canonical` bench uses `canonical` without `registry`. No property tests.

## Documentation state

As of the 0.0.2 release branches. Guide: `docs/how-to/look-up-a-metadata-type.md`. Example: `crates/sf-types/examples/registry.rs`, run in CI.

The guide covers the lookups, the shared suffixes, classifying files (by rules the example states as its own) and `child_components` with its limits; its blocks are regions of the example.

Still open: the module takes no path and converts no project; the accessors of the strategy names and the refresh of the vendored registry are in rustdoc or nowhere.

## Gaps and risks

- The table holds names, not behaviour. Users expecting `sf project convert` semantics must write decomposition and placement themselves.
- Freshness: the data is pinned to one SDR commit. CI's regeneration check (`ci.yml:70-105`) covers `@salesforce/types`, not the vendored SDR file, so no automated check compares against upstream SDR (none found in the workflows). New Salesforce types reach the table only through a manual refresh.
- `type_with_suffix` is ambiguous for shared suffixes. Use `types_in`, `strict_directory` or the id when you need an exact answer.
- `type_of(SecuritySettings)` returns `Settings`, which has no descriptor. `IndustriesManufacturingSettings` is a documented exception. Both are easy to trip over.
- `registry_type_name` can be a child type that is unaddressable without its parent (for example, `CustomFieldTranslation`).
- `OrgSupport` also needs `registry`. A user who enables type categories alone gets neither.
- `WITHOUT_DESCRIPTOR = 81` is a hard-coded tripwire. Any SDR or type refresh changes it, which is intended, but it adds churn.
- Removing `MetadataType::IS_FOLDER_TYPE` / `SUPPORTS_WILDCARD` (`CHANGES-0.0.2.md:139`) is a breaking change. Their replacements require this feature.

## Benchmark needs

None exist today. Worth measuring:
- `type_named`: top-level (binary search) versus child names (linear scan over all children), for all 568 types plus every child name.
- `type_with_id`: first call, including the `OnceLock` index build, versus warm calls.
- `type_with_suffix` over every suffix and legacy suffix, including misses.
- Classifying a whole project, for example 10k, 100k and 1M file paths through suffix, directory and parent. This is the realistic downstream workload.
- `child_components` on CustomObject documents with 10, 500 and 5,000 fields and list views, a deeply nested document near `CHILDREN_MAX_DEPTH`, and a document at `CHILDREN_MAX`. Measure time and allocations.
- Compile time and binary size added by `registry` alone (about 700 lines of const data), with `default-features = false`.
- busbar-sf-api archive placement for N components, as an end-to-end scenario.

## Open questions for the maintainers

1. Settled for 0.0.2: `full` enables `registry`.
2. What is the policy and cadence for refreshing the vendored SDR file? Should CI flag when `SOURCE_COMMIT` falls behind the latest SDR release?
3. Should `type_with_suffix` return every candidate (an iterator) instead of one arbitrary type?
4. Is a typed resolver for source paths (decomposition and placement) in scope for this crate, or does it belong in busbar-sf-api, with `component_archive.rs` as the reference?
5. Does `registry` build for `wasm32-unknown-unknown`? It has not been verified, and `sf-wasm-types` might want it.
6. Should the 568 and 81 counts be published, for example in `features.md`, so users can see coverage against SDR?
7. Status is set to preview: the API is new in 0.0.2, already used downstream, and exposes about 25 accessors that mirror SDR's JSON. SDR schema changes could force changes to the API. Is that the intended stability promise?
