//! Generation of the table of described metadata objects from a `describeMetadata` result.
//!
//! The input is one SOAP `describeMetadataResponse` as the Metadata API returns it, committed
//! as `sf-typegen/describe/metadata/describe-metadata.xml` beside `api-version.txt`. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. parse | [`MetadataDescribe::parse`] | the `metadataObjects` entries, sorted by `xmlName` with sorted `childXmlNames` |
//! | 2. render | [`MetadataDescribe::to_rust`] | the text of one Rust file holding the static table |
//! | 3. write | [`MetadataObjectsCommand`] | `crates/sf-types/src/described_objects/table.rs` |
//!
//! The output is deterministic: running the generator twice gives identical bytes. The table
//! is one line per entry and `#[rustfmt::skip]`, so `cargo fmt` leaves it as written.
//!
//! This module does not depend on `busbar-sf-types`, so a generated crate that does not
//! compile never stops the generator from building. [`MetadataObject`] mirrors the fields of
//! `busbar_sf_types::described_objects::DescribedObject`.

mod command;
mod describe;
mod render;

pub use command::{MetadataObjectsCommand, MetadataObjectsCommandError};
pub use describe::{MetadataDescribe, MetadataDescribeError, MetadataObject};
