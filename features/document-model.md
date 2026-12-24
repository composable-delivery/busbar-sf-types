---
id: document-model
name: Document - a metadata document as written
status: preview
cargo_features: [none]
in_default: true
in_full: true
modules: ["busbar_sf_types::document"]
introduced: { release: 0.0.2, prs: [113] }
changed:
  - { release: 0.0.2, pr: 128, summary: "Canonical form added on top of a crate-private document::view (gated canonical); reached main via #113" }
  - { release: 0.0.2, pr: 158, summary: "corpus update-property tests (tests/corpus/updates.rs) run on every thread of the machine; reached main via #160" }
  - { release: 0.0.2, pr: 159, summary: "update_component dispatches through DynComponent::erased_update and returns Document::update's UpdateError; UpdateComponentError removed" }
  - { release: 0.0.2, pr: 160, summary: "Document::read makes the undeclared-element, undeclared-enum and xsi:nil checks of every typed read; update refuses such documents with UpdateError::Read" }
  - { release: 0.0.2, pr: pending, summary: "Document::parse refuses a second byte-order mark and a tag with an empty name" }
docs:
  - docs/how-to/change-a-document.md
  - docs/how-to/read-and-write-a-document.md
  - crates/sf-types/README.md
  - crates/sf-types/src/lib.md
  - crates/sf-types/src/document/mod.rs (rustdoc)
  - crates/sf-types/src/document/update/mod.rs (rustdoc)
  - CHANGES-0.0.2.md
tests:
  - crates/sf-types/tests/hostile_input.rs
  - crates/sf-types/tests/arbitrary_input.rs
  - crates/sf-types/tests/document.rs
  - crates/sf-types/tests/document_update.rs
  - crates/sf-types/tests/document_findings.rs
  - crates/sf-types/tests/hostile_document.rs
  - crates/sf-types/tests/hostile_readers.rs
  - crates/sf-types/tests/deserializer_depth.rs
  - crates/sf-types/tests/fidelity.rs
  - crates/sf-types/tests/corpus/updates.rs
  - crates/sf-types/src/document/update_tests.rs
  - crates/sf-types/src/document/update/tests.rs
benches:
  - crates/sf-types/benches/canonical.rs (document_parse only)
depends_on: [typed-xml-documents, descriptor-and-org-support]
---
# Document - a metadata document as written

## What it is

`document::Document` holds a metadata XML file as a lossless node tree. You can read a typed
value from it, change that value, and write it back. Only what the value changed differs in the
output: element order, comments, processing instructions, empty elements, attributes the type
does not model, and layout all stay as written. The module is always compiled, with no Cargo
feature (`crates/sf-types/src/lib.rs:32`). Reading a concrete type needs that type's category
feature, for example `apex`.

- `Document::parse(&str)` / `parse_within(&str, &Limits)` / `FromStr` give a tree under
  `Limits::DEFAULT` or the given limits. They make no type checks (`document/mod.rs:124,142`).
- `Document::to_xml()` / `Display` return the parsed text, or the text after an update
  (`mod.rs:168`).
- `Document::root_name()`, `root_local_name()`, `limits()` (`mod.rs:211,217`).
- `Document::read::<T: MetadataType>() -> Result<T, XmlError>` makes the same checks as
  `from_metadata_xml`. It refuses `Undeclared`, `UndeclaredValues` and `NilRequired`
  (`mod.rs:240-247`).
- `Document::update::<T>(&mut self, &T) -> Result<(), UpdateError>` is a three-way merge
  (`mod.rs:476`). The document is unchanged if it returns an error.
- `Limits` has `DEFAULT` (32 MiB, depth 128, names of 255 bytes, 64 attributes per element,
  4,000,000 nodes), getters, and `with_max_*` builders (`document/limits.rs:54-60`).
- `DocumentError` (`#[non_exhaustive]`) covers InputTooLarge, TooDeep, NameTooLong,
  TooManyAttributes, TooManyNodes, NotWellFormed, DocumentTypeDeclaration, NoRoot and
  TrailingContent (`document/error.rs:15-64`).
- `UpdateError` (`#[non_exhaustive]`) covers Read, Serialize, RootMismatch, Serialized,
  NotApplied{path}, ExceedsLimits and Namespace. `PATH_LIMIT = 32`
  (`document/update_error.rs:32-75`).
- `Debug` prints only the root name and node count, and `Eq` ignores the limits
  (`mod.rs:107-116,512`).

## Jobs to be done

