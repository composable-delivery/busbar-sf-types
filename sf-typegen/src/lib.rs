//! Generation of the `busbar-sf-types` crate from Salesforce's TypeScript declarations.
//!
//! [`declarations`] reads the declarations and writes the crate; [`categories`] places each
//! type in a module; [`graph`] and [`categorization`] analyse the type graph. [`sobjects`]
//! generates typed records of the objects [`SOBJECTS`] lists from their describe, and
//! [`metadata_objects`] the table of what `describeMetadata` says about each metadata type.

pub mod categories;
pub mod categorization;
pub mod declarations;
pub mod error;
pub mod graph;
pub mod metadata_objects;
pub mod sobjects;

pub use categories::{
    find_category, ListedSObject, TypeCategory, ABSTRACT_METADATA_BASES, CATEGORIES, INDEX_TYPES,
    SOBJECTS,
};
pub use error::{Result, WsdlError};
