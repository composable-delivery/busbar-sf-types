# Feature registry

This directory holds one record for each user-facing feature of `busbar-sf-types`. A record states what the feature is for (jobs to be done), which Cargo features turn it on, which PRs introduced and changed it, where it is documented, tested and benchmarked, what it depends on, and its open risks.

The registry serves three purposes:

1. **Traceability.** Every merged PR maps to at least one feature id or to one non-feature area (below). A change that maps to neither is a gap in the registry or a PR that should not have merged unlabeled.
2. **Release notes.** `CHANGES-<version>.md` entries name the feature ids they touch, so a release can be read per feature.
3. **Product review.** Status, value and top job in the index show where the crate is strong and where it still needs work. Doc gaps, bench needs and risks are kept in each record.

The records were first written for the 0.0.2 review (everything in `v0.0.1..origin/main`, 198 non-merge commits, 50 merged PRs). The bodies, and their line numbers, describe `origin/main` at 6092b3e2. The front matter and the Cargo feature names have since been brought up to the 0.0.2 release branches; where a body quotes a documentation page, the quotation is as the page was at 6092b3e2.

## Record format

Each record is `features/<id>.md`: YAML front matter, then a Markdown body. Every record has these 14 keys:

```yaml
---
id: registry                      # kebab-case; equals the file name; used in labels (feature:<id>)
name: Metadata type registry      # human title
status: preview                   # experimental | preview | stable | deprecated
cargo_features: [registry]        # Cargo features of crates/sf-types that turn it on.
                                  # "none" (or "none (...)") means always compiled. Quote any item that holds a comma or "::".
in_default: false                 # compiled with default features? (a trailing comment may qualify a partial answer)
in_full: true                     # compiled with `full`? `full` is every feature, so always true
modules: ["busbar_sf_types::registry"]   # public paths, quoted, fully qualified
introduced: { release: 0.0.2, prs: [113] }   # prs: [] when it came with the initial commit
changed:                          # one entry per PR that changed it, oldest first; a PR may appear more than once
  - { release: 0.0.2, pr: 131, summary: "..." }   # pr: pending until the change has a PR
docs: [docs/how-to/look-up-a-metadata-type.md, ...]
examples: [crates/sf-types/examples/registry.rs]   # programs that use the feature; CI runs them
tests: [crates/sf-types/tests/registry.rs, ...]
benches: []
depends_on: [descriptor-and-org-support]   # ids of other records; each must exist in this directory
---
```

A record names at least one example, and in `docs` a how-to page that shows a region of one of its examples. A feature that cannot have one of the two says why in `examples_exemption` or `docs_exemption`, a sentence; no record has one now.

The body has the sections the 0.0.2 PMs used: summary, jobs to be done, market and value, history (Release | PR | Change table), evidence, doc gaps, bench needs, risks, open questions. When a stacked PR reached `main` through another PR, its `changed` summary says "reached main via #N".

Validate the front matter with any YAML 1.1 parser (for example `ruby -ryaml`); paths with `::` must be quoted or libyaml rejects them.

## Index

"Last changed" is the last PR in the record's history that touched the feature, with the date it reached `main`.

