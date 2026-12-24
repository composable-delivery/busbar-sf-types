---
id: canonical-digests
name: Canonical form and BLAKE3 digests
status: preview
cargo_features: [canonical]
in_default: false
in_full: true
modules: ["busbar_sf_types::canonical"]
introduced: { release: 0.0.2, prs: [128] }
changed:
  - { release: 0.0.2, pr: 131, summary: "Generator derives the 44 set lists from the registry and presets; hand-kept list-semantics.toml deleted" }
  - { release: 0.0.2, pr: 132, summary: "Canonical comparison tests read retrieved org documents instead of hand-written ones" }
  - { release: 0.0.2, pr: 136, summary: "canonical_corpus test adjusted (3-line change) when fixture-components landed" }
  - { release: 0.0.2, pr: 156, summary: "canonical bench loads only API_VERSION (68.0)" }
  - { release: 0.0.2, pr: 160, summary: "canonical bench measures a single `parse` instead of lenient/strict pairs" }
  - { release: 0.0.2, pr: 161, summary: "deny_unknown_fields on serialized Digests / UnclassifiedList" }
  - { release: 0.0.2, pr: pending, summary: "full now enables it: full is every feature of the crate, checked by sf-typegen/tests/it/feature_groups.rs" }
docs:
  - crates/sf-types/src/canonical/mod.rs
  - crates/sf-types/src/lib.md
  - crates/sf-types/README.md
  - docs/reference/features.md
  - CHANGES-0.0.2.md
tests:
  - crates/sf-types/tests/canonical/main.rs
  - crates/sf-types/tests/canonical_corpus/main.rs
benches: [crates/sf-types/benches/canonical.rs]
depends_on: [document-model, descriptor-and-org-support, registry]
---
# Canonical form and BLAKE3 digests

## What it is

`canonical` reads a parsed `Document` against its type's `TypeDescriptor` and produces a
canonical form, plus BLAKE3 digests of that form. Two copies of one component that differ only
in formatting get the same digest. Formatting here means whitespace between elements, namespace
prefixes, comments, CDATA versus escaped text, the order of differently named elements, and
XSD-equivalent lexical forms of boolean, int, long and double. Any change in content gives a
different digest. Content the type does not declare is a hard `Error` that lists every problem
by path. The feature is gated by `canonical = ["dep:blake3"]` (crates/sf-types/Cargo.toml:255;
blake3 at :31). It is not in `default`; `full` enables it, and it is
built on docs.rs (Cargo.toml:534). The module is declared at crates/sf-types/src/lib.rs:23-24.

API surface (re-exported in src/canonical/mod.rs:87-98, 119-237):
- `digest(&Document, &'static TypeDescriptor, &Options) -> Result<Digests, Error>`
- `Digests::{ordered, order_free, unclassified, basis, compare}`. `Comparison` is one of `Same`, `Different`, `SameUpToOrder{lists}` or `DifferentBasis`.
- `digest_children`, `child_element_names`: per-child digests for parents such as CustomObject and Workflow.
- `basis(descriptor, options)`: the digest of the form version, the descriptor facts and the options.
- `Digest`, a 32-byte value that serializes as text, with `ParseDigestError`. `UnclassifiedList`.
- `Options::{new, leave_out, substitute}`, the `Normalizer` trait and `OptionsError`.
- `Error`, `Problem`, `ProblemKind` (UndeclaredElement, UndeclaredAttribute, Repeated, MixedContent, InvalidValue, DuplicateKey, TooDeep, NormalizerRefused, and others).
- `write(...)`: canonical text for debugging. Its layout is documented as not versioned.
- `VERSION: u32 = 1`

## Jobs to be done

