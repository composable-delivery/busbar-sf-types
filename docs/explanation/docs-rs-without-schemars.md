---
title: Why docs.rs is built without schemars
description: The memory a documentation build of busbar-sf-types needs, the limit of docs.rs, and what the schemars feature adds that the published documentation does not show.
---

# Why docs.rs is built without schemars

The [documentation on docs.rs](https://docs.rs/busbar-sf-types) is built with every feature of the crate but one, `schemars`. The reason is memory.

## The numbers

docs.rs gives a build 6.4 GB of memory.

| Documentation built with | Memory needed |
|---|---|
| every feature | about 10 GB |
| every feature but `schemars` | about 4 GB |

Nearly all of the difference is `schemars`, which derives a JSON Schema for every generated type. A build with every feature passes the limit of docs.rs; a build without `schemars` is within it.

## What docs.rs builds

The documentation is built with `full`, `dyn-component`, `registry`, `canonical`, `builders`, `text-pattern`, `origin` and every `sobject-…` feature. Every module but `schema_registry` is in it, and every generated type.

The repository's CI builds the documentation with the same features and denies warnings.

## What the published documentation does not show

With the `schemars` feature:

- every generated type implements `schemars::JsonSchema`;
- the module `schema_registry` is compiled. Its `schema_for_type` returns the schema of the enabled type a string names: a Rust name, or `module::Name` for a name two modules share.

Neither appears on docs.rs. The crate documentation and [Cargo features](../reference/features.md) state both.

The JSON Schema of a generated enum is a string with the enum's declared values, and that of a `Decimal` is a string with a pattern. `schema_for_type("PackageInstallRequest")` returns `None`: the record holds a secret and has no schema.

## The same cost in a program

A program that enables `schemars` compiles a schema derive for every enabled type. [Choose Cargo features](../how-to/choose-features.md) says how to keep the build time down.
