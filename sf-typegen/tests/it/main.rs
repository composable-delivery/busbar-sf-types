//! Specification of the generator, mirroring `sf_typegen::declarations` and
//! `sf_typegen::sobjects`.
//!
//! `declarations` runs [`sf_typegen::declarations::DeclarationSources::generate`] on the small
//! TypeScript fixtures under `tests/fixtures/<case>/`; `sobjects` runs the filter and the
//! generation of records on synthetic describes, and on the real ones when they are present;
//! `committed_crate` and `committed_sobjects` measure the committed generated crate;
//! `generated` is the harness they share.

mod committed_crate;
mod committed_sobjects;
mod declarations;
mod generated;
mod sobjects;