1. **DevOps engineer running an org-to-git sync.** When a nightly retrieve shows many changed
   files that differ only in XML ordering or formatting, I want to compare each component by
   canonical digest, so I can open PRs only for real changes. Evidence: Gearset documents that
   the Metadata API returns elements in an unpredictable order, and it has an open user request
   for "same even if ordered differently"
   ([docs](https://docs.gearset.com/en/articles/2413367-why-is-xml-order-of-some-metadata-in-the-comparison-results-different),
   [UserVoice](https://gearset.uservoice.com/forums/283474-help-us-improve-gearset/suggestions/43289016-identify-that-metadata-is-the-same-even-if-ordere)).
2. **Diff or merge tool builder.** When two retrieves of a component differ only in the order
   of a list, I want a verdict that says "same up to order" and names the lists, so I can show
   a trustworthy diff without hiding an ordering change that might be real. Evidence: Gearset
   and Flosum (a vendor blog) describe false conflicts in lists such as `fieldPermissions`
   ([Flosum](https://www.flosum.com/blog/smart-merge-false-merge-conflicts-salesforce-devops)).
   That the three-way answer meets this need is inference.
3. **Platform team running large-repo CI.** When I need to know which components actually
   changed, I want per-component digests cached by `basis()`, so I can skip validation, deploys
   or tests for unchanged components. Inference; no third-party demand signal was found for
   content-addressed caching specifically.
4. **Tool or agent author editing metadata XML** (decomposer, merge driver, LLM agent). When I
   rewrite a component, I want a mechanical equivalence check, plus problem paths when the
   output is invalid, so I can prove that a round-trip or edit changed only what was intended.
   Inference.
5. **ISV or release manager.** When I promote a package across orgs, I want per-component
   content digests, so I can show that what shipped is what was reviewed. Inference.

## What you can build on it

- A `git` textconv or diff helper, or a "no-op metadata PR" CI check that flags PRs in which
  every changed component has an unchanged digest.
- An org drift monitor: digest a retrieve, compare it with the repo, and report only
  `Different`, listing `SameUpToOrder` separately.
- A content-addressed component cache for incremental deploy or test selection. This is
  content-based rather than git-diff-based like `sfdx-git-delta`.
- A verifier for decomposer, merge-driver or agent output. `Comparison` and `Problem` paths
  give structured feedback.
- `examples/canonical_tree.rs` already digests a source-format directory and prints only
  aggregate counts and schema paths. It is a starting point for a CLI.
- **busbar-sf-api:** it does not use this feature today. A grep for "canonical" in
  ../busbar-sf-api finds nothing. It pins busbar-sf-types at rev 6092b3e2 with
  `default-features = false`, and its `sf-metadata` `typed` feature enables only `registry`
  (busbar-sf-api/crates/sf-metadata/Cargo.toml:20). Possible uses: return digests alongside
  retrieve results, and offer a "deploy only what changed" or "skip no-op deploy" mode. Either
  needs `busbar-sf-types/canonical` added to `typed`.

## How it compares

- **Table stakes:** whitespace, prefix and comment normalization, and sorting. Generic C14N
  and sort-then-diff tools such as [xml-diff](https://github.com/pschlump/xml-diff) do this
  without knowing the schema.
- **Salesforce:** source format and decomposed types reduce noise by splitting files
  ([docs](https://developer.salesforce.com/docs/platform/sfdx-dev/guide/sfdx-dev-ws-decomposed-md-types.html)).
  No CLI flag to ignore element order was found.
- **Commercial:** Gearset's "Simplify differences" hides reordering for some types. Its
  internals are not public.
- **Open source:** `sf-decomposer` sorts and splits files
  ([README](https://unpkg.com/sf-decomposer@5.10.15/README.md)). `sfdx-git-delta` sorts
  `package.xml` members only. `sf-git-merge-driver` merges by key (named by a search result;
  not opened).
- **Rust:** `rustforce`, `salesforce_core` and similar crates are API clients. No crate that
  canonicalizes metadata XML was found in a limited search.
- **Differentiated (inference):**
  - Set semantics come from published sources (registry `uniqueIdElement`, presets) rather
    than guesses.
  - `SameUpToOrder` and `unclassified()` say where order differs instead of hiding it.
  - `basis()` makes stored digests safe to compare across builds and options.
  - Strict errors double as validation.
  - Child-component digests.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | #128 | Added the module: canonical form, `Digests`, `compare`, `Options`, the basis, decomposed children read as sets, `digest_children`, tests, the example and CI wiring (commits 0b636b9b, 1db51877). It was based on `fix/generated-type-references` and reached main via #113. |
| 0.0.2 | #131 | The 44 set lists are derived from metadataRegistry.json and presets, and `sf-typegen/schema/list-semantics.toml` is deleted. It reached main through the stack (#130 then #113; not verified hop by hop). |
| 0.0.2 | #132 | Canonical tests read retrieved-org documents (d111a678). It was stacked on #131 and reached main via #113 (not verified hop by hop). |
| 0.0.2 | #136 | A 3-line change to tests/canonical_corpus/main.rs (42b5bd4f). It reached main via #139 then #113. |
| 0.0.2 | #156 | The canonical bench loads only `API_VERSION` (1552821d). Merged directly to main. |
| 0.0.2 | #160 | The canonical bench measures a single `parse` (0f46de52). Merged directly to main. |
| 0.0.2 | #161 | `deny_unknown_fields` on `Digests` and `UnclassifiedList` deserialization (f7e10ab5). It was merged into `feat/strict-reads` and carried to main by #160. |

## Evidence

- `tests/canonical/` covers children, content, digests, formatting, lists, options, problems
  and shuffles. `shuffles.rs` is a proptest property test that shuffles and reformats copies.
  The test requires `canonical, automation, lwc, objects, registry` (Cargo.toml:103-105).
- `tests/canonical_corpus/main.rs:21-23` checks retrieved-org documents and pins:
  - 6020/6020 (66.0), 6034/6034 (67.0) and 6068/6068 (68.0) digested, with 0 refused.
  - 3251, 3251 and 3253 documents with an unclassified list of more than one item.
  - Stability across a re-read and a `to_xml` round trip (per the code report; not re-read here).
- Doctests: the Workflow example in mod.rs (CDATA, prefix and reordered copy compare `Same`)
  and the `child_element_names` example.
- `examples/canonical_tree.rs` requires `canonical, all-types, registry` (Cargo.toml:75-76).
- `benches/canonical.rs` is a Criterion group with `parse`, `document_parse` and
  `document_parse_and_digest`, measuring throughput in bytes, with sample_size 10. It requires
  `all-types, dyn-component, canonical`.
- CI runs the test suite with `canonical` enabled (.github/workflows/ci.yml, per the code
  report).

## Documentation state

- **What exists:**
  - Thorough rustdoc in src/canonical/mod.rs covering form rules, basis and versioning.
  - CHANGES-0.0.2.md:369-388, with an API table and the 44 set lists.
  - One-line feature-table entries in README.md:36,54, crates/sf-types/README.md:105,
    src/lib.md:67-69,85,117 and docs/reference/features.md:30,37,76.
- **Missing:** no page under docs/ (how-to or explanation) for:
  - how to detect a semantic change between two retrieves;
  - what the basis is and how to store digests with it;
  - how to read `SameUpToOrder` and `unclassified()`;
  - that a document must be retrieved at a supported API version, and what an `Error` for undeclared content means.
- **Missing:** which types have set lists. The generated tables have them only on:
  - PermissionSet (14), SharingRules (4) and Workflow (8);
  - CustomObject (10) and CustomObjectTranslation (1);
  - Assignment, AutoResponse, Escalation and Matching rules (1 each);
  - one type each in ai, chatbot and custommetadata.
  **Profile and Layout have none**, although they are the most-cited sources of ordering
  noise. No doc tells users this.
- **Misaligned:** mod.rs:15 and the `ListSemantics::Ordered` variant describe ordered lists,
  but no generated descriptor uses `Ordered`. A git grep finds it only in canonical/,
  descriptor docs and walk.rs. In practice every list is either `Set` or `Unclassified`.
- **Not documented:** whether the `CONTEXT_*` domain-separation strings are part of the
  `VERSION` stability promise. The code report says they embed a date; not re-checked here.
- **Correction to the code report:** its claim that features.md:76 omits the `schemars`
  exclusion was checked and is wrong. Line 76 states it and links the explanation.

## Gaps and risks

- **Design intent, not a gap.** Strict reads are deliberate; consumers retrieve at a supported API version, which newer orgs still serve. A document that holds anything the types do not declare gets no digest. The corpus pins zero refusals for 66.0-68.0.
- **Coverage is partial.** About 54% of corpus documents (3251 of 6020) hold an unclassified
  list. For those, `compare` can say at best `SameUpToOrder`. Profile and Layout fall entirely
  in this case, which weakens the headline JTBD 1 for the most painful types.
- **Digests are only comparable within one basis.** A store must persist `basis()` with each
  digest. A crate upgrade that reclassifies a list changes the basis, so stored digests stop
  being comparable (`DifferentBasis`) and must be recomputed.
- **Exact text.** No trimming, so pretty-printed text content differs.
- **Root lookup.** The root must resolve to one type via the catalog. Callers must pass the
  descriptor themselves, and ambiguous roots are the caller's problem (see the helper in the
  corpus test and bench).
- **Normalizer identity.** How a user `Normalizer` contributes to the basis was not verified.
  If two different normalizers can share a basis, `compare` could say `Same` wrongly.
- **Cost.** Useful only with the generated type categories enabled, and `all-types` is the
  expensive part of the build. blake3 itself is small (no SIMD features).

## Benchmark needs

- **Exists:** `benches/canonical.rs` measures parse, `Document` parse, and parse plus digest
  over the retrieved corpus at `API_VERSION`, as bytes/s. No published figures were seen.
- **Needed:**
  - Digest-only cost, with the document pre-parsed, so digest overhead is separated from parsing.
  - Scaling by document size and complexity: small (CustomField), medium (Layout, Flow) and
    large (a Profile or PermissionSet with thousands of entries; CustomObject with many fields).
  - Lists with many items: set sort cost and unclassified dual-digest cost, from 10 to 10k items.
  - `digest_children` on large CustomObject and Workflow documents versus whole-document digest.
  - `compare` cost (expected trivial) and `basis()` cost, which should be cached.
  - Repo-scale throughput: a full source tree of 10k-100k files, single and multi-threaded,
    to support the CI-cache JTBD.
  - Error path: the cost of a fully refused document that has many problems.
  - Memory: peak allocation per digest for the largest documents.

## Open questions for the maintainers

1. Should `ListSemantics::Ordered` stay public with no generated user, or be documented as
   reserved?
2. How soon after a Salesforce release will regenerated types be published?
3. Can Profile and Layout lists be classified from any source? If not, should the docs say
   plainly that they always compare at best `SameUpToOrder`?
4. What is the stability promise for `Digest` values across patch releases, beyond `VERSION`?
   Does a reclassified list bump `VERSION`, or only change the basis?
5. How is a `Normalizer`'s identity bound into the basis, and can two normalizers collide?
6. Should busbar-sf-api's `sf-metadata/typed` enable `canonical` for retrieve-diff or
   skip-no-op-deploy features?
7. Is the status "preview" right, given that the digest format is versioned but the API has
   had one release?
