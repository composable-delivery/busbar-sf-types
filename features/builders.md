---
id: builders
name: Generated constructors and setters
status: preview
cargo_features: [builders]
in_default: false
in_full: true
modules: ["busbar_sf_types::metadata", "busbar_sf_types::common", "busbar_sf_types::packaging", "busbar_sf_types::settings"]
introduced: { release: 0.0.2, prs: [141, 142] }
changed:
  - { release: 0.0.2, pr: pending, summary: "full now enables it: full is every feature of the crate, checked by sf-typegen/tests/it/feature_groups.rs" }
docs: [docs/how-to/build-a-component.md, docs/reference/features.md, docs/how-to/choose-features.md, docs/explanation/docs-rs-without-schemars.md, crates/sf-types/src/lib.md, README.md, CHANGES-0.0.2.md]
tests: [crates/sf-types/tests/constructors.rs, sf-typegen/src/declarations/constructors.rs (unit tests), fixture-components]
benches: []
depends_on: [type-generation-and-coverage, typed-xml-documents]
---
# Generated constructors and setters

## What it is

`builders` is an opt-in Cargo feature with no dependencies (`builders = []`, crates/sf-types/Cargo.toml:261 on main). It adds no module and no trait. The generator (sf-typegen/src/declarations/constructors.rs, 718 lines) writes one `#[cfg(feature = "builders")] impl X { ... }` block after each generated struct. The `sobjects` records are the exception and get no block. The feature only adds methods and changes none. It is not in `default`, because it adds an `impl` block to each enabled struct; `full` enables it. On main there are 2,190 gated blocks under crates/sf-types/src, containing about 18,750 `with_` methods (counted with `git grep` on main).

API per struct:
- `new(required...) -> Self`. It takes the fields that are neither `Option` nor `Vec`, other than `bool`, in declaration order.
  - A required `bool` starts `false` and is set with its setter.
  - A struct with more than `MAX_ARGUMENTS = 7` arguments gets no `new` (constructors.rs:20, 242).
  - A struct with no arguments and no `Default` gets no `new` either (constructors.rs:242).
  - A struct with zero arguments gets `new()` with no parameters: 651 blocks.
  - About 30 structs have no `new`. Almost all are packaging, Tooling or result types: `Package2Version`, `DeployResult`, `FileProperties`, `PackageUploadRequest`, and others. A few are metadata types: `Letterhead`, `Network`, `NetworkBranding`, `DebugLevel`.
- `with_<field>(mut self, ..) -> Self`, marked `#[must_use]`, for every field.
  - An `Option` field is set to `Some`.
  - A `Vec` or map setter takes an iterator and appends with `extend` (constructors.rs:299, 308). An `Option<Vec<_>>` field is first set to an empty `Some` (`get_or_insert_with(Vec::new)`, unit test at constructors.rs:499).
  - Strings are passed as `impl Into<String>`.
  - A boxed field takes the unboxed type.
  - Raw identifiers drop `r#`: `r#type` gives `with_type`.

Large types do have a `new`: `Flow::new(label)` (metadata/flows.rs:486) and `CustomObject::new()` (metadata/objects.rs:3907).

This is separate from the ungated, hand-written `const fn` builders on the sObject descriptors (`SObjectDescriptor`, `SObjectFieldDescriptor`, `ChildRelationship`). Those came with #128-#137 and are not part of this feature.

## Jobs to be done

