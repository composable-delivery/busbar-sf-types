//! [`UnresolvedField`], the report of every field generated as `serde_json::Value`, and
//! [`SharedRustName`], the report of every Rust name left out of the crate-root re-exports,
//! and [`DocumentType`] and [`UnparsedChild`], the report of the registry's child types.

use super::TypePath;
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

/// A generated type that parses a document under the name of a registry child type, and the
/// child type it was made a document type for.
///
/// See [`DeclarationSources::with_registry`](super::DeclarationSources::with_registry).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DocumentType {
    /// The child type's name, which is the root element of the document and the name that
    /// `parse_component` takes.
    pub name: String,
    /// The name of the registry type that has the child type.
    pub parent: String,
    /// The generated type the document is parsed into.
    pub rust_type: TypePath,
}

/// A registry child type that no generated type was made a document type for, and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnparsedChild {
    /// The child type's name.
    pub name: String,
    /// The name of the registry type that has the child type.
    pub parent: String,
    /// Why no type parses it.
    pub reason: UnparsedReason,
}

/// Why a registry child type has no generated type to parse its documents.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum UnparsedReason {
    /// No metadata component or settings type has the parent's name.
    ParentHasNoType,
    /// Two or more metadata component or settings types have the parent's name.
    ParentHasSeveralTypes,
    /// The parent's generated type has no field whose wire name is the element.
    NoFieldForElement {
        /// The child's `xmlElementName`, or else its `directoryName`.
        element: String,
    },
    /// The field of that name holds a scalar or `serde_json::Value`, not a generated type.
    FieldIsNotAType {
        /// The element.
        element: String,
    },
    /// The field holds a generated enum.
    TypeIsAnEnum,
    /// The generated type is already parsed under another name.
    TypeHasAnotherName {
        /// The name it is parsed under.
        name: String,
    },
    /// Two or more children of the registry reach the generated type, so it would be parsed
    /// under more than one name.
    TypeNamedTwice {
        /// The names of all the children that reach the type.
        names: Vec<String>,
    },
    /// Another generated type is already parsed under the child's name.
    NameTaken,
    /// Another child of the registry that reaches a different generated type has the same name,
    /// and a document's root element name identifies one generated type, so neither type is
    /// parsed under it.
    NameTakenByAnotherDocument,
    /// The child's parent is itself a child that is left out, so there is no generated type of
    /// the parent whose field could hold the child.
    ParentLeftOut {
        /// The name of the parent, which is also listed as left out.
        parent: String,
    },
}

/// A component whose requirement category was not kept, because it would make two Cargo
/// features depend on each other.
///
/// A component outside the feature holds the component, or the component extends or holds a
/// type of that other feature, so the two features would enable each other and the generator
/// would have to merge them. The component is categorized by its name instead.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CycleExclusion {
    /// The Salesforce name of the component.
    pub component: String,
    /// The Cargo feature of the requirement category the component would have.
    pub feature: String,
    /// The Cargo feature that would depend on `feature` while `feature` depends on it.
    pub other_feature: String,
}

/// What the generator did with the scratch org requirements of the components.
///
/// See [`DeclarationSources::with_requirements`](super::DeclarationSources::with_requirements).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementsReport {
    /// Whether requirements were given.
    pub requirements_given: bool,
    /// Whether a baseline was given. Requirements without a baseline assign no component to a
    /// requirement category.
    pub baseline_given: bool,
    /// The number of components that are in a requirement category.
    pub gated_components: usize,
    /// The components that name a feature to assign and that the baseline lists, so their names
    /// alone categorize them, in ascending order.
    pub baseline_listed: Vec<String>,
    /// The components whose requirement category was not kept, in ascending order of name.
    pub cycle_exclusions: Vec<CycleExclusion>,
    /// Every requirement category that is a category of
    /// [`CATEGORIES`](crate::categories::CATEGORIES), ordered by scratch org feature.
    pub merges: Vec<crate::categorizer::CategoryMerge>,
}
