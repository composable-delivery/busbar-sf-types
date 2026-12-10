//! The file of the scratch-org features and settings each Metadata API type needs.
//!
//! Salesforce's Metadata Coverage Report lists, for every metadata type, a sample scratch org
//! definition per org edition. The definition names the `features` and the `settings` an org
//! needs to hold the type.
//!
//! The input is one page per API version, at
//! `https://developer.salesforce.com/docs/success/metadata-coverage-report/references/metadata-types/v<version>/metadata-types.html`
//! (for example `v67.0`). The site does not serve the page to a program, so the page is saved
//! from a browser as HTML. A saved page with no metadata type heading, or on which no type has
//! a sample definition, is refused. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. read a page | [`Page::read`] | the requirement of each type with a sample definition, and the types without one |
//! | 2. unite the pages | [`TypeRequirements::union`] | one [`TypeRequirement`] per type, merged across pages |
//! | 3. write | [`TypeRequirementsCommand`] | the JSON of [`TypeRequirements`] |
//!
//! The file holds the API version and label of each page, each type name, the feature names and
//! the keys of the `settings` object of its sample definition, and the type names that have no
//! definition. Nothing else of a page is kept. The output is deterministic: the same pages give
//! the same bytes. Reading the file is strict: it carries a `format` version, and a key that is
//! not a field of the file is refused.
//!
//! The sample definitions list features that appear beside a type as well as features it needs.
//! [`BaselineTypes`] is the second file: the types and settings that an org with no added
//! feature supports, written by [`BaselineTypesCommand`]. A type in it needs nothing.

mod baseline;
mod baseline_command;
mod command;
mod html;
mod names;
mod page;
mod requirements;

pub use baseline::{BaselineReadError, BaselineTypes};
pub use baseline_command::{BaselineTypesCommand, BaselineTypesError, BaselineTypesSummary};
pub use command::{
    TypeRequirementsCommand, TypeRequirementsError, TypeRequirementsSummary, UsageProblem,
};
pub use names::NameListError;
pub use page::{Page, PageReadError};
pub use requirements::{Edition, RequirementsReadError, Source, TypeRequirement, TypeRequirements};
