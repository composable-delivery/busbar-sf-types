//! The file of the API versions each Metadata API type, field and enum value is declared in.
//!
//! A metadata package states an API version, and the org reads the package's documents as that
//! version. The generated crate holds one set of types, those of the latest version, and
//! records a range of versions for each type, field and enum value that an org shows absent at
//! an earlier version. The evidence is what an org answers to `describeMetadata` and
//! `describeValueType` at each version. Those replies show differences between versions and
//! are not a complete list of declarations, so what no reply shows absent has no range. The
//! flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. read the replies of each version | [`DescribedVersion`] | the types listed, the fields of each described type, the values listed for each enum |
//! | 2. distill the versions | [`ApiVersionHistory`] | the [`VersionRange`] of each type, field and value that a version shows absent |
//! | 3. write | [`ApiVersionsCommand`] | the JSON of [`ApiVersionHistory`] |
//!
//! A reply can leave out what the org does declare: the replies of the org that
//! `api-versions.json` was made from have no `describeValueType` answer for `PrivacySettings`
//! before 68.0, and its retrieves at 66.0 and 67.0 hold the settings. A retrieve is the
//! stronger evidence, so [`ApiVersionEvidence`], the hand-maintained file
//! `sf-typegen/schema/api-version-evidence.toml`, states what a retrieve holds, and
//! [`ApiVersionHistory::with_evidence`] widens the ranges to include it.
//!
//! The file holds names and versions: no reply text, host name or org id. Reading it is strict:
//! it carries a `format` version, and a key that is not a field of the file is refused.

mod api_version;
mod command;
mod described;
mod evidence;
mod history;

pub use api_version::{ApiVersion, ParseApiVersionError, VersionRange};
pub use command::{ApiVersionsCommand, ApiVersionsError, ApiVersionsSummary, UsageProblem};
pub use described::{DescribeReadError, DescribedVersion};
pub use evidence::{ApiVersionEvidence, DeclaredAt, EvidenceError};
pub use history::{ApiVersionHistory, DistillError, HistoryReadError};
