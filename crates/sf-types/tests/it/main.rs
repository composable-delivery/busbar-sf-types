//! Acceptance tests of `busbar-sf-types`, one module per module of the crate.

mod component;
mod descriptor;
mod documents;
mod json;
mod record_id;
mod round_trip;
#[cfg(feature = "schemars")]
mod schema;
mod sobjects;
mod temporal_value;
mod values;
