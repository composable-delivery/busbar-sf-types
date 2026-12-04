//! Each document round-trips through its type, and its formerly-`Value` fields have real types.
//!
//! Every `let` names the field's Rust type, so a field still typed `serde_json::Value`, or a
//! base member (`full_name`, `content`, `location_x`) still missing, does not compile.

mod apex_class;
mod custom_object;
mod flow;
mod permission_set;
mod profile;
