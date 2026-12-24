//! Specification of the generator, mirroring `sf_typegen::declarations` and
//! `sf_typegen::sobjects`.
//!
//! `declarations` runs [`sf_typegen::declarations::DeclarationSources::generate`] on the small
//! TypeScript fixtures under `tests/fixtures/<case>/`; `sobjects` runs the filter and the
//! generation of records on synthetic describes, and on the real ones when they are present;
//! `committed_crate` and `committed_sobjects` measure the committed generated crate;
//! `committed_omissions` reads the committed omissions file; `committed_list_semantics` reads
//! the sets the committed registry and its preset state;
//! `generated` is the harness they share; `schema_additions` compares small WSDL fixtures with
//! a small declarations fixture; `type_requirements` reads small coverage-report pages and the
//! committed requirements file.

mod baseline_types;
mod committed_crate;
mod committed_list_semantics;
mod committed_omissions;
mod committed_sobjects;
mod declaration_table;
mod declarations;
mod documentation_pages;
mod documentation_table;
mod error_chains;
mod generated;
mod requirement_table;
mod schema_additions;
mod settings_table;
mod sobjects;
mod type_requirements;
