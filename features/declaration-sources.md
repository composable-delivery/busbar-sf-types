---
id: declaration-sources
name: Which input declared a type, field or enum value
status: preview
cargo_features: [declaration-sources]
in_default: false
in_full: true
modules: ["busbar_sf_types::descriptor"]
introduced: { release: 0.0.2, prs: [pending] }
changed:
  - { release: 0.0.2, pr: pending, summary: "feature added: the generator writes the declaration table; TypeDescriptor::declared_by, field_declaration and value_declared_by; declaration_inputs" }
docs: [docs/how-to/find-which-input-declared-a-field.md, docs/reference/features.md, docs/reference/modules.md, docs/how-to/choose-features.md, docs/explanation/how-the-types-are-generated.md, docs/index.md, CHANGES-0.0.2.md, README.md, crates/sf-types/README.md]
examples: [crates/sf-types/examples/declaration_sources.rs]
tests: [crates/sf-types/tests/declaration_sources.rs, crates/sf-types/src/descriptor/declarations/type_declaration.rs, sf-typegen/tests/it/declaration_table.rs]
benches: []
depends_on: [descriptor-and-org-support, type-generation-and-coverage]
---
# Which input declared a type, field or enum value

## What it is

The generator reads seven inputs: `@salesforce/types`, `@salesforce/packaging`, `sf-typegen/declarations`, `sf-typegen/schema/wsdl-additions.json`, `sf-typegen/schema/omissions.toml`, `sf-typegen/schema/text-kinds.toml` and itself. With the opt-in Cargo feature `declaration-sources`, a type descriptor states which of them declared the type, each field and each enum value, and which inputs later revised a field. The data is one generated table, `crates/sf-types/src/declaration_table.rs`. A type that the first package declared and nothing revised has no row. The feature only adds items.

It is a record of its own, not part of `descriptor-and-org-support`, because it has its own Cargo feature, table and job: the descriptors answer what a type holds, this answers why the crate says so.

API surface (all behind `declaration-sources`, in `busbar_sf_types::descriptor`):
- `declaration_inputs()`, `DeclarationInput` (`kind`, `name`, `version`), `DeclarationInputKind`.
- `TypeDescriptor::declared_by()`, `field_declaration(wire_name)`, `value_declared_by(value)`.
- `DeclarationSource` (`input`, `omission_basis`), `OmissionBasis` (`Retrieve`, `EvidenceUrl`, `ReferenceUrl`).
- `FieldDeclaration` (`declared_by`, `revised_by`), `Revision` (`by`, `change`), `Change`.
- The values serialize; with `schemars` they also have a JSON Schema.

## Jobs to be done

The users and the value here are inference; no user request is on record.

1. **Tool builder** (busbar-sf-api and others). When the crate refuses or accepts something that an org treats differently, I want to know whether Salesforce's package or this project declared it, so I can report it to the right place with the package version.
2. **AI agent builder.** When an agent explains a field to a person, I want to say where the declaration comes from, and cite the URL of an omission, so the person can check it.
3. **Documentation or editor tooling.** When I render a type's reference, I want to mark the fields no package has, so readers know the Salesforce package documentation will not show them.
4. **Maintainer of this crate.** When a new package version arrives, I want to see which omissions and additions still touch a type, so I can find entries to remove. The generator's own reports are the other way to do this.

## What you can build on it

- A "provenance" line in a hover or a generated reference page.
- A report of every field that departs from the packages, with evidence URLs.
- A bug-report helper that fills in the input and its version.

busbar-sf-api does not use it: a search of its `crates/` for these names found nothing.

## How it compares

`@salesforce/types` is one input and does not say what it lacks. No survey of other Rust crates or of Salesforce tools for this job was made, so no claim of difference is made here.

## History

| Release | PR | Change |
|---|---|---|
| 0.0.2 | pending | Feature added |

## Evidence

- `crates/sf-types/tests/declaration_sources.rs` (needs `all-types`): inputs against `package-lock.json`, every entry of the additions file, sources and omission bases, a `TextKind` revision on each field with a text kind, serialization.
- Unit tests in `descriptor/declarations/type_declaration.rs`: table order, no redundant row, lookup with and without a default.
- Example `examples/declaration_sources.rs`, run by `scripts/run-examples.mjs`.

## Documentation state

As of 0.0.2: guide `docs/how-to/find-which-input-declared-a-field.md`, its blocks taken from the example; rustdoc on the items; the release notes. No page says how an omission entry is added from this output.

## Gaps and risks

- A source is not a statement about any org, and `Package` does not mean the declaration is right.
- Revisions give the kind of change, not the earlier declaration.
- `declared_by` answers only for a descriptor equal in every part to a compiled-in one.
- Omission evidence URLs point at pages and third-party repositories that can move. Nothing checks them after they are committed, as far as was looked.
- The table states package names and versions, so every package update changes it.

## Benchmark needs

- Binary size of the table (110 KB of generated source; compiled size not measured). `benchmarks/scripts/compile-cost.mjs` has a set for the feature.
- `field_declaration` does two binary searches and a descriptor comparison, and `catalog()` builds on first use. A tool that walks every field of every type is the case to time.

## Open questions

1. Should a revision hold what the field was before?
2. Should there be a way to list every departure of the catalog without walking it?
