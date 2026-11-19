//! `busbar_sf_types::sobjects`: one submodule per item of it.

mod catalog;
mod date_time;
mod descriptor_builders;
mod field_type;
#[cfg(feature = "sobject-permission-set-assignment")]
mod permission_set_assignment;
mod picklist;
mod record_fields;
mod time_of_day;