1. **Tool builder (CLI, codemod or CI-bot author).** When my tool must change one value in a
   file that people edit by hand and keep in git, such as bumping `apiVersion` or flipping a
   setting, I want to write only that change, so that reviewers see a one-line diff and not a
   reformatted file. Evidence: this is the stated purpose of `docs/how-to/change-a-document.md`
   ("Use it to edit a file that is kept in version control"). Community tools exist that sort or
   normalise XML to fight diff noise (see "How it compares"), which suggests the need.
2. **DevOps or platform engineer.** When a retrieve or a script rewrites metadata, I want the
   comments, element order and unknown attributes to survive, so that I do not lose
   hand-written content or create phantom diffs. Evidence: Gearset documents that the Metadata
   API reorders XML elements between retrieves
   (https://docs.gearset.com/en/articles/2413367-why-is-xml-order-of-some-metadata-in-the-comparison-results-different).
   Using `Document` to address this is inference.
3. **Library author building on busbar-sf-types (for example busbar-sf-api).** When I process
   untrusted metadata files, such as an uploaded zip or a CI artifact, I want parsing that is
   bounded in bytes, depth, names, attributes and nodes, with error messages that carry no
   document content, so that I can run it in a service without denial-of-service or log-leak
   risk. Evidence: `Limits`, and `tests/hostile_document.rs` and `tests/hostile_readers.rs`.
4. **AI-agent or MCP tool builder.** When an agent proposes a metadata change as a typed value,
   I want it applied minimally, verified, and refused atomically if it cannot be, so that edits
   by agents stay reviewable and safe. Inference: no market research was done on agent tooling.

## What you can build on it

- **Codemods:** set `apiVersion` across a repo, add or remove a field permission or list item,
  or rename a field reference, each with a minimal diff. Each one is a short loop of
  `parse`, `read::<T>`, mutate, `update` and `to_xml`.
- **A pre-commit or CI "metadata lint"** that parses every file and calls `read` to report
  undeclared elements, enum values or `xsi:nil` before a slow deploy. This overlaps
  `descriptor`'s checks; `Document` adds the bounded parse.
- **Retrieve-edit-deploy flows** in busbar-sf-api's `sf-metadata`. These would apply org-side
  changes to a source-tracked file without rewriting it, and could be paired with `canonical`
  digests for change detection.
- **Agent or MCP edit tools** that take a typed patch and return the new text, or a refusal
  with a `NotApplied{path}`.
- **busbar-sf-api today:** it does not use `document::Document`. A grep for
  `document::`/`Document` in that workspace finds only the unrelated Salesforce
  `ContentDocument` sobject. `sf-metadata` uses `MetadataType`/`to_metadata_xml`, registry,
  deploy and `metadata_api` types. Its workspace `Cargo.toml` pins busbar-sf-types 0.0.2 as a
  git dependency at rev 6092b3e2 with `default-features = false`. That dependency has not been
  released.

## How it compares

- **Salesforce SDR / `sf` CLI** (TypeScript) has a metadata registry
  (https://raw.githubusercontent.com/forcedotcom/source-deploy-retrieve/HEAD/HANDBOOK.md). We
  found no typed, lossless edit API in it. That is a search gap, not proof that none exists.
- **Merge drivers and normalisers:** sfdx-md-merge-driver
  (https://www.npmjs.com/package/sfdx-md-merge-driver), sf-decomposer
  (https://unpkg.com/sf-decomposer@5.10.15/README.md), aura-helper-sfdx sort order
  (https://npmjs.org/package/aura-helper-sfdx), and sfdx-collate
  (https://npmjs.org/package/sfdx-collate). These work at the text or untyped-XML level and
  mostly sort or split files. We found none that edits a single value while keeping layout and
  also checks the result against the declared schema. Flosum describes false merge conflicts
  from non-deterministic list order
  (https://www.flosum.com/blog/smart-merge-false-merge-conflicts-salesforce-devops).
- **Rust:** rustforce (https://docs.rs/rustforce/0.1.3/rustforce) and the other Rust
  Salesforce crates we found are API clients with no metadata document model. We know of no
  Rust equivalent. npm, Go and Java were not searched exhaustively.
- **Table stakes:** parsing metadata XML, and a typed read or write. Both existed in 0.0.1 as
  `from_metadata_xml`/`to_metadata_xml`, but that write does not keep order, comments or empty
  elements.
- **Differentiated (inference from the above):**
  - the lossless edit that is verified before it is swapped in
  - schema-checked reads
  - bounded, content-free errors

## History

| release | PR | change |
|---|---|---|
| 0.0.2 | #113 (umbrella to main, merged 2026-12-13) | Module introduced. These commits are attributed to #113 by `gh pr list --search`: 38c1c7bc (first `Document::update`, 2026-11-20), d72692a0, 9f74888f (keeps what it does not change; verifies), 3bfd1f3b (API for release), daa94a94 / 8896ebdc / 401608a4 (bounded result, limits, namespaces, layout budget), 12da7dee (quick-xml 0.42, deserializer limits from scan limits), b9701bf6 (typed read capped at UNDECLARED_MAX_DEPTH), 98404694 (parse refuses malformed references, comments and attribute values), b9ebb323 (required enum omission refused), 4052fb4f (docs) |
| 0.0.2 | #128 (into the stacked branch 2026-12-10; to main via #113) | e1c20d7b: canonical form, built on the crate-private `document/view.rs`, which is gated by `canonical` |
| 0.0.2 | #159 (to main 2026-12-23) | 23d0f697: `DynComponent::erased_update` calls `Document::update`. `update_component` returns `UpdateError`, and `UpdateComponentError` is removed. `update_error.rs` doc updated |
| 0.0.2 | #160 (to main 2026-12-23) | f7814d49: every typed read, including `Document::read`, scans with the type's descriptor and refuses undeclared elements and enum values and `xsi:nil` on required fields. Refused updates fail with `UpdateError::Read` |

`git log v0.0.1..main -- crates/sf-types/src/document` lists these 15 commits. The module does
not exist at v0.0.1.

## Evidence

- **Unit tests:**
  - `src/document/update_tests.rs` has 59 tests.
  - `src/document/update/tests.rs` has probe tests that bound lookups and scanned bytes.
    These are complexity assertions.
- **Integration tests:**
  - `tests/document.rs` (39)
  - `tests/document_update.rs` (58, one test per merge rule plus the errors)
  - `tests/document_findings.rs` (12)
  - `tests/hostile_document.rs` (7)
  - `tests/hostile_readers.rs`, `tests/deserializer_depth.rs`, `tests/fidelity.rs` (4)
  - the typed-read check tests (`undeclared_*.rs`, `nil_required.rs`, `empty_elements.rs`,
    `required_enums.rs`)
- **Org corpus:** `tests/corpus/` parses one org's retrieves at API 66.0, 67.0 and 68.0: 6,020,
  6,034 and 6,068 documents. `EXPECTED_REFUSED` is empty (`tests/corpus/main.rs:43`). The 29
  typed-write losses per corpus are pinned (`main.rs:49-68`): 26 CustomObjectTranslation and 3
  ReportType documents, all empty-valued elements. Those losses are in the typed write, not in
  `Document`.
- **Update properties:** `tests/corpus/updates.rs` checks properties P1 to P6 of `update` over
  fixture documents. The properties are: identity is byte-for-byte, a paired update reads
  back, the update is idempotent, comments are kept, an injected undeclared element is refused
  with the text unchanged, and an update reverses to the original text. They are
  fixture-driven, not randomized. No proptest targets `Document`: proptest is used in
  `tests/canonical/shuffles.rs` and the value tests.
- **Examples:** none in `examples/`. The doctests in `document/mod.rs`, `limits.rs`, the
  README and the how-to cover it. Whether README and lib.md run as doctests was not verified.
- **Benches:** `benches/canonical.rs` has `document_parse`. Nothing measures `update`,
  `to_xml` or `read` after a parse.

## Documentation state

- **Exists, and matches the code:**
  - `docs/how-to/change-a-document.md` and the README section "Change a document and keep the
    rest as written". Their example is the same.
  - The `CHANGES-0.0.2.md` table (lines 260-270).
  - The limits table (CHANGES line 165), which matches `Limits::DEFAULT`.
  - "No feature", which matches `lib.rs:32`.
  - `update_component` exists with `dyn-component` (`dyn_component.rs:422`).
- **Missing from the guides (rustdoc only, or nowhere):**
  - The memory profile: four trees at peak (`mod.rs` "# Memory", about line 470).
  - The merge rules, in particular rule 2 (`update/mod.rs:17-26`): if `old` holds a different
    number of items of a group than `base`, every item is removed and `new`'s items are
    inserted. Per-item comments and blank lines in that list are lost. Reordered items become
    a remove and an insert, not a move.
  - `UpdateError::NotApplied{path}` and `PATH_LIMIT`; the namespace and `xsi:type` checks
    behind `UpdateError::Namespace`; and the read-back fallback when text holds a carriage
    return.
  - How layout and indentation are inferred for inserted items, and how BOMs and line endings
    are handled. We did not verify the code paths for these, so they are not described here.
  - That comments, processing instructions and unknown attributes survive an update but
    cannot be *changed* through a typed value.
  - A cookbook for the jobs above: bulk `apiVersion` bump, adding a list item, a repo-wide lint.
- **Could mislead:**
  - "an update changes only what the value changed" (README:45 and the how-to front matter) is
    true only of the merge. When verification fails, the call returns an error and nothing is
    written. Rule 2 also rewrites a whole list. Neither caveat appears in the guides.
  - `docs/explanation/documents-and-components.md` sounds like it covers this feature, but it
    covers component and nested *types*. No explanation page covers the tree model, or why a
    typed write is lossy and `Document` is not.

## Gaps and risks

- **Editing depends on the types being complete.** `update` reads first, so a document that
  holds an element or enum value the generated types do not declare cannot be edited
  (`UpdateError::Read`). It can still be parsed and written back with `to_xml`. A new
  Salesforce release, or a type definition that is out of date, therefore blocks edits.
  `CHANGES-0.0.2.md` treats such a case as a defect of the types.
- **List-count rule 2** can turn a small edit into a rewrite of the whole list when `old` and
  `base` disagree on the count. This is rare, but it surprises users when it happens.
- **Depth.** `read` fails beyond `UNDECLARED_MAX_DEPTH` (128) whatever `parse_within` allows,
  because the typed deserializer uses the call stack (#113 commit b9701bf6).
- **Cost.** An update serializes twice, parses twice, hashes, merges and verifies, and holds
  four trees. A document near 4M nodes needs about four times that memory. This has not been
  measured.
- **Ordering of checks.** `parse` makes no type checks, so a caller must call `read` to find
  problems. `Eq` ignores the limits.
- **API churn just before release.** #159 removed `UpdateComponentError`. #160 renamed
  `parse_component_strict_at` to `parse_component_at`, removed `parse_component_strict`, and
  added variants to `XmlError`. Both were merged on 2026-12-23. Both error enums are
  `#[non_exhaustive]`, which limits the breakage, but the surface has not settled. This is the
  reason for `preview`.
- **No downstream consumer yet.** busbar-sf-api does not use `Document`, so the API has not
  been tested in a real client.

## Benchmark needs

- **Exists:** `document_parse` (`benches/canonical.rs`), and corpus-wide parse throughput
  through the `parsing_documents` helper.
- **Needed:**
  - `Document::to_xml` throughput, and parse-then-`to_xml` round trips over the corpus, in
    bytes per second, grouped by size bucket (small under 10 KB, medium, and large
    Profile/CustomObject files of several MB).
  - `read::<T>` after `parse`, against `from_metadata_xml` on the same text, to show the cost
    of the tree path.
  - `update` with three kinds of change:
    1. a single leaf change in a large file (best case)
    2. an append to a long list, such as `fieldPermissions` with 1k to 10k items
    3. a change that triggers rule 2, a whole-list rewrite (worst case)
  - Report time, and peak allocation through `corpus_memory.rs`-style accounting, so that the
    four-tree claim is measured.
  - Scaling curves: node count up to near `max_nodes`, depth up to 128, and very wide sibling
    groups. These would back the linear-time claims that the probe tests assert.
  - A no-op `update` with the document's own value (P1) as a regression guard for the fast
    path.

## Open questions for the maintainers

1. Is `preview` right for 0.0.2, or do you intend to promise stability for `Document`'s
   method signatures now and keep only the error enums open?
2. Should rule 2 (an item-count mismatch rewrites the whole list) be reported to the caller,
   for example as a flag or a diagnostic, rather than happening silently?
3. Is there a planned escape hatch for editing documents that hold undeclared elements, such
   as an untyped edit API, or must every edit go through a complete generated type?
4. Should busbar-sf-api `sf-metadata` adopt `Document` for retrieve-then-update flows in its
   next release? If so, which `Limits` should a service use?
5. Should a property test (proptest) generate random edits on corpus documents and assert
   P1 to P6, beyond the fixed fixture pairs?
6. Where should the merge rules and the memory profile be documented for users: an
   explanation page, or `change-a-document.md`?
