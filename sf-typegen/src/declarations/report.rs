//! [`UnresolvedField`], the report of every field generated as `serde_json::Value`, and
//! [`SharedRustName`], the report of every Rust name left out of the crate-root re-exports.

use serde::{Deserialize, Serialize};

/// A field that the generator wrote as `serde_json::Value`, and why.
///
/// Every such field is reported, once, whether the `Value` stands alone or inside an
/// `Option`, a `Vec` or a map.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnresolvedField {
    /// The TypeScript name of the type that declares the field.
    pub owner: String,
    /// The field's TypeScript name.
    pub field: String,
    /// The TypeScript type as written, with the wrappers that became `Option`, `Vec` or a map
    /// removed: `any`, `unknown`, `object`, a referenced name, or the text of the expression.
    pub type_name: String,
    /// Why the type has no Rust type.
    pub reason: UnresolvedReason,
}

/// A Rust name that two or more generated types share, so the generated `lib.rs` re-exports
/// none of them at the crate root; each stays reachable only at its module path.
///
/// Two declarations share a Rust name when two files of one module declare it (each goes to a
/// child module named for its file, `metadata::flows::flows_a::FlowShared`) or when two
/// modules each hold a type of that name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SharedRustName {
    /// The Rust name the types share, such as `FlowShared`.
    pub rust_name: String,
    /// The module path of each type of that name, such as `metadata::flows::flows_a`, in
    /// ascending order; at least two.
    pub modules: Vec<String>,
}

/// Why a field's TypeScript type has no Rust type.
///
/// What is not here has one: `string`, `boolean` and `number` are scalars; a JavaScript
/// `Date` is the generated crate's `DateOrTimestamp`; a union of string literals is an enum; `T | null` and
/// `T | undefined` are `Option<T>`; `T[]` and `Array<T>` are `Vec<T>`; `Record<string, T>`
/// and `{ [key: string]: T }` are `BTreeMap<String, T>`; and an object type written inline as
/// a field's type is a struct generated for it, named for its owner and field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum UnresolvedReason {
    /// The type names a declaration that no input declares, including a name imported from a
    /// package outside the [`DeclarationSources`](super::DeclarationSources).
    NotDeclared,
    /// The type is the TypeScript keyword `any`.
    Any,
    /// The type is the TypeScript keyword `unknown`.
    Unknown,
    /// The type is the TypeScript keyword `object`, or the empty object type `{}`.
    Object,
    /// The type is a union whose members are not all string literals, apart from `null` and
    /// `undefined`, such as `string | number` or `A | B` of two object types.
    Union,
    /// The type is a tuple, such as `[string, number]`.
    Tuple,
    /// The type is a generic other than `Array`, `ReadonlyArray`, `Readonly` and
    /// `Record<string, _>`, such as `Partial<T>` or `Pick<T, K>`.
    Generic,
    /// The type is a function or constructor type.
    Function,
    /// The type is any other type expression, such as a number literal, `keyof T`, an indexed
    /// access or a conditional type.
    OtherExpression,
}
