---
id: api-versions
name: Checks as a package's API version
status: preview
cargo_features: [api-versions]
in_default: false
in_full: true
modules: ["busbar_sf_types::descriptor", "busbar_sf_types::dyn_component", "busbar_sf_types::SUPPORTED_API_VERSIONS"]
introduced: { release: 0.0.2, prs: [113] }
changed:
  - { release: 0.0.2, pr: 132, summary: "api_versions tests read a retrieved 68.0 Flow fixture from sf-metadata-fixtures in place of an inline document" }
  - { release: 0.0.2, pr: 160, summary: "parse_component_strict_at renamed parse_component_at; typed reads now always check, and the version-checked message is shared with XmlError" }
  - { release: 0.0.2, pr: 161, summary: "the checks (and so the _at checks) also refuse undeclared attributes; messages say 'elements or attributes'" }
  - { release: 0.0.2, pr: pending, summary: "PrivacySettings is accepted at 66.0 and 67.0, on the evidence of the retrieves (sf-typegen/schema/api-version-evidence.toml)" }
docs: [docs/how-to/check-as-an-api-version.md, docs/reference/features.md, docs/how-to/choose-features.md, docs/index.md, CHANGES-0.0.2.md, README.md, crates/sf-types/README.md]
examples: [crates/sf-types/examples/api_versions.rs]
tests: [crates/sf-types/tests/api_versions.rs, sf-typegen/src/api_versions/, sf-typegen/src/declarations/versions.rs]
benches: []
depends_on: [descriptor-and-org-support, document-checks-and-dyn-component, type-generation-and-coverage]
---
# Checks as a package's API version

## What it is

The generated types describe one API version, 68.0. A package states its own version in `package.xml`, and an org at 66.0 or 67.0 does not declare everything the 68.0 types hold. With the opt-in Cargo feature `api-versions`, the strict document checks take an `ApiVersion`. They then also refuse a type, field or enum value that an org is known not to declare at that version. The version history is one generated table (`crates/sf-types/src/version_table.rs`, 156 lines). It was distilled from the `describeMetadata` and `describeValueType` replies of one org at 66.0, 67.0 and 68.0 (`sf-typegen/schema/api-versions.json`, `"source"` field). The feature only adds items (`crates/sf-types/Cargo.toml:338`, in `full` at :425, not in `default` at :223).

API surface (all gated by `api-versions`):
- `descriptor::ApiVersion`. It is a `u16` major that prints as `68.0`, with a strict `FromStr` and string serde. `ParseApiVersionError` holds the refused text. `UnsupportedApiVersionError` has `version()` and `supported()` (`descriptor/versions/api_version.rs`).
- `descriptor::VersionRange` has `new`, `since`, `until` and `contains`. `descriptor::MemberVersions` has `name` and `versions`.
- `SUPPORTED_API_VERSIONS` is 66.0 to 68.0 (`crates/sf-types/src/lib.rs:18-19`).
- `TypeDescriptor` methods (`descriptor/versions/type_versions.rs:58-137`):
  - `versions()`, `field_versions(wire_name)` and `value_versions(v)` return `Option<VersionRange>`. `None` means the history is not known.
  - `versioned_values()`, `former_fields()` and `former_values()` return `&'static [MemberVersions]`.
- `descriptor::undeclared_elements_at` and `undeclared_values_at` (`descriptor/versions/mod.rs:25`).
- `UndeclaredElement::version()` and `declared_in()`, and the same on `UndeclaredValue`.
- With `dyn-component` as well: `dyn_component::parse_component_at(type_name, ApiVersion, xml)` (`dyn_component.rs:389`). It looks up the type first, then checks the version, then runs the checks, then parses.
- The variants `XmlError::UnsupportedApiVersion` and `ParseComponentError::UnsupportedApiVersion`.

## Jobs to be done

