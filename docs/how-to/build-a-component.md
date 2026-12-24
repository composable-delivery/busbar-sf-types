---
title: Build a component in Rust
description: Build a metadata component with new and with_ setters under the builders feature, and write it as a metadata document.
---

# Build a component in Rust

With the `builders` feature, a generated struct has a `new` that takes its required fields and a chained `with_<field>` setter for each field. This page builds a report and writes it as a document.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["builders", "reports", "objects"] }
```

## Build and write a component

```rust
use busbar_sf_types::common::ReportSummaryType;
use busbar_sf_types::metadata::reports::{Report, ReportColumn, ReportFormat};
use busbar_sf_types::traits::XmlSerializable;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = Report::new(ReportFormat::Summary, "Accounts", "AccountList").with_columns([
        ReportColumn::new("ACCOUNT.NAME"),
        ReportColumn::new("EMPLOYEES")
            .with_aggregate_types([ReportSummaryType::Sum, ReportSummaryType::Average]),
    ]);

    let xml = report.to_metadata_xml()?;
    assert_eq!(Report::from_metadata_xml(&xml)?, report);
    Ok(())
}
```

## What `new` takes

`new` takes the required fields, those that are neither an `Option` nor a `Vec`, in the order the struct declares them. `Report::new` takes `format`, `name` and `report_type`. A field that is a string is passed as `impl Into<String>`, so `&str` and `String` both work. A boxed field takes the unboxed type.

A required `bool` is not an argument. It starts `false` and its setter sets it: `WorkflowAlert::new("Built alert").with_protected(true)`.

A struct with more than seven such arguments has no `new`. `packaging::packages::Package2Version`, behind the `packaging` feature, is one: build it as a struct literal that ends in `..Package2Version::default()`, or call its setters on `Package2Version::default()`.

## Setters of lists and maps add

A setter of a list or a map takes an iterator and adds its items to what the field holds, so two calls give the items of both:

```rust
use busbar_sf_types::metadata::objects::{CustomField, CustomObject};

fn main() {
    let field = |name: &str| CustomField::new().with_full_name(name);
    let object = CustomObject::new()
        .with_fields([field("A__c")])
        .with_fields([field("B__c"), field("C__c")]);
    assert_eq!(object.fields.len(), 3);
}
```

## Set a value only sometimes

The fields are public. To set one only when a condition holds, assign it:

```rust
use busbar_sf_types::metadata::reports::{Report, ReportFormat};

fn report(description: Option<&str>) -> Report {
    let mut report = Report::new(ReportFormat::Summary, "Accounts", "AccountList");
    if let Some(text) = description {
        report.description = Some(text.to_owned());
    }
    report
}

fn main() {
    assert_eq!(report(None).description, None);
    assert_eq!(report(Some("Open accounts")).description.as_deref(), Some("Open accounts"));
}
```

[Cargo features](../reference/features.md) lists `builders` with the other features and states which structs it covers.
