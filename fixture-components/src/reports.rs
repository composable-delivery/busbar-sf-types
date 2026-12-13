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

/// Returns the filter on the date column `date_column` for a custom interval.
fn custom_interval(date_column: &str) -> ReportTimeFrameFilter {
    ReportTimeFrameFilter::new(date_column, UserDateInterval::INTERVALCUSTOM)
}

/// Returns `Built_Reports`: a public report folder.
#[must_use]
pub fn built_report_folder() -> ReportFolder {
    ReportFolder::new("Built Reports").with_access_type(FolderAccessTypes::Public)
}

/// Returns `Built_Summary`: a summary of accounts grouped by type, with the totals of the
/// employee count.
#[must_use]
pub fn built_summary_report() -> Report {
    Report::new(ReportFormat::Summary, "Built Summary", ACCOUNT_REPORT_TYPE)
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
        .with_scope(ORGANIZATION_SCOPE)
        .with_show_details(true)
        .with_time_frame_filter(custom_interval("CREATED_DATE"))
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
    Report::new(ReportFormat::Summary, name, report_type)
        .with_block_info(ReportBlockInfo::new(
            XsiValue::new().with_text(block_id),
            join_table,
        ))
        .with_columns(fields.iter().copied().map(ReportColumn::new))
        .with_scope(ORGANIZATION_SCOPE)
        .with_show_details(true)
        .with_time_frame_filter(custom_interval(date_column))
}

/// Returns `Built_Joined`: a joined report of an opportunities block and a cases block, joined
/// on the account.
#[must_use]
pub fn built_joined_report() -> Report {
    Report::new(
        ReportFormat::MultiBlock,
        "Built Joined",
        OPPORTUNITY_REPORT_TYPE,
    )
    .with_block([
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
    ])
    .with_block_info(ReportBlockInfo::new(XsiValue::nil(), ACCOUNT_JOIN_TABLE))
}
