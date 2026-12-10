//! `DeclarationSources::generate` and its [`Generation`](sf_typegen::declarations::Generation):
//! the types written and where placement puts them, their descriptors, the feature table, the
//! re-exports and the manifest.

mod additions;
mod checked_tables;
mod cross_category;
mod descriptors;
mod documentation_links;
mod dyn_component_parser;
mod enum_lists;
mod features;
pub(crate) mod generated_crate;
mod hand_written;
mod intersections;
mod kinds;
mod list_semantics;
mod manifest;
mod names;
mod omissions;
mod placement;
mod re_exports;
mod references;
mod registry_documents;
mod required_enums;
mod requirement_categories;
mod settings_types;
mod stability;
mod text_kinds;
mod uncategorized;
mod writes;
mod xsi_values;
