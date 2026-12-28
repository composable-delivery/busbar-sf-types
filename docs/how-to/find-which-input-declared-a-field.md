---
title: Find which input declared a type, field or enum value
description: Ask a type descriptor whether a Salesforce package, the WSDL additions, an omission or the generator declared a type, a field or an enum value.
---

# Find which input declared a type, field or enum value

The types are generated from several inputs: the npm packages `@salesforce/types` and `@salesforce/packaging`, declarations in the repository of the crate, two files that add what the packages lack, a file that states the kind of text of some string fields, and the generator itself. With the `declaration-sources` feature, a type descriptor states which of them declared a type, a field or an enum value. Use it to decide how to report a wrong or surprising field, or to show a reader where a field comes from.

A source says what the generator read. It does not say that an org accepts the field, and it is not a mark of quality.

## Enable the features

Enable `declaration-sources` and the [category features](./choose-features.md) of the types you ask about:

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = [
    "declaration-sources",
    "apex", "custommetadata", "lwc", "objects",
] }
```

## List the inputs

<!-- example: crates/sf-types/examples/declaration_sources.rs#inputs -->
```rust
use busbar_sf_types::descriptor::{declaration_inputs, DeclarationInputKind};

// A package has a version. The other inputs are files of the generator's repository.
for input in declaration_inputs() {
    let is_package = input.kind() == DeclarationInputKind::Package;
    assert_eq!(input.version().is_some(), is_package, "{}", input.name());
}
let packages: Vec<&str> = declaration_inputs()
    .iter()
    .filter(|input| input.kind() == DeclarationInputKind::Package)
    .map(|input| input.name())
    .collect();
assert_eq!(packages, ["@salesforce/types", "@salesforce/packaging"]);
```

| Kind | The input is |
|---|---|
| `Package` | an npm package of TypeScript declarations, with the version the generator read |
| `DeclarationDirectory` | declarations in the repository that no package has |
| `WsdlAdditions` | types, elements and enum values that Metadata API WSDL files hold and the packages lack |
| `Omissions` | what metadata documents hold and no other input declares, and corrections |
| `TextKinds` | the string fields whose text is the name of an object, the path of a field or a formula |
| `Generator` | the generator, which writes `ScratchOrgSettings` and makes a field declared `any` an `XsiValue` |

`DeclarationInputKind`, `OmissionBasis` and `Change` are `#[non_exhaustive]`.

## Ask about one field

`field_declaration` takes the wire name of the field, which begins with `@` for an XML attribute. It returns the input that declared the field and, in `revised_by`, each later change.

<!-- example: crates/sf-types/examples/declaration_sources.rs#one-field -->
```rust
use busbar_sf_types::descriptor::{Change, DeclarationInputKind, Described};
use busbar_sf_types::metadata::objects::CustomField;

let custom_field = CustomField::DESCRIPTOR;
let declared = custom_field.declared_by().expect("a generated type");
assert_eq!(declared.input().name(), "@salesforce/types");

// The package declares `length` as a number. The WSDL additions say which kind.
let length = custom_field
    .field_declaration("length")
    .expect("CustomField has the field");
assert_eq!(length.declared_by(), declared);
let [revision] = length.revised_by() else {
    panic!("one revision was expected, not {:?}", length.revised_by());
};
assert_eq!(revision.change(), Change::NumericKind);
assert_eq!(
    revision.by().input().kind(),
    DeclarationInputKind::WsdlAdditions
);

// No field, no declaration.
assert_eq!(custom_field.field_declaration("noSuchField"), None);
```

| `Change` | An input |
|---|---|
| `NumericKind` | gave a `number` its XML Schema kind: `int`, `long` or `double` |
| `List` | made one value a list |
| `Corrected` | replaced the field's type, presence and list-ness together |
| `XsiValue` | made a field declared `any` an `XsiValue` |
| `TextKind` | gave a `string` the kind of its text, which `FieldDescriptor::text_kind` states |

A field of an object name or a field path refuses text of another form, so a document that holds other text is not read. That refusal comes from this project, not from the package.

## Ask about an enum value

<!-- example: crates/sf-types/examples/declaration_sources.rs#one-value -->
```rust
use busbar_sf_types::descriptor::{catalog, DeclarationInputKind};

let overrides = catalog()
    .types_named("ActionOverrideType")
    .next()
    .expect("an enum of the default feature");
let kind_of = |value| {
    let source = overrides.value_declared_by(value)?;
    Some(source.input().kind())
};
// A package declares `Flexipage`; only the omissions file declares `lightningcomponent`.
assert_eq!(kind_of("Flexipage"), Some(DeclarationInputKind::Package));
assert_eq!(
    kind_of("lightningcomponent"),
    Some(DeclarationInputKind::Omissions)
);
assert_eq!(kind_of("noSuchValue"), None);
```

## List what a package did not declare

This function returns a line for each field of a type that is not as a package declared it. For an omission it names what the entry rests on: a URL, or a document retrieved from an org.

<!-- example: crates/sf-types/examples/declaration_sources.rs#departures -->
```rust
/// Names an input, with the version of a package or what an entry of the omissions rests on.
fn cite(source: busbar_sf_types::descriptor::DeclarationSource) -> String {
    use busbar_sf_types::descriptor::OmissionBasis;

    let input = source.input();
    let mut cited = input.name().to_owned();
    if let Some(version) = input.version() {
        cited = format!("{cited} {version}");
    }
    match source.omission_basis() {
        Some(OmissionBasis::EvidenceUrl(url) | OmissionBasis::ReferenceUrl(url)) => {
            format!("{cited} ({url})")
        }
        Some(OmissionBasis::Retrieve) => format!("{cited} (a retrieved document)"),
        // `OmissionBasis` is `#[non_exhaustive]`.
        _ => cited,
    }
}

/// Returns a line for each field of `descriptor` that another input than a package declared,
/// or that an input revised.
fn departures(descriptor: &busbar_sf_types::descriptor::TypeDescriptor) -> Vec<String> {
    use busbar_sf_types::descriptor::DeclarationInputKind;

    let mut lines = Vec::new();
    for field in descriptor.fields() {
        let name = field.wire_name();
        let Some(declaration) = descriptor.field_declaration(name) else {
            continue;
        };
        let mut history = Vec::new();
        if declaration.declared_by().input().kind() != DeclarationInputKind::Package {
            history.push(format!("declared by {}", cite(declaration.declared_by())));
        }
        for revision in declaration.revised_by() {
            let by = cite(revision.by());
            history.push(format!("{:?} by {by}", revision.change()));
        }
        if !history.is_empty() {
            lines.push(format!("{name}: {}", history.join("; ")));
        }
    }
    lines
}
```

The whole program is [`examples/declaration_sources.rs`](https://github.com/composable-delivery/busbar-sf-types/blob/main/crates/sf-types/examples/declaration_sources.rs).

## What it does not tell you

- Which API versions have a field. That is [`api-versions`](./check-as-an-api-version.md).
- What a field was before a revision, or how a type changed between releases.
- Anything about a descriptor you built yourself. Only the descriptor of a generated type that is compiled in has a declaration.
- The text of an input. The crate holds names, package versions and the URLs that omissions state.
