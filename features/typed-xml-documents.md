---
id: typed-xml-documents
name: Typed reads and writes of metadata XML
status: preview
cargo_features: [none]
in_default: true
in_full: true
modules: ["busbar_sf_types::traits", "busbar_sf_types::component", "busbar_sf_types::xsi_value", "busbar_sf_types::struct_reader"]
introduced: { release: 0.0.1, prs: [] }
changed:
  - { release: 0.0.2, pr: 59, summary: "Copilot XML serialization PR; merged to main 2026-02-03, after the v0.0.1 tag (2026-02-02)" }
  - { release: 0.0.2, pr: 113, summary: "Carried the 0.0.2 branch: empty optional elements read as None, enum lists from text, non-adjacent list items, XsiValue, exact enums, quick-xml 0.42, UNDECLARED_MAX_DEPTH, XmlError reshaped" }
  - { release: 0.0.2, pr: 156, summary: "Appendable and index dispatch in struct_reader to cut list-field allocations (fixes #119); derived structs share the generated reader" }
  - { release: 0.0.2, pr: 160, summary: "from_metadata_xml scans the document against its type before deserializing; adds XmlError::Undeclared, UndeclaredValues, NilRequired" }
  - { release: 0.0.2, pr: 161, summary: "Unknown JSON keys, undeclared XML attributes, unprefixed type/nil and stray text are refused; every struct reads through FromMap (reached main via #160)" }
  - { release: 0.0.2, pr: 165, summary: "quick-xml 0.43 reads and writes the documents (open when this entry was written)" }
docs:
  - docs/how-to/read-and-write-a-document.md
  - docs/how-to/upgrade-from-0-0-1.md
  - docs/getting-started.md
  - docs/explanation/documents-and-components.md
  - docs/reference/modules.md
  - crates/sf-types/README.md
  - CHANGES-0.0.2.md
tests:
  - crates/sf-types/tests/undeclared_elements.rs
  - crates/sf-types/tests/undeclared_values.rs
  - crates/sf-types/tests/nil_required.rs
  - crates/sf-types/tests/required_enums.rs
  - crates/sf-types/tests/hostile_document.rs
  - crates/sf-types/tests/hostile_readers.rs
  - crates/sf-types/tests/deserializer_depth.rs
  - crates/sf-types/tests/struct_reading.rs
  - crates/sf-types/tests/separated_lists.rs
  - crates/sf-types/tests/enum_lists.rs
  - crates/sf-types/tests/empty_elements.rs
  - crates/sf-types/tests/xsi_values.rs
  - crates/sf-types/tests/fidelity.rs
  - crates/sf-types/tests/xml_test.rs
  - fixture-components/tests/returned.rs
benches:
  - crates/sf-types/benches/corpus.rs
  - crates/sf-types/benches/corpus_memory.rs
  - crates/sf-types/benches/by_feature.rs
  - crates/sf-types/benches/json.rs
depends_on: [descriptor-and-org-support, document-model, type-generation-and-coverage]
---
# Typed reads and writes of metadata XML

## What it is

Every generated metadata component (every `MetadataType`) gets `XmlSerializable` by a blanket impl (crates/sf-types/src/traits.rs:358). It reads a Metadata API XML document into its Rust struct and writes one back. In 0.0.2 a read is strict. Before it deserializes, it scans the text once against the type's descriptor and refuses anything the type does not declare (traits.rs:306-309). Nothing is dropped without an error. A write builds a fresh document. Order, comments and empty elements are not kept; `Document` (feature document-model) is the path that keeps them.

- `traits::XmlSerializable::{to_metadata_xml, from_metadata_xml}` (traits.rs:210, 226, 306).
- `traits::XmlError`, which is `#[non_exhaustive]` (traits.rs:50-81). Its variants:
  - `Serialize` and `Deserialize`, which now carry a boxed source error, not a `String`.
  - `Undeclared(Vec<UndeclaredElement>)`
  - `UndeclaredValues(Vec<UndeclaredValue>)`
  - `NilRequired(Vec<NilRequiredElement>)`
  - `UnsupportedApiVersion`, with `api-versions` only.
