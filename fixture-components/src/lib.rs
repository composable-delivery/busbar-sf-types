//! Metadata API components built from the generated types of `busbar-sf-types`, and the
//! directory they are deployed from.
//!
//! The components are a fixed set that the `sf-metadata-fixtures` repository compares against
//! what an org returns after a deploy and a retrieve. Every document, `package.xml` included,
//! is written by [`XmlSerializable::to_metadata_xml`](busbar_sf_types::traits::XmlSerializable::to_metadata_xml)
//! of a typed value; the directory and file suffix of each type come from the registry of
//! `busbar-sf-types`, and the API version is
//! [`API_VERSION`](busbar_sf_types::API_VERSION) of that crate.
//!
//! The directory deploys only to an org that already holds the Apex test classes the test
//! suite names, the Aura component `RD2_EntryForm` that the action override of the custom
//! object uses, and the email template the workflow alerts send, as the org of the
//! `sf-metadata-fixtures` repository does.
//!
//! | Module | Builds |
//! |---|---|
//! | [`objects`] | the custom object `Built_Record__c` and the custom metadata type `Built_Value__mdt` |
//! | [`custom_metadata`] | the records `Built_Value.Filled` and `Built_Value.Empty` |
//! | [`workflow`] | the workflow of `Built_Record__c` |
//! | [`apex`] | the test suite `Built_Suite` and the trigger `Built_Record_Inactive` |
//! | [`reports`] | the report folder `Built_Reports` and two reports in it |
//! | [`connected_app`] | the connected app `Built_App` |
//! | [`manifest`] | the `package.xml` that names them |
//!
//! Each of those modules has a `built_*` function for each typed value and a `*_MEMBER`
//! constant for the member name of each component. The one list that pairs a member name with
//! its value is in [`catalog`], whose [`component_files`] returns every file of the directory;
//! [`write_directory`] writes them.

pub mod apex;
pub mod catalog;
pub mod component_file;
pub mod connected_app;
pub mod custom_metadata;
pub mod directory;
pub mod error;
mod fixture;
pub mod manifest;
pub mod objects;
mod placement;
pub mod reports;
pub mod version;
pub mod workflow;

pub use catalog::{component_files, components};
pub use component_file::{Component, ComponentFile};
pub use directory::write_directory;
pub use error::Error;
pub use version::api_version;
