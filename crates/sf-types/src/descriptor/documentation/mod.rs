//! What the `documentation-links` feature adds to the descriptors: the URL of the page of
//! Salesforce's Metadata API Developer Guide that documents a metadata type.
//!
//! The crate holds the title of the guide and the URLs, and no text of the guide.
//!
//! | Fact | Reached through |
//! |---|---|
//! | the page of a generated type | [`TypeDescriptor::documentation`](super::TypeDescriptor::documentation) |
//! | the page of a type by its name | [`documentation_page`] |
//! | the title of the guide | [`documentation_guide`] |

mod page;
mod table;

pub use page::{documentation_guide, documentation_page};
pub(crate) use table::documentation_statics;
