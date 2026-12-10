//! What the `api-versions` feature adds to the descriptors: the API versions in which an org is
//! known to declare a type, a field or a value of an enum, and the checks of a document as an
//! API version.
//!
//! The types are those of the latest API version. A type, a field or a value of an enum that
//! an org is known not to declare at one of the earlier
//! [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) has a [`VersionRange`], which a
//! [`TypeDescriptor`](super::TypeDescriptor) finds by its Salesforce name in one generated
//! table; the history of every other is not known. [`undeclared_elements_at`] and
//! [`undeclared_values_at`] check a document as the [`ApiVersion`] its package states.

mod api_version;
mod member_versions;
mod type_versions;
mod version_range;

pub(crate) use api_version::check_supported;
pub use api_version::{ApiVersion, ParseApiVersionError, UnsupportedApiVersionError};
pub use member_versions::MemberVersions;
pub(crate) use member_versions::{find, version_table};
pub use version_range::VersionRange;

#[cfg(feature = "dyn-component")]
pub(crate) use super::undeclared::at::undeclared_at;
pub use super::undeclared::at::{undeclared_elements_at, undeclared_values_at};
