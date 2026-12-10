//! The facts the generator writes into the generated crate as static descriptors, held as
//! owned values.
//!
//! Each type here is the owned form of the item of the same name in the generated crate's
//! `descriptor` module, and serializes to the same JSON, so a [`Generation`](super::Generation)
//! and the generated crate's catalog can be compared directly.

use serde::{Deserialize, Serialize};
use std::fmt;

/// The facts about one generated type: its names, kind, module, feature, bases and fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TypeDescriptor {
    /// The Rust type's name, such as `ApexTrigger`.
    pub rust_name: String,
    /// The TypeScript declaration's name, which is Salesforce's name for the type; `None` for
    /// a struct generated from an inline object type, which Salesforce does not name.
    pub salesforce_name: Option<String>,
    /// What kind of Salesforce type this is.
    pub kind: TypeKind,
    /// The path, inside the generated crate, of the module that defines the type, such as
    /// `metadata::apex`, chosen by use; it changes when a component of another category
    /// starts to use the type, so the Salesforce name, not the module, identifies a type.
    pub module: String,
    /// The Cargo feature the type's module is gated on, after merging features that refer to
    /// each other in a cycle.
    pub feature: String,
    /// The types this type directly extends, in the order its declaration names them.
    pub bases: Vec<TypePath>,
    /// Every field of the struct, in declaration order, the bases' fields first; empty for an
    /// enum.
    pub fields: Vec<FieldDescriptor>,
    /// The name of the registry type whose entry describes the document of this type, with
    /// its directory and its file suffix: `Settings` for a [`Settings`](TypeKind::Settings)
    /// type, the type's own Salesforce name for a
    /// [`MetadataComponent`](TypeKind::MetadataComponent) the registry lists, and the child
    /// type's name for a document type. `None` for every other type, and for every type when
    /// the sources have no registry. A manifest names the parent of a child type that the
    /// registry marks `unaddressableWithoutParent`, not this type.
    pub registry_type_name: Option<String>,
    /// The name of the one component of a [`Settings`](TypeKind::Settings) type, which is the
    /// type's Salesforce name without `Settings` (`Security` for `SecuritySettings`); `None`
    /// for a type of another kind.
    pub settings_member: Option<String>,
}

/// What kind of Salesforce type a generated type is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeKind {
    /// A struct whose bases reach the declaration named `Metadata`, that is not named in
    /// [`ABSTRACT_METADATA_BASES`](crate::categories::ABSTRACT_METADATA_BASES), and that is
    /// not a [`Settings`](Self::Settings) type: its name does not end in `Settings`, or the
    /// registry lists a type of that name. Other types may extend it (`PermissionSet`,
    /// extended by `MutingPermissionSet`; `Folder`, extended by `DashboardFolder` and the other
    /// folder types declared as `type DashboardFolder = Folder`); being extended changes
    /// nothing.
    MetadataComponent,
    /// A metadata component that is one area of org settings, deployed under the registry type
    /// `Settings`: a struct whose bases reach `Metadata`, that is not named in
    /// [`ABSTRACT_METADATA_BASES`](crate::categories::ABSTRACT_METADATA_BASES), whose
    /// Salesforce name ends in `Settings` after at least one other character, and whose name
    /// the registry of the sources does not list as a type of its own. A type the registry
    /// lists, such as `LeadConvertSettings`, is a
    /// [`MetadataComponent`](Self::MetadataComponent) of that registry type, unless a
    /// `[[settings_member]]` of the omissions states that an org deploys it as a member of
    /// `Settings`. Extended or not changes nothing.
    Settings,
    /// A struct named in [`ABSTRACT_METADATA_BASES`](crate::categories::ABSTRACT_METADATA_BASES),
    /// such as `Metadata`, `MetadataWithContent` or `RoleOrTerritory`: declared only for other
    /// types to extend.
    MetadataBase,
    /// A struct whose bases do not reach `Metadata` and that is not a Tooling record.
    NestedValue,
    /// An enum generated from a union of string literals.
    Enum,
    /// A struct placed in the `packaging` category: a Tooling API record or packaging request
    /// declared by `@salesforce/packaging`. A record that another record extends
    /// (`PackageVersionCreateRequestResult`, extended by `PackageVersionCreateReportProgress`)
    /// is still a record.
    ToolingRecord,
    /// A struct named in [`INDEX_TYPES`](crate::categories::INDEX_TYPES), such as
    /// `ApiSchemaTypes`: one field for each of many types, typed by that type, and no data
    /// of its own. Placement ignores it.
    Index,
}

/// The facts about one field of a generated struct.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FieldDescriptor {
    /// The Rust field's name, such as `full_name` or `r#type`.
    pub rust_name: String,
    /// The field's name in JSON and in Metadata API XML, such as `fullName`. The name of a
    /// field that is an XML attribute begins with `@`, such as `@targets`.
    pub wire_name: String,
    /// Whether the field may be absent.
    pub presence: Presence,
    /// Whether the field holds one value, a list or a map.
    pub multiplicity: Multiplicity,
    /// What each value of the field is.
    pub target: FieldTarget,
    /// What is known of the order and identity of the items of a [`Multiplicity::List`]:
    /// [`ListSemantics::Unclassified`] unless the list semantics given to the generation name
    /// the field. `None` for a field of another multiplicity.
    pub list_semantics: Option<ListSemantics>,
    /// What the text of a [`ScalarKind::String`] field is, when the text kinds given to the
    /// generation name the field; `None` for any other field.
    pub text_kind: Option<TextKind>,
}

