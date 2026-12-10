//! The file of what Metadata API WSDL files declare and the TypeScript declarations lack.
//!
//! `@salesforce/types` is incomplete: an org's WSDL declares types, elements and enumeration
//! values the package does not, and it tells `xsd:int`, `xsd:long` and `xsd:double` apart where
//! the package says `number`. The flow:
//!
//! | Step | Item | Result |
//! |---|---|---|
//! | 1. read the declarations | [`DeclaredSchema`](crate::declarations::DeclaredSchema) | the structs, fields and enums the generator writes |
//! | 2. read each WSDL | [`Wsdl`] | its named complex types, its enumerations, its API version |
//! | 3. unite the WSDL files | [`WsdlUnion`] | one set of declarations, each type's elements and each enumeration's values merged across files; an element declared differently is listed |
//! | 4. compare | [`Comparison`] | the [`SchemaAdditions`] and the [`Disagreement`]s |
//! | 5. write | [`SchemaAdditionsCommand`] | the JSON of [`SchemaAdditions`] |
//!
//! The file holds only names, types and kinds, and the API version and label of each source:
//! no WSDL text, host name or org id. The output is deterministic: the same inputs give the
//! same bytes. Reading the file is strict: it carries a `format` version, and a key that is not
//! a field of the file is refused.
//!
//! What no WSDL file and no declaration holds, and real documents do, is declared by hand in
//! [`Omissions`], each entry with its evidence.

mod additions;
mod command;
mod comparison;
mod omissions;
mod wsdl;

pub use additions::{
    AddedType, AdditionsReadError, Element, NumericKind, SchemaAdditions, Source, XSD_SCALARS,
};
pub use command::{
    SchemaAdditionsCommand, SchemaAdditionsError, SchemaAdditionsSummary, UsageProblem,
};
pub use comparison::{Comparison, Disagreement};
pub use omissions::{
    Omissions, OmissionsReadError, OmittedAttribute, OmittedCorrection, OmittedDeclaredAttribute,
    OmittedElement, OmittedEnum, OmittedEnumValue, OmittedSettingsMember, OmittedType,
    RETRIEVE_EVIDENCE, XSI_VALUE_TYPE,
};
pub use wsdl::{Redeclared, Wsdl, WsdlReadError, WsdlType, WsdlUnion};
