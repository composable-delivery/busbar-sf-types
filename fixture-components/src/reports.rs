//! The report folder `Built_Reports` and the reports `Built_Summary` and `Built_Joined`.

use busbar_sf_types::common::{FolderAccessTypes, ReportSummaryType, SortOrder};
use busbar_sf_types::metadata::reports::{
    Report, ReportBlockInfo, ReportColumn, ReportFolder, ReportFormat, ReportGrouping,
    ReportTimeFrameFilter, UserDateGranularity, UserDateInterval,
};
use busbar_sf_types::xsi_value::XsiValue;

use const_format::concatcp;

/// The member name of the folder.
pub const FOLDER_MEMBER: &str = "Built_Reports";

/// The member name of the summary report, which is in the folder.
pub const SUMMARY_MEMBER: &str = concatcp!(FOLDER_MEMBER, "/Built_Summary");

/// The member name of the joined report, which is in the folder.
pub const JOINED_MEMBER: &str = concatcp!(FOLDER_MEMBER, "/Built_Joined");

/// The report type of the accounts report.
const ACCOUNT_REPORT_TYPE: &str = "AccountList";

/// The report type of the opportunities report and block.
const OPPORTUNITY_REPORT_TYPE: &str = "Opportunity";

/// The report type of the cases block.
const CASE_REPORT_TYPE: &str = "CaseList";

/// The scope that includes every record of the organization.
const ORGANIZATION_SCOPE: &str = "organization";

/// The join table of the blocks and of the joined report, which joins on the account.
const ACCOUNT_JOIN_TABLE: &str = "a";

/// Returns a column of the field `field` with no totals.
fn column(field: &str) -> ReportColumn {
    ReportColumn {
        field: field.to_owned(),
        ..ReportColumn::default()
    }
}

/// Returns the filter on the date column `date_column` for a custom interval.
fn custom_interval(date_column: &str) -> ReportTimeFrameFilter {
    ReportTimeFrameFilter {
        date_column: date_column.to_owned(),
        interval: UserDateInterval::INTERVALCUSTOM,
        ..ReportTimeFrameFilter::default()
    }
}

/// Returns `Built_Reports`: a public report folder.
#[must_use]
pub fn built_report_folder() -> ReportFolder {
    ReportFolder {
        access_type: Some(FolderAccessTypes::Public),
        name: "Built Reports".to_owned(),
        ..ReportFolder::default()
    }
}

/// Returns `Built_Summary`: a summary of accounts grouped by type, with the totals of the
/// employee count.
#[must_use]
pub fn built_summary_report() -> Report {
    Report {
        columns: vec![
            column("ACCOUNT.NAME"),
            ReportColumn {
                aggregate_types: vec![
                    ReportSummaryType::Sum,
                    ReportSummaryType::Average,
                    ReportSummaryType::Maximum,
                    ReportSummaryType::Minimum,
                ],
                ..column("EMPLOYEES")
            },
        ],
        format: ReportFormat::Summary,
        groupings_down: vec![ReportGrouping {
            date_granularity: Some(UserDateGranularity::Day),
            field: "TYPE".to_owned(),
            sort_order: SortOrder::Asc,
            ..ReportGrouping::default()
        }],
        name: "Built Summary".to_owned(),
        report_type: ACCOUNT_REPORT_TYPE.to_owned(),
        scope: Some(ORGANIZATION_SCOPE.to_owned()),
        show_details: Some(true),
        time_frame_filter: Some(custom_interval("CREATED_DATE")),
        ..Report::default()
    }
}

/// Returns one block of the joined report.
fn block(
    name: &str,
    block_id: &str,
    join_table: &str,
    report_type: &str,
    fields: &[&str],
    date_column: &str,
) -> Report {
    Report {
        block_info: Some(ReportBlockInfo {
            block_id: XsiValue::new().with_text(block_id),
            join_table: join_table.to_owned(),
            ..ReportBlockInfo::default()
        }),
        columns: fields.iter().map(|field| column(field)).collect(),
        format: ReportFormat::Summary,
        name: name.to_owned(),
        report_type: report_type.to_owned(),
        scope: Some(ORGANIZATION_SCOPE.to_owned()),
        show_details: Some(true),
        time_frame_filter: Some(custom_interval(date_column)),
        ..Report::default()
    }
}

/// Returns `Built_Joined`: a joined report of an opportunities block and a cases block, joined
/// on the account.
#[must_use]
pub fn built_joined_report() -> Report {
    Report {
        block: vec![
            block(
                "Opportunities block",
                "B1",
                ACCOUNT_JOIN_TABLE,
                OPPORTUNITY_REPORT_TYPE,
                &["OPPORTUNITY_NAME", "AMOUNT"],
                "CLOSE_DATE",
            ),
            block(
                "Cases block",
                "B2",
                ACCOUNT_JOIN_TABLE,
                CASE_REPORT_TYPE,
                &["SUBJECT", "STATUS"],
                "CREATED_DATEONLY",
            ),
        ],
        block_info: Some(ReportBlockInfo {
            block_id: XsiValue::new().with_xsi_nil("true"),
            join_table: ACCOUNT_JOIN_TABLE.to_owned(),
            ..ReportBlockInfo::default()
        }),
        format: ReportFormat::MultiBlock,
        name: "Built Joined".to_owned(),
        report_type: OPPORTUNITY_REPORT_TYPE.to_owned(),
        ..Report::default()
    }
}
