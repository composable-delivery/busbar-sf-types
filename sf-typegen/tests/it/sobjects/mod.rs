//! `sf_typegen::sobjects`: the filter, the field-type mapping, the generation of records and
//! the changes report, on synthetic describes and on the real ones when present.

mod changes;
mod command;
pub(crate) mod committed_generation;
mod dependent_crate;
mod describe_field_type;
pub(crate) mod describes;
mod filter;
mod generation;
pub(crate) mod real_inputs;
pub(crate) mod record_crate;
mod record_shapes;
mod relationships;
mod sobject_name;
mod stated_lists;
mod value_type_fields;
