//! What the `declaration-sources` feature adds to the descriptors: the input of the generator
//! that declared a type, a field or an enum value, and each input that later revised a field.
//!
//! The generator reads npm packages of TypeScript declarations and a directory of declarations
//! in its repository, then merges into them the types, elements and enum values of two files
//! of its repository. A third file states the kind of text of some string fields. [`declaration_inputs`] lists them all as [`DeclarationInput`]s.
//!
//! | Fact | Reached through |
//! |---|---|
//! | the input that declared a type | [`TypeDescriptor::declared_by`](super::TypeDescriptor::declared_by) |
//! | the input that declared a field, and each revision of it | [`TypeDescriptor::field_declaration`](super::TypeDescriptor::field_declaration) |
//! | the input that declared an enum value | [`TypeDescriptor::value_declared_by`](super::TypeDescriptor::value_declared_by) |
//! | a package's name and version | [`DeclarationSource::input`], then [`DeclarationInput::name`] and [`DeclarationInput::version`] |
//! | what an entry of the omissions rests on | [`DeclarationSource::omission_basis`] |

mod declaration_input;
mod declaration_source;
mod field_declaration;
mod table;
mod type_declaration;

pub use declaration_input::{declaration_inputs, DeclarationInput, DeclarationInputKind};
pub use declaration_source::{DeclarationSource, OmissionBasis};
pub use field_declaration::{Change, FieldDeclaration, Revision};
pub(crate) use table::declaration_statics;
pub(crate) use type_declaration::TypeDeclaration;
