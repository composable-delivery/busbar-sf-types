//! What the `scratch-org-requirements` feature adds to the descriptors: the scratch org
//! features and settings that Salesforce's Metadata Coverage Report names for a Metadata API
//! component, and the types an org with no added feature supports.
//!
//! A [`TypeDescriptor`](super::TypeDescriptor) of a component finds its
//! [`ScratchOrgRequirement`] by its Salesforce name in one generated table; any other type has
//! [`NotAComponent`](ScratchOrgRequirement::NotAComponent), and [`ScratchOrgRequirements`] unites the
//! requirements of a set of types. [`requirement_sources`] and [`baseline_sources`] state where
//! the table's data comes from.

mod requirement_source;
mod sample_definition;
mod scratch_org_requirement;
mod scratch_org_requirements;
mod table;
mod type_requirement;

pub use requirement_source::{baseline_sources, requirement_sources, RequirementSource};
pub use sample_definition::SampleDefinition;
pub use scratch_org_requirement::ScratchOrgRequirement;
pub use scratch_org_requirements::ScratchOrgRequirements;
pub(crate) use table::requirement_statics;
