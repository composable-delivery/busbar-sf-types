---
title: Compare two copies of a component
description: Compare two copies of a metadata component whatever their formatting, and find the files that changed, with canonical digests under the canonical feature.
---

# Compare two copies of a component

Two copies of one component can differ as text and hold the same content: elements in another order, other indentation, comments, namespace prefixes or CDATA sections. With the `canonical` feature, a document is read against its type and reduced to BLAKE3 digests that such copies share.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["canonical", "automation"] }
```

`automation` holds `Workflow`, the type compared on this page. Enable the category of each type you compare.

The code is from `examples/canonical_digests.rs`, which runs against retrieved Workflow documents:

```text
cargo run -p busbar-sf-types --example canonical_digests --features canonical,automation
```

## Digest a document

<!-- example: crates/sf-types/examples/canonical_digests.rs#imports -->
```rust
use busbar_sf_types::canonical::{self, Comparison, Digests, Options};
use busbar_sf_types::descriptor::Described;
use busbar_sf_types::document::Document;
use busbar_sf_types::metadata::automation::Workflow;
```

<!-- example: crates/sf-types/examples/canonical_digests.rs#digest -->
```rust
/// The digests of a Workflow document.
fn digests(xml: &str) -> Result<Digests, Box<dyn Error>> {
    let document = Document::parse(xml)?;
    Ok(canonical::digest(
        &document,
        Workflow::DESCRIPTOR,
        &Options::new(),
    )?)
}
```

You name the type: `digest` takes its descriptor and does not guess it from the root element.

## Compare two copies

Here `rewritten` is the Workflow `org` with its two alerts exchanged, a comment added and the indentation removed:

<!-- example: crates/sf-types/examples/canonical_digests.rs#compare -->
```rust
let verdict = digests(&org)?.compare(&digests(&rewritten)?);
assert_eq!(verdict, Comparison::Same);
```

## Read the verdict

<!-- example: crates/sf-types/examples/canonical_digests.rs#verdicts -->
```rust
match digests(&org)?.compare(&digests(&edited)?) {
    Comparison::Same => println!("unchanged"),
    Comparison::Different => println!("changed"),
    Comparison::SameUpToOrder { lists } => println!("review the order of {lists:?}"),
    Comparison::DifferentBasis => println!("read differently: digest both again"),
    // `Comparison` is non-exhaustive.
    _ => println!("unknown verdict"),
}
```

| `Comparison` | Meaning |
|---|---|
| `Same` | the canonical forms are equal, order included |
| `Different` | they differ in more than the order of unclassified lists |
| `SameUpToOrder` | they differ only in the order of the lists named, and no source says whether that order is meaningful |
| `DifferentBasis` | the two were read from different type facts or options, so the digests say nothing |

## Lists whose order is unknown

The types know some lists to be sets, such as the alerts of a `Workflow`, and their order never counts. The order of every other list is unknown. Exchanging two additional addresses of an alert gives:

<!-- example: crates/sf-types/examples/canonical_digests.rs#up-to-order -->
```rust
let Comparison::SameUpToOrder { lists } = digests(&org)?.compare(&digests(&addresses)?) else {
    panic!("only the order of one list differs");
};
assert_eq!(lists, ["Workflow/alerts/ccEmails"]);
```

Do not treat `SameUpToOrder` as unchanged without deciding that for the list it names. It is common: `Profile` and `Layout` have no list known to be a set, so reordering one of their lists never gives `Same`.

## Find the files that changed

Keep the digests of one set of files, then compare a later set with them. `Digests` serializes with its basis:

<!-- example: crates/sf-types/examples/canonical_digests.rs#store -->
```rust
// `Digests` serializes, and holds the basis it was made under.
let mut store = BTreeMap::new();
for (name, xml) in &before {
    store.insert(name.clone(), digests(xml)?);
}
let saved = serde_json::to_string(&store)?;
```

<!-- example: crates/sf-types/examples/canonical_digests.rs#changed -->
```rust
/// The names of the files of `after` that are new or are not the same as in the saved store.
fn changed(saved: &str, after: &BTreeMap<String, String>) -> Result<Vec<String>, Box<dyn Error>> {
    let store: BTreeMap<String, Digests> = serde_json::from_str(saved)?;
    let mut names = Vec::new();
    for (name, xml) in after {
        let now = digests(xml)?;
        if store.get(name).map(|old| old.compare(&now)) != Some(Comparison::Same) {
            names.push(name.clone());
        }
    }
    Ok(names)
}
```

This compares only the files of the later set. To find deleted files, also look for names that are only in the store.

A crate upgrade or other `Options` can change the basis. The stored digests then compare as `DifferentBasis`, which `changed` above reports as a change. Digest the old files again.

## A document with undeclared content has no digest

<!-- example: crates/sf-types/examples/canonical_digests.rs#refused -->
```rust
let Err(error) = canonical::digest(&document, Workflow::DESCRIPTOR, &Options::new()) else {
    panic!("Workflow rules declare no isActive");
};
for problem in error.problems() {
    println!("no digest: {} ({})", problem.path(), problem.kind());
}
```

Retrieve at a supported API version, 66.0 to 68.0, so that the documents hold what the types declare.

## What counts as content

- Text is compared as decoded. Nothing is trimmed or case-folded.
- `true` and `1` of a boolean are one value, as are the other spellings XML Schema allows for integers and doubles.
- An element that is absent and one that is empty differ. So an element an org adds with its default value on retrieve, such as `reevaluateOnChange` of a workflow field update, makes the retrieved copy `Different` from the one that was deployed.

## More

- `Options::leave_out` leaves elements out of the form, and `Options::substitute` compares a string field through your own normalizer.
- `canonical::digest_children` digests each child of a parent document on its own, such as each rule of a `Workflow`.
- `examples/canonical_tree.rs` digests the files of a directory whose names end in `-meta.xml`, finding each type in the registry, and prints counts. It reads no other file, and it skips and counts a file whose type it cannot find or whose type has no descriptor. It fails when a file is refused or unreadable, or when it digests none:

```text
cargo run -p busbar-sf-types --example canonical_tree --features canonical,all-types,registry -- <directory>
```
