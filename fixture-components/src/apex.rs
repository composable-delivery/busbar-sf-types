//! The test suite `Built_Suite` and the trigger `Built_Record_Inactive`.

use busbar_sf_types::metadata::apex::{ApexCodeUnitStatus, ApexTestSuite, ApexTrigger};

use crate::error::Error;
use crate::objects::RECORD_OBJECT_MEMBER;
use crate::version::api_version;

/// The member name of the test suite.
pub const SUITE_MEMBER: &str = "Built_Suite";

/// The member name of the trigger.
pub const TRIGGER_MEMBER: &str = "Built_Record_Inactive";

/// The test classes the suite names.
const TEST_CLASSES: [&str; 3] = [
    "ACCT_AccountMerge_TEST",
    "ACCT_CascadeDeleteLookups_TEST",
    "ACCT_HHAccounts_TEST",
];

/// Returns the body of the trigger, which is Apex source ending in a newline.
#[must_use]
pub fn built_trigger_body() -> String {
    format!("trigger {TRIGGER_MEMBER} on {RECORD_OBJECT_MEMBER} (before insert) {{}}\n")
}

/// Returns `Built_Suite`, which names the three test classes.
///
/// The directory deploys only to an org that already holds these Apex test classes, as the
/// org of the `sf-metadata-fixtures` repository does.
#[must_use]
pub fn built_suite() -> ApexTestSuite {
    ApexTestSuite {
        test_class_name: TEST_CLASSES.iter().map(|name| (*name).to_owned()).collect(),
        ..ApexTestSuite::default()
    }
}

/// Returns the document of `Built_Record_Inactive`: an inactive trigger at the API version of
/// [`API_VERSION`](busbar_sf_types::API_VERSION).
///
/// # Errors
///
/// Returns [`Error::ApiVersion`] when the constant is not a decimal number.
pub fn built_trigger() -> Result<ApexTrigger, Error> {
    Ok(ApexTrigger {
        api_version: api_version()?,
        status: ApexCodeUnitStatus::Inactive,
        ..ApexTrigger::default()
    })
}
