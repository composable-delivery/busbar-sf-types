//! Build components in code with the generated `new` and `with_<field>` setters, write them as
//! metadata documents, and read them back. The report and the workflow built here are compared
//! with what a scratch org returned for them.
//!
//! ```text
//! cargo run -p busbar-sf-types --example builders --features builders,reports,automation
//! ```
//!
//! It reads two documents of `tests/fixtures`, a git submodule that is not part of the published
//! crate: run it in a clone after `git submodule update --init`.
//!
//! Limits that matter here:
//! - There is no `build()` and no validation: the compiler checks only the arguments of `new`.
//! - A setter of a list adds to it; to replace or clear a field, assign the public field.
//! - Some structs have no `new`, among them those with more than seven required fields.
//! - An org adds elements to what was deployed, so a retrieved document holds more than the
//!   value that was built.

// region: imports
use busbar_sf_types::common::{ReportSummaryType, SortOrder};
use busbar_sf_types::metadata::reports::{
    Report, ReportColumn, ReportFormat, ReportGrouping, ReportParam, ReportTimeFrameFilter,
    UserDateGranularity, UserDateInterval,
};
use busbar_sf_types::traits::XmlSerializable;
// endregion
// region: workflow-imports
use busbar_sf_types::common::{
    FilterItem, FilterOperation, WorkflowActionReference, WorkflowActionType,
};
use busbar_sf_types::metadata::automation::{Workflow, WorkflowRule, WorkflowTriggerTypes};
// endregion
use std::error::Error;
use std::path::PathBuf;

/// The text of a document of the fixtures' 68.0 retrieve.
fn retrieved(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/retrieved/68.0")
            .join(path),
    )
}

// region: build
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
// endregion

fn main() -> Result<(), Box<dyn Error>> {
    // region: round-trip
    let report = summary_report();
    let xml = report.to_metadata_xml()?;
    assert_eq!(Report::from_metadata_xml(&xml)?, report);
    // endregion
    println!("built a report, wrote {} bytes and read it back", xml.len());

    let from_org =
        Report::from_metadata_xml(&retrieved("reports/Built_Reports/Built_Summary.report")?)?;
    assert_ne!(from_org, report);
    // region: org-defaults
    // The org returns what was deployed, and elements of its own.
    let as_returned = report
        .with_params([ReportParam::new("terr", "all"), ReportParam::new("co", "1")])
        .with_show_grand_total(true)
        .with_show_sub_totals(true);
    assert_eq!(from_org, as_returned);
    // endregion
    println!("the org's copy is the built report with params and two totals flags added");

    change_a_retrieved_workflow()?;
    Ok(())
}

/// Reads a retrieved workflow, adds a rule with the setters and writes it.
fn change_a_retrieved_workflow() -> Result<(), Box<dyn Error>> {
    let text = retrieved("workflows/Built_Record__c.workflow")?;
    let workflow = Workflow::from_metadata_xml(&text)?;
    let rules = workflow.rules.len();

    // region: append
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
    // endregion
    assert_eq!(changed.rules.len(), rules + 1);
    assert_eq!(
        Workflow::from_metadata_xml(&changed.to_metadata_xml()?)?,
        changed
    );
    println!(
        "added a rule to a retrieved workflow: {rules} rules, now {}",
        changed.rules.len()
    );
    Ok(())
}
