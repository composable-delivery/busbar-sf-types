//! Every settings type the crate generates, listed whatever Cargo features are enabled.

mod settings_listing;
mod table;

pub use settings_listing::{settings_type, settings_types, SettingsListing};
pub(crate) use table::settings_statics;
