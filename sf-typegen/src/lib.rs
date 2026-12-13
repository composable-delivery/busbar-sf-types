//! Generation of the `busbar-sf-types` crate from Salesforce's TypeScript declarations.
//!
//! [`declarations`] reads the declarations and writes the crate; [`categories`] places each
//! type in a module by name and [`categorizer`] by the scratch org features it needs; [`graph`] and [`categorization`] analyse the type graph. [`sobjects`]
//! generates typed records of the objects [`SOBJECTS`] lists from their describe, and
//! [`registry`] the table of metadata types from Salesforce's registry file.
//! [`schema_additions`] lists what Metadata API WSDL files hold that the declarations lack.
//! [`type_requirements`] lists the scratch-org features and settings each metadata type needs.
//! [`api_versions`] lists the API versions each type, field and enum value is declared in.
//! [`documentation_pages`] lists the page of Salesforce's documentation for each metadata type.

pub mod api_versions;
pub mod categories;
pub mod categorization;
pub mod categorizer;
pub mod declarations;
pub mod documentation_pages;
pub mod error;
pub mod graph;
pub mod registry;
pub mod schema_additions;
pub mod sobjects;
pub mod type_requirements;

pub use categories::{
    find_category, ListedSObject, TypeCategory, ABSTRACT_METADATA_BASES, CATEGORIES, INDEX_TYPES,
    SOBJECTS,
};
pub use error::{Result, WsdlError};
