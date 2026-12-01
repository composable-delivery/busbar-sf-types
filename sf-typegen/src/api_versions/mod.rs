//! The file of the API versions each Metadata API type, field and enum value is declared in.
//!
//! A metadata package states an API version, and the org reads the package's documents as that
//! version. The generated crate holds one set of types, those of the latest version, and
//! records for each type, field and enum value the range of versions that declare it. The
//! ranges come from what an org answers to `describeMetadata` and `describeValueType` at each
//! version. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. read the replies of each version | [`DescribedVersion`] | the types that exist, the fields of each described type, the values of each enum |
//! | 2. distill the versions | [`ApiVersionHistory`] | the [`VersionRange`] of each type, field and value that is not declared in every version |
//! | 3. write | [`ApiVersionsCommand`] | the JSON of [`ApiVersionHistory`] |
//!
//! The file holds names and versions: no reply text, host name or org id. Reading it is strict:
//! it carries a `format` version, and a key that is not a field of the file is refused.

mod api_version;
mod command;
mod described;
mod history;

pub use api_version::{ApiVersion, ParseApiVersionError, VersionRange};
pub use command::{ApiVersionsCommand, ApiVersionsError, ApiVersionsSummary, UsageProblem};
pub use described::{DescribeReadError, DescribedVersion};
pub use history::{ApiVersionHistory, DistillError, HistoryReadError};