1. **DevOps engineer.** When a branch retrieved from a newer sandbox is about to be deployed to an older production org, I want to find the elements production will not accept before a validate run, so I can avoid a failed deploy and wasted CI minutes. Evidence: Salesforce documents that a field added in API 55 fails to deploy when `sourceApiVersion` is 54 (https://developer.salesforce.com/docs/platform/sfdx-setup/guide/sfdx-setup-apiversion.html; the researcher saw it only through a search summary, and a direct fetch returned 403). Gearset lists "sandbox ahead of production" as a failure mode (https://gearset.com/blog/regain-control-of-salesforce-metadata-api-versions/).
2. **Tool builder** (busbar-sf-api, CLI authors). When I accept or produce metadata XML for a target org, I want a typed, version-aware check with machine-readable findings (path, version checked, `declared_in()`), so I can return precise errors without keeping my own schema tables. Evidence: inference.
3. **AI agent builder.** When an LLM writes metadata XML, I want a deterministic offline check as the target version inside the agent loop, so the agent can correct itself before a dry-run deploy. Evidence: Salesforce's sample MCP rule has the agent run a dry-run deploy and retry (https://developer.salesforce.com/docs/platform/api-metadata/guide/meta-mcp-configure-rule.html). The researcher found no offline equivalent, so the value claim here is inference.
4. **Platform team lead.** When I raise a repo's API version at the seasonal release, I want to see what each version refuses across all components, so I can review the upgrade as one step. Evidence: Gearset's recommended process (link above). This crate's 3-version window limits how far this job can go, which is inference.

## What you can build on it

- **Metadata version lint for CI or pre-commit.** Read `package.xml`'s `<version>`, parse it with `ApiVersion::from_str`, and run `parse_component_at` on each file. It is a thin layer. Its real limit is the coverage described below.
- **Pre-flight in a deploy client.** busbar-sf-api does not use this feature today. A search of its `*.rs`, `*.toml` and `*.md` found no `api-versions`, `parse_component_at`, `SUPPORTED_API_VERSIONS` or `undeclared_*`. It pins busbar-sf-types at an unreleased git rev with `default-features = false` (`busbar-sf-api/Cargo.toml:131-133`). `sf-metadata` already validates the manifest's API version text with its own `ErrorKind::InvalidApiVersion` (`crates/sf-metadata/src/client/retrieve.rs:38,85,192`), and it uses `TypeDescriptor` in `component_archive.rs:67`. So the natural next step is an optional `typed` pre-check, before deploying, that checks every component as the manifest's version. That is not implemented.
- **Agent or MCP tool** "validate metadata as version N", returning `UndeclaredElement` findings as structured data.
- **Upgrade-impact report.** Check every component at 66, 67 and 68 and diff the findings. This only becomes useful once the window is wider than 3 versions.
- **Editor or WASM lint.** Not verified: whether `sf-wasm-types` could compile this feature. The table is small, so the size cost is likely low (inference).

## How it compares

- **Table stakes:** reading `apiVersion` from `package.xml` and `sfdx-project.json`. Every tool does this.
- **sf CLI / SDR and Gearset-style validate jobs:** they find version mismatches only at deploy or validate time, against an org. Gearset's remedy is a process, not a local check (Gearset link above). How SDR handles schemas per version was not verified.
- **Rust crates** (rustforce, force, salesforce_core; https://docs.rs/rustforce, https://docs.rs/crate/salesforce_core/0.13.6): these are REST, Bulk and Tooling clients. The researcher's limited search found none with typed Metadata API components or version-aware checks. That absence is not proof.
- **What is different here:** the check is offline, needs no org, and returns typed findings beside the typed documents and descriptors. The difference is real only where the history table has data. Within 66 to 68 it is a narrow, evidence-of-absence check, not a full per-version schema.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | #113 (authored on the 0.0.2 branch, merged to main 2026-12-13) | f560bc31: `ApiVersion`, `VersionRange`, the `api_versions` generator command, `api-versions.json` from describe replies at 66.0 to 68.0, and strict checks that take a version. 3f99332a: a range only where an org shows absence, otherwise `None`. Adds `former_fields`/`former_values` and `MemberVersions`. 0f3a0f4c: makes it the opt-in Cargo feature, as one generated table. 4052fb4f: module docs. 93f48794: the how-to page on the docs site. 2b398e78: tests moved to the sf-metadata-fixtures retrieves |
| 0.0.2 | #132 (stacked; reached main via #113) | 70522382: the `api_versions` tests read the retrieved 68.0 Flow `sfdc_default_ReportExport_Protection_Flow.flow` |
| 0.0.2 | #160 (merged to main 2026-12-23) | f7814d49: `parse_component_strict` removed, `parse_component_strict_at` renamed `parse_component_at`. Every typed read checks without a version. fb6a570d: docs |
| 0.0.2 | #161 (merged into feat/strict-reads, carried to main by #160) | f7e10ab5: undeclared attributes are refused too, and the message becomes "elements or attributes the type does not declare at 67.0" |

#154 (types for @salesforce/types 1.9.0) does not touch this feature. The types stay at 68.0 and the history table is unchanged.

## Evidence

- `crates/sf-types/tests/api_versions.rs` (977 lines; needs `all-types` and `dyn-component`, `Cargo.toml:137-139`). It covers parsing, serde and ordering of `ApiVersion`; range containment; every stated range lying inside the supported versions; a field refused only where an org shows absence; a former field refused at every version; refusal through an `xsi:type` subtype; a root type absent at a version (`AppFrameworkApp` at 66.0); an unsupported version, with an unknown type reported first; the check without a version equal to the check at the last version; and the messages. `the_committed_version_table_names_only_generated_types_and_their_members` (around line 923) re-parses `version_table.rs`.
- One retrieved real document, a 68.0 Flow, is checked clean at every version (#132), and `tests/corpus/versions.rs` parses every document of each retrieve as the version it was retrieved at: 6020 at 66.0, 6034 at 67.0 and 6068 at 68.0.
- Generator unit tests are in `sf-typegen/src/api_versions/` and `sf-typegen/src/declarations/versions.rs`. CI runs a feature set that includes `api-versions` (`.github/workflows/ci.yml:200`).
- One example, `examples/api_versions.rs`. No benches or property tests.

## Documentation state

As of the 0.0.2 release branches. Guide: `docs/how-to/check-as-an-api-version.md`. Example: `crates/sf-types/examples/api_versions.rs`, run in CI.

The guide covers the checks as a version, the supported window, the coverage of the history (79 types, 202 fields of 88 types, no enum value), its single source and the four former fields; its blocks are regions of the example.

Still open: no user page says how the version history is regenerated, and nothing keeps the stated counts to the table.

## Gaps and risks

- **Evidence of absence only.** Anything without a range is accepted at every supported version. A 68.0-only field that no describe reply showed absent passes at 66.0. A clean result does not mean a clean deploy.
- **Narrow, hard window.** Only 66.0 to 68.0 are accepted by the versioned checks. A source repo or package that states any other version, for example 58.0, gets `UnsupportedApiVersion`, not a best-effort check; the reads without a version check it against the 68.0 declarations. Many real projects sit below 66.0. Strict reads are deliberate; consumers retrieve at a supported API version, which newer orgs still serve.
- **Enum values have no data**, although the API and docs present value checks as a feature.
- **Former members are always refused**, even at their own version. This is deliberate, but surprising.
- **Upkeep.** Every Salesforce release needs the history regenerated against an org. If names drift, entries are dropped by the generator (`unlisted_api_versions`). The committed-table test guards the committed file, not the upstream data.
- **Cannot parse into an older shape.** The types are 68.0 only, so the feature only refuses.

## Benchmark needs

Nothing exists today. Benches in `crates/sf-types/benches/` (by_feature, canonical, corpus, corpus_memory, json, parsing_documents, throughput) do not exercise `_at`. What to measure:
- Overhead of `undeclared_elements_at` and `undeclared_values_at` against `undeclared_elements` and `undeclared_values` on the same documents. Use small (ApexClass), medium (ConnectedApp, Flow) and large (Profile, CustomObject with hundreds of fields) documents, at 66.0 and at 68.0.
- `parse_component_at` against `parse_component` across the fixture corpus, as throughput in documents per second and MB per second.
- Table lookup cost per descriptor (binary search by name), and that types without a range pay about nothing.
- Compile time and binary size, with and without `api-versions`, for `common` and for `all-types`.

## Open questions for the maintainers

1. Is there a plan to widen `SUPPORTED_API_VERSIONS` below 66.0, for example by mining older describe replies or the `@salesforce/types` history? Or should an out-of-window version fall back to the check without a version, as an option?
2. Should the docs publish coverage counts (80 types, 213 fields, 0 values) and regenerate them in CI?
3. Is the absence of enum-value ranges expected, given that `describeValueType` was the source, or is it a gap in the generator?
4. Should former members be accepted at the versions that declared them, with an explicit "the types cannot hold this" finding instead of an undeclared one?
5. Will the history be gathered from more than one org (editions, licences) to reduce false accepts?
6. Should busbar-sf-api's `typed` feature enable `api-versions` and pre-check deploys at the manifest's version?
7. Status here is "preview": the API is reasonably settled after #160, but the data covers 3 versions, one org and no enum values. What would make it stable?
