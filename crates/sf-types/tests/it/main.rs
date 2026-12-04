//! Acceptance tests of `busbar-sf-types`, one module per module of the crate.

mod component;
mod date_or_timestamp;
mod descriptor;
mod documents;
mod json;
mod record_id;
mod round_trip;
#[cfg(feature = "schemars")]
mod schema;
mod sobjects;
mod values;
