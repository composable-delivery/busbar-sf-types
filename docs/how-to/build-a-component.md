---
title: Build a component in Rust
description: Build a metadata component with new and with_ setters under the builders feature, and write it as a metadata document.
---

# Build a component in Rust

With the `builders` feature, a generated struct has a `new` that takes its required fields and a chained `with_<field>` setter for each field. This page builds a report, writes it as a document and adds to a retrieved component.

```toml
[dependencies]
busbar-sf-types = { version = "0.0.2", features = ["builders", "reports", "automation", "objects"] }
```

The code is from `examples/builders.rs`, which compares what it builds with what a scratch org returned:

```text
cargo run -p busbar-sf-types --example builders --features builders,reports,automation
```

## Build a component

<!-- example: crates/sf-types/examples/builders.rs#imports -->
```rust
use busbar_sf_types::common::{ReportSummaryType, SortOrder};
use busbar_sf_types::metadata::reports::{
    Report, ReportColumn, ReportFormat, ReportGrouping, ReportParam, ReportTimeFrameFilter,
    UserDateGranularity, UserDateInterval,
};
use busbar_sf_types::traits::XmlSerializable;
```

<!-- example: crates/sf-types/examples/builders.rs#build -->
```rust
/// A summary of accounts grouped by type, with totals of the employee count.
fn summary_report() -> Report {
    Report::new(ReportFormat::Summary, "Built Summary", "AccountList")
        .with_columns([
            ReportColumn::new("ACCOUNT.NAME"),
            ReportColumn::new("EMPLOYEES").with_aggregate_types([
                ReportSummaryType::Sum,
                ReportSummaryType::Average,
                ReportSummaryType::Maximum,
                ReportSummaryType::Minimum,
            ]),
        ])
        .with_groupings_down([ReportGrouping::new("TYPE", SortOrder::Asc)
            .with_date_granularity(UserDateGranularity::Day)])
        .with_scope("organization")
        .with_show_details(true)
        .with_time_frame_filter(ReportTimeFrameFilter::new(
            "CREATED_DATE",
            UserDateInterval::INTERVALCUSTOM,
        ))
}
```

## Write it and read it back

`to_metadata_xml` writes the document, and `from_metadata_xml` reads it:

<!-- example: crates/sf-types/examples/builders.rs#round-trip -->
```rust
let report = summary_report();
let xml = report.to_metadata_xml()?;
assert_eq!(Report::from_metadata_xml(&xml)?, report);
```

## Expect more from a retrieve

A retrieved copy of a deployed component holds elements the org added, so it does not equal the value you built. For this report the org adds two `params` and two flags:

<!-- example: crates/sf-types/examples/builders.rs#org-defaults -->
```rust
// The org returns what was deployed, and elements of its own.
let as_returned = report
    .with_params([ReportParam::new("terr", "all"), ReportParam::new("co", "1")])
    .with_show_grand_total(true)
    .with_show_sub_totals(true);
assert_eq!(from_org, as_returned);
```

## Add to a retrieved component

The setters work on a value that was read from a document. This adds a rule to a `Workflow`, which needs the `automation` feature:

<!-- example: crates/sf-types/examples/builders.rs#workflow-imports -->
```rust
use busbar_sf_types::common::{
    FilterItem, FilterOperation, WorkflowActionReference, WorkflowActionType,
};
use busbar_sf_types::metadata::automation::{Workflow, WorkflowRule, WorkflowTriggerTypes};
```

<!-- example: crates/sf-types/examples/builders.rs#append -->
```rust
let rule = WorkflowRule::new(WorkflowTriggerTypes::OnCreateOrTriggeringUpdate)
    .with_full_name("Large Amount Rule")
    .with_active(true)
    .with_criteria_items([FilterItem::new(
        "Built_Record__c.Amount__c",
        FilterOperation::GreaterThan,
    )
    .with_value("1000")])
    .with_actions([WorkflowActionReference::new(
        "Built_Second_Alert",
        WorkflowActionType::Alert,
    )]);
// A setter of a list adds: the rules the workflow already holds stay.
let changed = workflow.with_rules([rule]);
```

Writing a struct does not keep the comments or element order of the document it was read from. To change a file and keep them, see [Change a document](change-a-document.md).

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

There is no `build()` step and no validation: the compiler checks the arguments of `new`, and nothing checks that the values are valid for an org. Setters cannot clear a list or set a field back to `None`; assign the field. The arguments of `new` follow the order of the struct's fields, so a new API version that adds a required field changes its signature.

[Cargo features](../reference/features.md) lists `builders` with the other features and states which structs it covers.