- `component::MetadataType` (also re-exported from `traits`) and `component::XsiNamespaces`.
- `xsi_value::XsiValue`: a custom-metadata `value` that keeps its `xsi:type`, `xsi:nil` and text.
- `struct_reader`: public but `#[doc(hidden)]` (lib.rs:232-233). Generated code calls `FromMap`, `Keys`, `read_single`, `append`, `Appendable` and `skip_xml_markup_attribute` from it.
- Crate-private helpers: `empty_element`, `enum_list` and `xsi_value_reader`.
- The bounds are fixed at `document::Limits::DEFAULT`: 32 MiB, 128 depth, 255-byte names, 64 attributes and 4,000,000 nodes (document/limits.rs:54-60).

The feature has no Cargo gate of its own. It is compiled in with whatever type features are enabled. `api-versions` adds the `_at` checks (feature api-versions). `dyn-component` adds `parse_component`.

## Jobs to be done

1. **Rust service author** (busbar-sf-api, or a deploy or retrieve service). *When* my service builds or reads Metadata API payloads, *I want to* use typed structs with typed enums and numbers, *so I can* stop hand-rolling XML and stop losing data silently. Evidence: busbar-sf-api `crates/sf-metadata/src/component_archive.rs:375` writes components with `to_metadata_xml`.
2. **DevOps engineer or CI owner.** *When* a pull request changes metadata XML, *I want to* get an offline error that names the undeclared element, attribute or enum value, *so I can* fail in seconds instead of waiting for a server-side deploy validation. Evidence: Salesforce documents deploy failures from a file that uses a field newer than `sourceApiVersion` (https://developer.salesforce.com/docs/platform/sfdx-setup/guide/sfdx-setup-apiversion.html). Linking that pain to this feature is inference.
3. **AI-agent builder.** *When* an LLM writes or edits metadata XML, *I want* a deterministic check that returns the offending paths, *so I can* feed exact errors back for repair without a trip to the org. Inference. Salesforce's API Context MCP server guards the prompt side only (https://developer.salesforce.com/docs/platform/api-metadata/guide/meta-mcp-configure-rule.html).
4. **Tool builder** (codemod, bot or CLI). *When* I transform a component programmatically, *I want* a read that refuses input it would otherwise lose, *so I can* trust that a read, change and write cycle never drops fields. Inference, based on the "no read drops content silently" claim in the PR #160 body.

## What you can build on it

- **Pre-deploy gate in busbar-sf-api.** sf-metadata could read every retrieved or to-be-deployed file through `from_metadata_xml` and report `XmlError::Undeclared` paths before calling `deploy`. Today sf-metadata only *writes* typed components (component_archive.rs:375). Its `from_metadata_xml` calls are in tests (component_archive.rs:511-568, 727, 859). It maps write errors with `map_err(|_| ...)`, which drops the source. No `XmlError` variant is matched anywhere in sf-metadata/src (grep).
- **An offline metadata linter** (CLI or GitHub Action). It would use `from_metadata_xml`, or the non-deserializing `descriptor::undeclared_elements`, `undeclared_values` and `nil_required_elements`.
- **A validate-and-repair tool for LLM agents.** A tool or MCP server would return the `Undeclared` and `UndeclaredValues` paths as structured feedback.
- **A typed builder service.** With `builders`, it could generate components (permission sets, labels, remote site settings) and write them with `to_metadata_xml`. fixture-components already does this (fixture-components/src).

## How it compares

- **Table stakes:** parsing metadata XML into some structure. Salesforce's source-deploy-retrieve (SDR) does this, along with the registry behind `sf` (https://github.com/forcedotcom/source-deploy-retrieve), jsforce, and DevOps products such as Gearset (https://docs.gearset.com/en/articles/2413367-why-is-xml-order-of-some-metadata-in-the-comparison-results-different).
- **Differentiated (inference):** a refusal that names the exact undeclared path, attribute or enum value, made offline against a schema generated from `@salesforce/types`. Whether SDR checks element names was not verified. Its README does not claim to.
- **Rust:** the crates found (rustforce, force, rust_sync_force, salesforce_core) are REST or Tooling clients with no typed Metadata API documents (https://docs.rs/rustforce, https://docs.rs/force, https://lib.rs/crates/rust_sync_force). This is "not found", not "proven absent".
- **Java:** WSC-generated Metadata API stubs are probably the nearest typed analogue. Not researched.
- **Design position:** Strict reads are deliberate; consumers retrieve at a supported API version, which newer orgs still serve. Many other tools read leniently; this crate does not, on purpose.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.1 | none (initial commit f82584b2, 2026-01-30) | `XmlSerializable` with `to/from_metadata_xml`; `XmlError{Serialize(String), Deserialize(String)}`; no root or content check |
| 0.0.2 | #59 | Copilot "Add XML serialization/deserialization", merged to main 2026-02-03. The v0.0.1 tag (2026-02-02) does not contain its merge commit (eab5214d), although the trait was already in v0.0.1. What it changed on top is not verified. |
| 0.0.2 | #113 (carrier) | Commits pushed to the 0.0.2 branch, apparently with no PR of their own (not verified). They include 818ec538 (an empty optional enum, number or bool reads as `None`), 9a48cac5 (enum lists from text), 5b29c48a (non-adjacent list items), 5ce2bd8c (`XsiValue`), 65d4b80b (exact enums, undeclared value named), 12da7dee (quick-xml 0.42 with derived limits), b9701bf6 (`UNDECLARED_MAX_DEPTH`) and e434ee72 (readers made crate-private). |
| 0.0.2 | #156 | `Appendable` and index dispatch in `struct_reader` (196dd7f1); derived structs read through the generated reader (394db18b). Fixes #119. |
| 0.0.2 | #160 | `from_metadata_xml`, `Document::read` and `read_component` run the one-scan check. Adds the `Undeclared`, `UndeclaredValues` and `NilRequired` variants. Removes `check_root`. `parse_component_strict` folded into `parse_component`. |
| 0.0.2 | #161 (via #160) | Refuses undeclared attributes, unprefixed `type`/`nil`, text between child elements, and unknown JSON keys. Every struct implements `FromMap` and none derives `Deserialize`. `struct_reader::deserialize_as` removed. |

PRs #128-#137, #139, #141 and #142 do not touch this feature directly. #136 and #137 (fixture-components) use it.

## Evidence

- **Tests** (crates/sf-types/tests/):
  - Strictness: undeclared_elements.rs, undeclared_values.rs, nil_required.rs, required_enums.rs.
  - Hostile input: hostile_document.rs, hostile_readers.rs, deserializer_depth.rs.
  - Reading shape: struct_reading.rs, separated_lists.rs, enum_lists.rs, empty_elements.rs, numeric_values.rs, text_values.rs, xsi_values.rs.
  - Round-trip: fidelity.rs, xml_test.rs, xml_metadata_test.rs, xml_complex_test.rs.
  - Unit tests of `deserialize_unchecked` limits in traits.rs:440-490.
- **Corpus:** per the PR #160 body, all 18,122 fixture documents at API 66.0, 67.0 and 68.0 read strictly. That count is not re-run here. fixture-components/tests/returned.rs reads org-returned documents.
- **Example:** crates/sf-types/examples/xml_demo.rs. The crate README has a read/write example (crates/sf-types/README.md:22-42).
- **Benches:**
  - corpus, by_feature and corpus_memory measure `parse` through `dyn_component::parse_component` (scan plus typed parse) and `write` through `erased_to_metadata_xml` (corpus.rs:10-16). They need `dyn-component`.
  - No bench calls `from_metadata_xml` itself.
  - corpus.rs:16 says no function can measure the typed parse without the scan, so the cost of strictness is not isolated.
  - json.rs (#162) measures JSON beside XML.

## Documentation state

- **Good:** docs/how-to/read-and-write-a-document.md:48-96 covers:
  - the refusal table and its variant order;
  - the limits;
  - non-adjacent lists;
  - `parse_within` + `Document::read` for other bounds;
  - write-side loss;
  - `#[non_exhaustive]` and the 10-path message cap.

  CHANGES-0.0.2.md:154-170 and docs/how-to/upgrade-from-0-0-1.md:48-50 cover the break.
- **Misaligned (generated page):** docs/reference/benchmarks.md still shows the row names `parse_lenient`, `parse_strict` and `scan_and_parse_lenient/strict`. Since #160 there is only one strict `parse`. PR #160 admits this ("keeps the old row names until the next benchmark run"). The page's 6,068-document and commit-1552821d numbers predate #160 and #161.
- **Incomplete:** CHANGES-0.0.2.md:162 and upgrade-from-0-0-1.md:50 say any unknown JSON key is refused. They do not mention that `sobjects` records still derive `Deserialize` and drop unknown keys (PR #161 "Not changed"; e.g. sobjects/active_scratch_org.rs:44).
- **Corrected from the code report:** the root README.md has no XML example, but crates/sf-types/README.md does (lines 22-42 and 66-77). Neither README says plainly that a read refuses undeclared content. The README mentions it only for `parse_component` (line 66).
- **Missing:**
  - On no docs page: `NoneIfEmpty` (an empty optional enum, number or bool reads as `None`) and the rule that blank text in an enum list is an error.
  - Only in module rustdoc: `XsiValue` dropping extra attributes or children on write.
  - The two-pass reporting (values and nil findings appear only once no undeclared element remains) is in the how-to table wording ("no such element, and..."). It is easy to miss.
  - `struct_reader` is public, hidden, and called by generated code, but no stability statement exists for third-party `MetadataType` implementers.
  - PR #160 states that a wrong root is `Undeclared` from text but `Deserialize` from a `Document`. No docs page states this inconsistency (not verified beyond the PR body).

## Gaps and risks

- **Design intent, not a gap.** Strict reads are deliberate; consumers retrieve at a supported API version, which newer orgs still serve. The reads without a version check against the 68.0 declarations; the `_at` checks (`api-versions`) return `UnsupportedApiVersion` outside 66.0 to 68.0.
- **Upgrade from 0.0.1.** Strict reads are a breaking change, which `docs/how-to/upgrade-from-0-0-1.md` has to explain (it lists the refusals under "Check what the program reads").
- **Error loss downstream.** sf-metadata discards the `XmlError` source (component_archive.rs:375), so a user sees no undeclared paths.
- **Findings come in layers.** Fixing undeclared elements can reveal value or nil findings. Messages list at most 10 paths, though the full `Vec` is available.
- **Bounds.** The bounds are fixed at `Limits::DEFAULT` in `from_metadata_xml`, so a file over 32 MiB needs the `Document` path.
- **Breaks from 0.0.1:**
  - `XmlError` variants changed shape.
  - Nested types such as `FlowStart` no longer implement `MetadataType`, so `to/from_metadata_xml` on them no longer compiles.
  - `MetadataType` lost constants.
  - Root and attribute checks are new.
- **Write-side loss.** `to_metadata_xml` reorders, drops comments and drops empty elements. `XsiValue` loses extra attributes and children.
- **Asymmetry.** JSON strictness covers metadata structs, not `sobjects` records.
- **Unstable hidden module.** `struct_reader` is public, so it is semver surface in practice.

## Benchmark needs

- **Strictness cost.** Add a scan-only bench (`descriptor::undeclared_elements` or `check_declared`) beside scan+parse so the scan share can be tracked. corpus.rs:16 says the typed parse alone cannot be called. Expose a bench-only path or subtract.
- **Static path.** Bench `T::from_metadata_xml` and `to_metadata_xml` for a few concrete types rather than `parse_component`. That measures what downstream users call, without dyn dispatch or the `dyn-component` build.
- **Scale.** Run per document size bands (1 KB, 100 KB, 1 MB, 10 MB, near 32 MiB) on Profile, PermissionSet, CustomObject, Flow and CustomLabels, the largest files per benchmarks.md.
- **Complexity.** Cover deep nesting near 128, wide lists with interleaved elements (separated lists), and many `XsiValue` fields.
- **Failure path.** Measure refusal cost on documents with 1 or 1,000 undeclared elements (the linter use case).
- **Allocations.** Track allocations per document after #156, kept from corpus_memory, as a regression gate.
- **Regenerate benchmarks.md** after #160 and #161 so the rows match the current functions.

## Open questions for the maintainers

1. How soon after a Salesforce release will regenerated types be published, so that consumers can move to the new API version?
2. Is `struct_reader` covered by semver? Can third parties implement `MetadataType` by hand in 0.0.2?
3. Should a wrong root be the same `XmlError` variant from text and from `Document::read`?
4. What did #59 add, given that the trait predates the v0.0.1 tag? Should it be listed as a 0.0.1 or a 0.0.2 change?
5. Should sobjects records refuse unknown JSON keys too, or should CHANGES state the exception?
6. Should busbar-sf-api surface `XmlError::Undeclared` paths rather than `map_err(|_| ...)`?