| id | name | status | cargo features | introduced | last changed | value | top job |
|---|---|---|---|---|---|---|---|
| [typed-xml-documents](typed-xml-documents.md) | Typed reads and writes of metadata XML | preview | none (always) | 0.0.1 (initial commit); strict in 0.0.2 | #161 (2026-12-23) | high | Read and write Metadata API payloads as typed structs without silent data loss |
| [document-model](document-model.md) | Document: a metadata document as written | preview | none (always) | 0.0.2 (#113) | #160 (2026-12-23) | high | Change one value in a file kept in git and get a one-line diff |
| [descriptor-and-org-support](descriptor-and-org-support.md) | Type descriptors, catalog and OrgSupport | preview | none; `metadata_api` + `registry` for OrgSupport | 0.0.2 (#113, #135) | #161 (2026-12-23) | high | Look up a type's name, kind, fields and feature from a static table, no Node runtime |
| [document-checks-and-dyn-component](document-checks-and-dyn-component.md) | Document checks and parse-by-type-name | preview | none (checks); `dyn-component`; `api-versions` | 0.0.2 (#113) | #161 (2026-12-23) | high | Validate changed `*-meta.xml` offline in CI with path-level findings |
| [api-versions](api-versions.md) | Checks as a package's API version | preview | `api-versions` | 0.0.2 (#113) | #161 (2026-12-23) | medium | Find what an older production org will refuse before a deploy |
| [scratch-org-requirements](scratch-org-requirements.md) | Scratch org requirements of a type | preview | `scratch-org-requirements` | 0.0.2 (#134) | #135 (2026-12-13 via #113) | medium | Derive the scratch features and settings a metadata set needs |
| [declaration-sources](declaration-sources.md) | Which input declared a type, field or enum value | preview | `declaration-sources` | 0.0.2 (pending) | pending | medium | Tell whether Salesforce's package or this project declared a field |
| [documentation-links](documentation-links.md) | Links from a type to its documentation page | preview | `documentation-links` | 0.0.2 (pending) | pending | medium | Show the reference page of the type in front of a user or agent |
| [registry](registry.md) | Metadata type registry (SDR table) | preview | `registry` | 0.0.2 (#113) | #132 (2026-12-13 via #113) | high | Classify project files by suffix/directory and find the parent type in Rust |
| [canonical-digests](canonical-digests.md) | Canonical form and BLAKE3 digests | preview | `canonical` | 0.0.2 (#128) | #161 (2026-12-23) | high | Compare retrieves by digest so order and formatting noise is not a change |
| [sobjects-record-id-values](sobjects-record-id-values.md) | Typed sObject records, record IDs and checked values | preview | none (vocabulary); `text-pattern`; `origin`; 10 x `sobject-*`; `all-sobjects` | 0.0.2 (#113, #129) | #113 (2026-12-13) | medium | Deserialize Tooling/REST results into checked records with lossless picklists |
| [builders](builders.md) | Generated constructors and setters | preview | `builders` | 0.0.2 (#141, #142) | #142 (2026-12-14) | medium | Build metadata fixtures in one expression, without XML boilerplate |
| [json-and-schemars](json-and-schemars.md) | JSON serde and JSON Schema | preview | none (serde JSON); `schemars`; `text-pattern` | 0.0.2 (#98) | #162 (2026-12-23) | medium | Give an LLM the exact schema of a metadata type and reject invented fields |
| [type-generation-and-coverage](type-generation-and-coverage.md) | Generated Metadata, settings and packaging types | preview | `common` (default), ~190 category features, `settings`, `packaging`, `metadata_api`, `deploy`, `all-types`, `full`, ... | 0.0.1 (initial commit); reworked in 0.0.2 | #154 (2026-12-23) | high | Complete, schema-faithful metadata types so nobody hand-models XML |

Every hand-named Cargo feature of `crates/sf-types/Cargo.toml` is listed in the `cargo_features` of a record; the generated category features are covered as a group by `type-generation-and-coverage`. `scripts/check-feature-registry.rb` checks this.

`full` enables every feature of the crate. `all-types` enables every generated type category, `all-sobjects` the ten `sobject-*` features, and `metadata-etl` is `all-types`, `api-versions` and `scratch-org-requirements`, which is what `full` enabled on `main` before the groups. In the published 0.0.1, `full` was every category and the `uncategorized` module.

## Pending entries

The 0.0.2 release branches have no pull request numbers yet. Their `changed:` entries say `pr: pending`; RELEASING.md replaces each with its number before the tag. Changes there that belong to an area and to no record:

| change | area |
|---|---|
| Licence moved from BSD-3-Clause to `MIT OR Apache-2.0`, with the Salesforce notice in `licenses/` | `area:release` |
| cargo-deny, the release workflow and the types-update workflow | `area:ci` |

## Non-feature areas

Changes that are not part of a user-facing feature still need a home. Use exactly one of these area ids (label `area:<id>`):

| area | covers | examples since v0.0.1 |
|---|---|---|
| `area:docs-site` | `docs/`, `site/` (Astro Starlight), Pages workflows, READMEs, the retired type-graph explorer | #45, #48, #50, #52, #55, #57, #62, #118 |
| `area:benchmarks` | `crates/sf-types/benches/`, `bench.yml`, `docs/reference/benchmarks.md` and the memory report | #157, #162 (with a feature) |
| `area:ci` | `.github/workflows/` other than bench and pages, the nightly types-update workflow, release workflow | #46, #111 |
| `area:deps` | dependency and GitHub Action bumps (Dependabot or manual) | #2, #3, #4, #33, #67, #80, #85, #86, #88, #90, #92, #93, #107, #110 |
| `area:test-corpus` | test fixtures, the `sf-metadata-fixtures` submodule, `fixture-components` (publish = false), corpus suites | #132, #136, #137, #158 (each also with a feature) |
| `area:release` | version bumps, `CHANGES-*.md`, upgrade guides, publishing | commits 480ab859, 8c0ef436, d15ed95b inside #113 |

A PR may carry a feature label and an area label. A PR with only an area label is fine for infrastructure; a PR that changes `crates/sf-types/src` or `sf-typegen/src` should carry at least one `feature:<id>`.

## PR to feature map (every PR merged since v0.0.1)

The v0.0.1 tag is 9a90c0dc (2026-02-02T05:44Z). PRs #1, #15, #20, #21, #24, #25 and #27 merged before it and are part of 0.0.1. The table lists the 50 PRs merged after it. "Base" is the branch the PR merged into; "Reached main" is how its commits got to `main`.

| PR | merged | base | reached main | title (short) | feature ids | area |
|---|---|---|---|---|---|---|
| #2 | 2026-02-02 | main | itself | bump actions/setup-node 4 to 6 | - | deps |
| #3 | 2026-02-02 | main | itself | bump actions/checkout 4 to 6 | - | deps |
| #4 | 2026-02-02 | main | itself | bump actions/upload-artifact 4 to 6 | - | deps |
| #33 | 2026-02-02 | main | itself | bump convert_case 0.10 to 0.11 | - | deps |
| #42 | 2026-02-02 | main | itself | type dependency graph for automated categorization | type-generation-and-coverage | docs-site |
| #45 | 2026-02-03 | main | itself | GitHub Pages site for type dependency exploration | - | docs-site |
| #46 | 2026-02-03 | main | itself | fix YAML in update-types workflow PR body | - | ci |
| #48 | 2026-02-03 | main | itself | fix missing type-graph.json on Pages | - | docs-site |
| #50 | 2026-02-03 | main | itself | fix graph viewer loading | - | docs-site |
| #52 | 2026-02-03 | main | itself | rebuild Pages site with React/reagraph | - | docs-site |
| #55 | 2026-02-03 | main | itself | refactor front-end UX of Pages site | - | docs-site |
| #57 | 2026-02-03 | main | itself | Tailwind for reablocks | - | docs-site |
| #59 | 2026-02-03 | main | itself | XML serialization/deserialization | typed-xml-documents, type-generation-and-coverage | - |
| #62 | 2026-06-07 | main | via #98 (its 4 commits are in #98) | redesign Types Explorer UI | - | docs-site |
| #67 | 2026-12-08 | main | itself (squash) | bump petgraph 0.6.5 to 0.8.3 | - | deps |
| #80 | 2026-12-08 | main | itself (squash) | bump actions/upload-artifact 6 to 7 | - | deps |
| #85 | 2026-12-08 | main | itself (squash) | bump actions/deploy-pages 4 to 5 | - | deps |
| #86 | 2026-12-08 | main | itself (squash) | bump actions/configure-pages 5 to 6 | - | deps |
| #88 | 2026-12-08 | main | itself (squash) | bump actions/upload-pages-artifact 3 to 5 | - | deps |
| #90 | 2026-12-08 | main | itself (squash) | bump oxc_diagnostics 0.111 to 0.123 | - | deps |
| #92 | 2026-12-08 | main | itself (squash) | bump toml 0.9 to 1.1 | - | deps |
| #93 | 2026-12-08 | main | itself (squash) | bump quick-xml 0.31 to 0.39 (later 0.42 in #113) | typed-xml-documents (indirect) | deps |
| #98 | 2026-06-07 | main | itself | JSON schema generation, explorer site, categorization | json-and-schemars, type-generation-and-coverage | docs-site |
| #103 | 2026-06-07 | main | itself | all packaging-related types | type-generation-and-coverage, json-and-schemars | - |
| #107 | 2026-12-08 | main | itself (squash) | bump actions/checkout 6 to 7 | - | deps |
| #110 | 2026-12-08 | main | itself (squash) | minor-and-patch group, 11 updates | - | deps |
| #111 | 2026-10-15 | main | itself (squash) | nightly types update replaces its own branch | - | ci |
| #113 | 2026-12-13 | main | stack merge 31b837e1 (titled #118) | busbar-sf-types 0.0.2 umbrella (107 commits) | typed-xml-documents, document-model, descriptor-and-org-support, document-checks-and-dyn-component, api-versions, registry, sobjects-record-id-values, json-and-schemars, type-generation-and-coverage; data for scratch-org-requirements | release, test-corpus, benchmarks, ci |
| #118 | 2026-12-13 | fix/generated-type-references | itself (31b837e1, top of the #113 stack) | documentation site replaces type-graph site | - | docs-site |
| #128 | 2026-12-10 | fix/generated-type-references | via #113 | canonical form and digests | canonical-digests, document-model, descriptor-and-org-support, registry | - |
| #129 | 2026-12-10 | feat/canonical-hash-review | via #113 | string fields that name object/field/formula | sobjects-record-id-values, type-generation-and-coverage, descriptor-and-org-support | - |
| #130 | 2026-12-10 | feat/string-field-kinds | via #113 | omissions proved by the retrieve | type-generation-and-coverage | test-corpus |
| #131 | 2026-12-10 | fix/omissions-proved-by-the-retrieve | via #113 | list set semantics from registry files | canonical-digests, registry, descriptor-and-org-support, type-generation-and-coverage | - |
| #132 | 2026-12-10 | feat/list-semantics-from-registry | via #113 | retrieved documents as test inputs | canonical-digests, registry, api-versions, document-checks-and-dyn-component, type-generation-and-coverage | test-corpus |
| #134 | 2026-12-12 | test/retrieved-documents-as-test-inputs | via #139, #113 | scratch-org-requirements feature | scratch-org-requirements, descriptor-and-org-support | - |
| #135 | 2026-12-12 | feat/scratch-org-requirements | via #139, #113 | OrgSupport; folder type judged by content | descriptor-and-org-support, scratch-org-requirements | - |
| #136 | 2026-12-12 | feat/org-support | via #139, #113 | fixture-components crate | type-generation-and-coverage, canonical-digests (test) | test-corpus |
| #137 | 2026-12-12 | feat/built-fixture-components | squashed into #136 (c87287a2 is not on main) | read the retrieve of the built components | document-checks-and-dyn-component | test-corpus |
| #139 | 2026-12-12 | fix/generated-type-references | via #113 | merge #134 to #137 into the 0.0.2 branch | (carrier only) | - |
| #141 | 2026-12-13 | fix/generated-type-references | via #142 (merged 28 s after #113 landed) | constructors and setters behind `builders` | builders | - |
| #142 | 2026-12-14 | main | itself | builders into main, plus docs and CI | builders, json-and-schemars (docs.rs without schemars) | docs-site, ci |
| #154 | 2026-12-23 | main | itself | types for @salesforce/types 1.9.0 | type-generation-and-coverage | - |
| #155 | 2026-12-21 | main | itself | documentation index skips one release's pages | type-generation-and-coverage (Salesforce doc links) | - |
| #156 | 2026-12-22 | main | itself | list-field allocations (fixes #119) | typed-xml-documents, type-generation-and-coverage, canonical-digests (bench), document-checks-and-dyn-component | benchmarks |
| #157 | 2026-12-23 | main | itself | memory report where the bench page is rendered | - | benchmarks, ci |
| #158 | 2026-12-23 | main | via #160 (its commit 08b0cc87 is in #160) | update properties on every thread | document-model | test-corpus |
| #159 | 2026-12-23 | main | via #160 (its commit 23d0f697 is in #160) | write a component into a document through its type | document-model, document-checks-and-dyn-component | - |
| #160 | 2026-12-23 | main | itself (d9016377) | every typed read checks the document | typed-xml-documents, document-model, descriptor-and-org-support, document-checks-and-dyn-component, api-versions, canonical-digests, type-generation-and-coverage | - |
| #161 | 2026-12-23 | feat/strict-reads | itself (0ada64dc on main's first-parent line, stack merge) | refuse undeclared keys and attributes | typed-xml-documents, descriptor-and-org-support, document-checks-and-dyn-component, api-versions, canonical-digests | - |
| #162 | 2026-12-23 | main | itself | JSON beside XML benchmarks | json-and-schemars | benchmarks |

Direct pushes: none. Every commit on `main`'s first-parent line since v0.0.1 is a GitHub merge or squash commit of a PR, and every one of the 198 non-merge commits in `v0.0.1..origin/main` belongs to at least one PR above.

## How to keep this current

1. **Every PR names its feature ids or area.** `.github/pull_request_template.md` asks:

   ```markdown
   ## Features
   <!-- One or more ids from features/README.md, or an area. -->
   Feature: `feature:<id>` (, `feature:<id>`)
   Area: `area:<docs-site|benchmarks|ci|deps|test-corpus|release>`
   - [ ] The record's `changed:` list has an entry for this PR (or this PR adds a new record)
   - [ ] CHANGES entry names the feature id
   ```

2. **Labels.** One GitHub label per record, `feature:<id>`, and one per area, `area:<id>`. Dependabot gets `area:deps` from `.github/dependabot.yml` (`labels:`). Stacked PRs carry their own labels; the carrier PR (e.g. #113, #139) adds the union.
3. **Changelog entries reference feature ids.** Each bullet in `CHANGES-<version>.md` starts with or ends in `[feature:<id>]`, so a release can be filtered by feature.
4. **A new feature needs a new record.** A PR that adds a Cargo feature, a public module, or a new job a user can do adds `features/<id>.md` with the front matter above. A PR that changes one appends to its `changed:` list. When a release is cut, bump `status` where it changed and refresh "last changed" in the index.
5. **The check.** `ruby scripts/check-feature-registry.rb` fails when a hand-named Cargo feature is in no record's `cargo_features`; when a record's front matter does not parse, lacks one of the 14 keys, has an `id` that is not its file name, or names a `depends_on` record, a docs, tests or benches path that does not exist; and when a record is missing from the index above. The release workflow runs it. It does not check pull request labels: that is still to be written.