1. **Tool builder (CLI, CI or scaffolder author).** When I generate Metadata API components from code (templates, scaffolds, migrations), I want to build typed components in a few chained calls, so I can emit XML that matches the schema without writing XML strings. Evidence: fixture-components builds a deployable directory this way and is byte-compared with `built/` (commit 8ff40626).
2. **Test author.** When I need metadata fixtures for deploy, diff or parse tests, I want one-expression construction of a valid component, so I can write tests without XML boilerplate. Evidence: tests/constructors.rs and fixture-components. This is the nearest-term real use.
3. **AI-agent tool builder.** When an LLM tool call has to produce a Flow, an object or a permission set, I want a closed, typed set of fields to build into, so I can reject invented fields before deploy. Evidence of the pain: [Salesforce Developers blog on Metadata API context skills](https://developer.salesforce.com/blogs/2026/07/build-smarter-with-metadata-api-context-skills) and [Salesforce Engineering on constrained Flow generation](https://engineering.salesforce.com/how-agentforce-achieved-accurate-flow-generation-across-461-billion-monthly-executions-using-a-constrained-dsl/). These are vendor sources, read from search snippets only. Whether this job needs `builders` rather than serde and `schemars`, which are more likely the agent path, is inference.
4. **Rust API-client author (busbar-sf-api).** When I write deploy helpers in Rust, I want to build the metadata payload ergonomically, so I can offer high-level "create this field" or "deploy this object" calls on top of the types. Inference: nothing does this today.
5. **ISV or platform team.** When I generate many near-identical components per org, customer or API version, I want to compose them with append-style setters, so I can ship consistent metadata at scale. Inference.

## What you can build on it

- Metadata-as-code in Rust: a typed DSL or SDK that builds components and writes them with `XmlSerializable::to_metadata_xml`.
- Fixture and property-test generators for metadata tooling. These are a good dogfooding target for busbar-sf-api tests.
- Scaffolders that emit objects, fields and permission sets from a spec. `sf` CLI generators already cover part of this, so the novelty is low.
- CI checks that generate expected metadata and diff it against the repository.
- An agent or MCP toolkit that validates generated components before deploy. It would likely pair `builders` with `schemars` and the document checks.
- **busbar-sf-api today:** it does not enable `builders`. Its Cargo.toml files list feature sets without it. Its pin of busbar-sf-types is rev 6092b3e2 with `default-features = false`. No calls to generated `new` or `with_` were found in sf-metadata; the `.with_` hits are unrelated builders. **It could** enable `builders` in sf-metadata's `typed` path to offer helpers that build components for deploy.

## How it compares

- **TypeScript.** jsforce ([metadata.d.ts](https://cdn.jsdelivr.net/npm/jsforce@3.10.15/lib/api/metadata.d.ts)) and [`@salesforce/types`](https://www.npmjs.com/package/%40salesforce%2Ftypes) ship Metadata API typings. In TS, object literals do the builder's job, so typed shapes are table stakes there.
- **Rust Salesforce crates.** rustforce, force, salesforce-client and salesforce_core are REST clients. From search results, none appears to model the Metadata API type tree. Their sources were not opened, so this is not verified.
- **Generic Rust builder crates** ([derive_builder, typed-builder, bon](https://bon-rs.com/guide/alternatives)) use proc macros, and some use typestate. Generating plain setters at codegen time avoids proc-macro and typestate compile cost across about 2,190 types. That this is a real advantage is inference; it has not been measured here. The trade-off is that there is no `build()` and no completeness check beyond the `new` arguments.
- **Differentiated:** constructors over almost the whole Metadata API surface in Rust, with required fields visible in the `new` signature.
- **Table stakes:** chained setters themselves. Struct literals with `..Default::default()` already work without the feature. The added value is chaining, `Into<String>`, append semantics, and `new` documenting what is required.

## History

| release | PR | change |
|---|---|---|
| 0.0.2 | #141 (authored, base `fix/generated-type-references`, merged 2026-12-13) | 2763c290 adds the generator, the `builders` feature and README/lib.md/CHANGES entries. 00ff51f1 regenerates the types. 8ff40626 rewrites fixture-components with `new`/setters and adds tests/constructors.rs |
| 0.0.2 | #142 (carried to main, merged 2026-12-14) | Merges #141. 2f3f3666 adds docs/how-to/build-a-component.md, lists `builders` in features.md and choose-features.md, and builds it on docs.rs and in the CI doc and fixture jobs |
| 0.0.2 | #136 (prerequisite, not this feature) | Introduced fixture-components, which #141 later rewrote to use `builders` |

No later change specific to `builders` was found in v0.0.1..main.

## Evidence

- crates/sf-types/tests/constructors.rs (192 lines). It is registered at Cargo.toml:211-212 with required-features `builders`, reports, custommetadata, apex, objects, permissions, ai and automation. Tests:
  - A report with nested columns equals its struct literal.
  - A list setter called twice appends.
  - An `Option` enum is set to `Some`.
  - A string list takes `&str` and `String`.
  - An xsi value in custom metadata.
  - A struct without `Default` is built by `new`.
  - A boxed field takes the unboxed value.
  - A required `bool` starts `false`.
  - A built report and a built permission set read back as themselves through `XmlSerializable`.
- Generator unit tests in sf-typegen/src/declarations/constructors.rs, for example `seven_required_fields_have_a_new_and_eight_have_none` (line 430), extend-in-place for required lists (line 519), and map setters (around lines 624-644).
- fixture-components is a real consumer, byte-compared with `built/`.
- CI: .github/workflows/ci.yml:195 runs `cargo test -p busbar-sf-types --features all-types,dyn-component,registry,scratch-org-settings,canonical,builders`. Line 219 is the doc job with `builders`.
- No example in crates/sf-types/examples and no bench uses `builders`. The only cost figure is in the 2f3f3666 commit message: rustdoc peak memory with the docs.rs features was 5.3 GB without the feature and 5.5 GB with it, on macOS.
- No property or fuzz test checks the generator against all generated types. Coverage beyond the samples comes from CI compiling `all-types` plus `builders`.

## Documentation state

Exists: a how-to page (docs/how-to/build-a-component.md), a feature reference row (docs/reference/features.md:31, with notes at lines 37 and 76), choose-features.md, lib.md, README.md, the Cargo.toml comment, and CHANGES-0.0.2.md:44 and 185. The prose agrees with the generator on `new` arguments, the seven-argument cap, `bool`, append semantics, `Into<String>` and boxing.

Missing or wrong:
- The "lists and maps add" snippet on build-a-component.md uses `CustomField` and `CustomObject` without `use` lines or the `objects` feature in the TOML block (the block lists only `builders` and `reports`).
- The "set a value only sometimes" snippet uses an undefined `description`. The snippets are illustrative and not compile-checked; whether site pages are doc-tested was not verified (assumed not).
- The page does not say that a struct with zero required fields gets a no-argument `new()`. It also does not say that a struct with no `Default` and no arguments gets no `new`, a second reason to lack one besides the seven cap.
- The `Package2Version` example suggests that missing `new` is rare and about size. The ~30 types without it are mostly packaging, Tooling and result types; no list is published.
- How setter names come from raw identifiers (`r#type` gives `with_type`) is not documented.
- Typed enum arguments are not documented, though the example shows one.
- `Option<Vec<_>>` setters turn `None` into `Some` on first call. This is not documented.
- Generated rustdoc is minimal ("Sets `Id`."). It does not repeat the append rule on list setters.
- The descriptor `const fn` builders in `sobjects` are a different API style and are not contrasted with `builders` anywhere. Users may confuse them.
- docs/how-to/upgrade-from-0-0-1.md does not mention `builders`. That is acceptable because it is additive, but it is a discoverability gap.

## Gaps and risks

- **Opt-in.** `new` and `with_` exist only with `builders` or `full`; a user of a type category alone may assume they do not exist.
- **No `new` for some types.** Types over the cap or without `Default` have none. These are mainly packaging and Tooling result structs.
- **Semver hazard.** `new` argument order follows schema declaration order. When a regenerated API version adds, removes or reorders a required field, every caller of that `new` breaks. Not covered by any stated policy.
- **No way to replace or clear.** Setters append to lists and maps and cannot clear them or reset to `None`. Assign the public field instead, as the docs say.
- **No validation.** There is no `build()`; only the `new` arguments are enforced by the compiler. Nothing checks that values are valid for the org.
- **No help with records.** `sobjects` records are excluded.
- **Not `const`**, unlike the descriptor builders.
- **Compile cost not measured.** Beyond the +0.2 GB rustdoc figure, compile-time and binary-size impact with `builders` are not measured.

## Benchmark needs

None exist today. Worth measuring:
- **Compile cost.** `cargo build` and `cargo check` time, plus rlib size, with and without `builders`, at three scales: one category (`reports`), a mid set (objects, permissions, automation), and `all-types`. Track this per release, because it is the stated reason the feature is opt-in.
- **Rustdoc memory and time** with the docs.rs feature set, with and without `builders`, as a regression check on the 5.3 to 5.5 GB figure.
- **Runtime construction** of a small component (Report), a medium one (CustomObject with 50 fields), and a large one (Flow with hundreds of elements), built with setters versus a struct literal. Expect near parity. A bench would confirm the setters inline and that `extend` does not reallocate badly.
- **End to end:** build and then `to_metadata_xml`, for 1, 100 and 10,000 components. This is the generator and fixture job at scale.

## Open questions for the maintainers

1. Is the argument order of `new` part of the semver contract? If so, how will regeneration on a new API version be handled: a changelog note, a deprecation, or keyword-style alternatives?
2. Settled for 0.0.2: `full` enables `builders`, as it enables every feature.
3. Should the ~30 types without `new` be listed in the docs, or given a `new` with all required fields?
4. Is an opt-in validating `build()`, or a `set_`/`clear_` variant for lists, planned?
5. Should the snippets on build-a-component.md be compile-checked, for example by moving them into an example or a doc-test?
6. Does busbar-sf-api plan to enable `builders` in sf-metadata for typed deploy helpers?
