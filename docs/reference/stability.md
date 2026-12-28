---
title: Stability and support
description: What a 0.0.x version of busbar-sf-types promises, the Rust and Salesforce API versions it supports, why typed reads are strict, and its licence.
---

# Stability and support

## Versions

`busbar-sf-types` is at 0.0.x. **Any release may change the public API.** Cargo treats every 0.0.x version as incompatible with every other, so a requirement of `"0.0.2"` matches 0.0.2 only, and `cargo update` does not move you to 0.0.3. To upgrade, change the requirement and read the release notes (`CHANGES-<version>.md` in the repository).

A version on crates.io is never replaced. A release that does not compile, loses data or leaks a secret is yanked and followed by a new version. A yank does not break a `Cargo.lock` that already holds the version.

The version of the crate does not follow the version of `@salesforce/types`, the npm package most types are generated from.

What a release may change includes two things that need care on an upgrade:

- **The arguments of `new`** (the `builders` feature). `new` takes the required fields that are not `bool`, by position and in the order the struct declares them. A release can add, remove or reorder them, and two arguments of the same type that trade places still compile. The `with_` setters name each field, so they are the safer form where the type implements `Default`.
- **The basis of a canonical digest** (the `canonical` feature). Digests can be compared only when their `Digests::basis()` is equal. The basis covers the version of the canonical form, the facts of the type's descriptors and the options, so a release can change it. Store the basis beside the digests, and compute them again when it differs from the one the upgraded crate gives. `Digests::compare` returns `Comparison::DifferentBasis` in that case.

## Preview features

Every feature of 0.0.2 is **preview**: its API, names and behaviour may change in any release. The records in [features/](https://github.com/composable-delivery/busbar-sf-types/tree/main/features) state the status of each and its open risks.

The names of the type category features follow the org features that Salesforce's Metadata Coverage Report names, and a type can move to another module between releases. Import a type from the crate root, which does not depend on its module.

## Rust version

The minimum supported Rust version is **1.94**, stated as `rust-version` in `Cargo.toml`. It can be raised in any release, and the release notes say so. The repository builds with a newer toolchain, the one `rust-toolchain.toml` pins; that is not a requirement on users.

## Salesforce API versions

The types describe API version **68.0** (`API_VERSION`). The supported versions are **66.0 to 68.0**: with the `api-versions` feature, `SUPPORTED_API_VERSIONS` states that range, and a document can be checked as the version its `package.xml` states. See [check a document as an API version](../how-to/check-as-an-api-version.md) for how far that check goes: it refuses what an org is known not to declare, and accepts what has no known history.

Salesforce releases three API versions a year. The intention is one release of the crate for each: regenerate the types when `@salesforce/types` publishes the version, and record the version's history. This is an intention and not a schedule. Which older versions stay supported is decided for each release and stated in its notes.

## Typed reads are strict

A typed read refuses a document that holds what its type does not declare: an element, an attribute, an enum value or a JSON key. It also refuses `xsi:nil` where a value is needed. It returns an error that names what it refused (`XmlError::Undeclared`, `UndeclaredValues` and `NilRequired` for XML) and never drops it in silence. There is no lenient mode, and none is planned.

For a program that uses the crate, this means:

- **Retrieve at a supported API version.** State 66.0, 67.0 or 68.0 in the `package.xml` of a retrieve. An org on a newer release still serves these versions, so it can be read before the crate supports its newest version.
- **Expect an error for newer content**, not a partial value. A document retrieved at a later version may hold something the types lack.
- **Handle the error for each document**, so that one refused component does not stop the others.

A refusal of a document retrieved at a supported version is a gap in the types. [Report it](https://github.com/composable-delivery/busbar-sf-types/issues) with the element that the error names.

## What the types are checked against

The types are generated from what Salesforce's packages declare. The test corpus, retrieved from one Developer Edition org at 66.0, 67.0 and 68.0, holds documents of 341 of the 1,001 types that implement `MetadataType`. **The other 660 have no retrieved document of their own.** Some may appear inside other documents, but do not take it that any of them has been compared with what an org returns: read your own retrieve of such a type before you depend on it.

## Platforms

CI builds and tests on 64-bit Linux (`ubuntu-latest`). It also checks that the library compiles for `wasm32-unknown-unknown`, with the default features and with `full`, but runs no test on that target.

## Licence

The crate is licensed under `MIT OR Apache-2.0`, at your choice. The generated types are derived from Salesforce's `@salesforce/types`, `@salesforce/packaging` and source-deploy-retrieve; their notices ship with the crate (`licenses/Salesforce-LICENSE.txt` and `ATTRIBUTION.md`). The published 0.0.1 was licensed BSD-3-Clause.
