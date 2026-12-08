//! The page of Salesforce's documentation for each metadata type.
//!
//! The TypeScript declarations carry no documentation, so a generated type links to the page
//! of the Metadata API Developer Guide that documents it. The generation reads the pages from
//! a committed file, so it needs no network and gives the same crate until the file changes:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. download the guide | `curl`, as [`DocumentationPagesCommand`] shows | the guide's JSON, with its table of contents |
//! | 2. read the table of contents and write the file | [`DocumentationPagesCommand`] | the JSON of [`DocumentationPages`] |
//! | 3. generate | [`DeclarationSources::with_documentation_pages`](crate::declarations::DeclarationSources::with_documentation_pages) | a doc comment with the link on each type that has a page |
//!
//! The file holds the guide's title, the API version it describes and the file name of each
//! page: no text of the documentation.

mod command;
mod pages;

pub use command::{
    DocumentationPagesCommand, DocumentationPagesCommandError, DocumentationPagesSummary,
    UsageProblem,
};
pub use pages::{DocumentationPages, DocumentationPagesError};