/// What the text of a string field is: the kind an entry of the text kinds file states.
///
/// The generator writes a field of a kind as the type of the generated crate's `text` module
/// that has the kind's name, which holds the text as a document writes it. The types of
/// [`ObjectName`](Self::ObjectName) and [`FieldPath`](Self::FieldPath) refuse a text that does
/// not have their form and have no `Default`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextKind {
    /// The API name of an object, such as `Account` or `Invoice__c`: written as `ObjectName`.
    ObjectName,
    /// The API name of an object, a `.`, and the API name of a field of it, such as
    /// `Account.Industry`: written as `FieldPath`.
    FieldPath,
    /// One formula of the platform's formula language: written as `Formula`.
    Formula,
}

impl TextKind {
    /// The name of the kind's variant, which is also the name of its type in the generated
    /// crate's `text` module.
    #[must_use]
    pub const fn type_name(self) -> &'static str {
        match self {
            Self::ObjectName => "ObjectName",
            Self::FieldPath => "FieldPath",
            Self::Formula => "Formula",
        }
    }

    /// Whether the kind's type has a `Default`: only `Formula`, which accepts every text, the
    /// empty one among them. A struct with a required field of another kind derives no
    /// `Default`, and a document without the field's element is refused.
    #[must_use]
    pub const fn has_default(self) -> bool {
        match self {
            Self::ObjectName | Self::FieldPath => false,
            Self::Formula => true,
        }
    }
}

/// What is known of a list: whether the order of its items, or a key of each, says what the
/// list holds.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListSemantics {
    /// The items are a set identified by the values of the `keys` fields of each item.
    Set {
        /// The wire names of the fields of the item type whose values identify an item.
        keys: Vec<String>,
    },
    /// The order of the items is part of what the list holds.
    Ordered,
    /// No source states whether the order of the items says anything.
    Unclassified,
}

/// Whether a field may be absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Presence {
    /// The TypeScript member has no `?` and its type no `| undefined` or `| null`.
    Required,
    /// The Rust field is an `Option`.
    Optional,
}

/// Whether a field holds one value, a list of values, or a map of values keyed by string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Multiplicity {
    /// One value.
    One,
    /// `T[]`, `Array<T>` or `ReadonlyArray<T>`: a `Vec<T>`.
    List,
    /// `Record<string, T>` or `{ [key: string]: T }`: a `BTreeMap<String, T>`.
    Map,
}

/// What each value of a field is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldTarget {
    /// A generated struct or enum.
    Type(TypePath),
    /// A scalar.
    Scalar(ScalarKind),
    /// `serde_json::Value`; the field is also in [`Generation::unresolved`](super::Generation)
    /// with its reason.
    Untyped,
}

/// The kind of a scalar field value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScalarKind {
    /// `string`, written as `String`, or as the type of the field's
    /// [`text_kind`](FieldDescriptor::text_kind) when it has one.
    String,
    /// `boolean`, written as `bool`.
    Boolean,
    /// `number` that nothing gives a numeric kind, written as `f64`.
    Number,
    /// `number` that the WSDL gives as `xsd:int`, written as `i32`.
    Int,
    /// `number` that the WSDL gives as `xsd:long`, written as `i64`.
    Long,
    /// `number` that the WSDL gives as `xsd:double`, written as the generated crate's
    /// `Decimal`, which keeps the scale a document wrote.
    Decimal,
    /// The JavaScript `Date`, written as the generated crate's `TemporalValue`, which holds
    /// a calendar date, a timestamp or a time of day, because the declaration does not say which.
    TemporalValue,
    /// An element that states its XML Schema type, written as the generated crate's
    /// `XsiValue`. A field is this kind only when [`XSI_VALUE_FIELDS`](crate::declarations::XSI_VALUE_FIELDS)
    /// names it, or an omissions entry declares it with the type
    /// [`XSI_VALUE_TYPE`](crate::schema_additions::XSI_VALUE_TYPE).
    XsiValue,
}

/// The path of a generated type inside the generated crate: its module and its Rust name.
///
/// It serializes as one string, `metadata::apex::ApexTrigger`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct TypePath {
    /// The module, such as `metadata::apex`.
    pub module: String,
    /// The type's Rust name, such as `ApexTrigger`.
    pub rust_name: String,
}

impl fmt::Display for TypePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}::{}", self.module, self.rust_name)
    }
}

impl From<TypePath> for String {
    fn from(path: TypePath) -> Self {
        path.to_string()
    }
}

impl TryFrom<String> for TypePath {
    type Error = ParseTypePathError;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        match path.rsplit_once("::") {
            Some((module, rust_name)) if !module.is_empty() && !rust_name.is_empty() => Ok(Self {
                module: module.to_owned(),
                rust_name: rust_name.to_owned(),
            }),
            _ => Err(ParseTypePathError { path }),
        }
    }
}

/// The error of reading a [`TypePath`] from text that has no `module::Name` form.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{path}` is not a type path of the form `module::Name`")]
pub struct ParseTypePathError {
    /// The text that was given.
    pub path: String,
}

/// The facts about one generated module: its path and the Cargo feature it is gated on.
///
/// A module is a category's (`metadata::apex`), `uncategorized`, the shared `common`, or a
/// cross-category module (`cross_category::api_schema_types`); which types it holds follows
/// the placement rule of
/// [`DeclarationSources::generate`](super::DeclarationSources::generate).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ModuleDescriptor {
    /// The module's path inside the generated crate, such as `metadata::apex`.
    pub path: String,
    /// The Cargo feature the module's items are gated on, after merging.
    pub feature: String,
}
