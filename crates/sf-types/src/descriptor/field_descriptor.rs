//! [`FieldDescriptor`] and the facts it is made of.

use super::{TypeDescriptor, TypeRef};
use serde::Serialize;

/// The description of one field of a generated struct.
///
/// The Rust type of a field is assembled from its facts: [`Presence::Optional`] wraps it in
/// `Option`, [`Multiplicity::List`] in `Vec` and [`Multiplicity::Map`] in
/// `BTreeMap<String, _>`, around the [`FieldTarget`]. `Option<Vec<T>>` is optional and a list.
///
/// A list also has [`ListSemantics`]: whether the order of its items, or a key of each, is
/// known to say what the list holds. A string field may have a [`TextKind`]: what its text
/// is, and the type of [`text`](crate::text) that stands in place of `String`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FieldDescriptor {
    pub(crate) rust_name: &'static str,
    pub(crate) wire_name: &'static str,
    pub(crate) presence: Presence,
    pub(crate) multiplicity: Multiplicity,
    pub(crate) target: FieldTarget,
    pub(crate) list_semantics: Option<ListSemantics>,
    pub(crate) text_kind: Option<TextKind>,
}

/// Builds a field descriptor in a `const` or `static`, as
/// [`TypeDescriptor::new`](super::TypeDescriptor::new) shows.
impl FieldDescriptor {
    /// Returns the descriptor of the field `rust_name`, written as `wire_name`, with its
    /// presence, multiplicity and target.
    ///
    /// A [`Multiplicity::List`] field starts as [`ListSemantics::Unclassified`];
    /// [`with_list_semantics`](Self::with_list_semantics) states what is known of it.
    #[must_use]
    pub const fn new(
        rust_name: &'static str,
        wire_name: &'static str,
        presence: Presence,
        multiplicity: Multiplicity,
        target: FieldTarget,
    ) -> Self {
        let list_semantics = match multiplicity {
            Multiplicity::List => Some(ListSemantics::Unclassified),
            Multiplicity::One | Multiplicity::Map => None,
        };
        Self {
            rust_name,
            wire_name,
            presence,
            multiplicity,
            target,
            list_semantics,
            text_kind: None,
        }
    }

    /// Sets [`list_semantics`](Self::list_semantics).
    ///
    /// # Panics
    ///
    /// Panics when the field is not a [`Multiplicity::List`]. For a descriptor built in a
    /// `const` or a `static`, that is a compile error.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{
    ///     FieldDescriptor, FieldTarget, ListSemantics, Multiplicity, Presence, ScalarKind,
    /// };
    ///
    /// static STEPS: FieldDescriptor = FieldDescriptor::new(
    ///     "steps",
    ///     "steps",
    ///     Presence::Required,
    ///     Multiplicity::List,
    ///     FieldTarget::Scalar(ScalarKind::String),
    /// )
    /// .with_list_semantics(ListSemantics::Ordered);
    ///
    /// assert_eq!(STEPS.list_semantics(), Some(ListSemantics::Ordered));
    /// ```
    #[must_use]
    pub const fn with_list_semantics(self, semantics: ListSemantics) -> Self {
        assert!(
            matches!(self.multiplicity, Multiplicity::List),
            "only a list has list semantics"
        );
        Self {
            list_semantics: Some(semantics),
            ..self
        }
    }

    /// Sets [`text_kind`](Self::text_kind).
    ///
    /// # Panics
    ///
    /// Panics when the field does not hold [`ScalarKind::String`], or is a
    /// [`Multiplicity::Map`]. For a descriptor built in a `const` or a `static`, that is a
    /// compile error.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{
    ///     FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TextKind,
    /// };
    ///
    /// static OBJECT: FieldDescriptor = FieldDescriptor::new(
    ///     "object",
    ///     "object",
    ///     Presence::Required,
    ///     Multiplicity::One,
    ///     FieldTarget::Scalar(ScalarKind::String),
    /// )
    /// .with_text_kind(TextKind::ObjectName);
    ///
    /// assert_eq!(OBJECT.text_kind(), Some(TextKind::ObjectName));
    /// ```
    #[must_use]
    pub const fn with_text_kind(self, kind: TextKind) -> Self {
        assert!(
            matches!(self.target, FieldTarget::Scalar(ScalarKind::String))
                && !matches!(self.multiplicity, Multiplicity::Map),
            "only a string or a list of strings has a text kind"
        );
        Self {
            text_kind: Some(kind),
            ..self
        }
    }
}

impl FieldDescriptor {
    /// Returns the name of the Rust field, such as `full_name` or `r#type`.
    #[must_use]
    pub const fn rust_name(&self) -> &'static str {
        self.rust_name
    }

    /// Returns the field's name on the wire, such as `fullName`.
    ///
    /// The same name is the JSON member and the Metadata API XML element. The name of a field
    /// that is an XML attribute begins with `@`, as in `@targets`: the JSON member keeps the
    /// `@`, and the XML attribute is [`attribute_name`](Self::attribute_name).
    #[must_use]
    pub const fn wire_name(&self) -> &'static str {
        self.wire_name
    }

    /// Returns whether the field is an attribute of the element that holds it, rather than a
    /// child element.
    ///
    /// An attribute holds a [`Scalar`](FieldTarget::Scalar), and the undeclared-element check
    /// does not look for it among the children of an element: no element name begins with `@`.
    #[must_use]
    pub const fn is_attribute(&self) -> bool {
        matches!(self.wire_name.as_bytes(), [b'@', ..])
    }

    /// Returns the name of the XML attribute the field is, or `None` when the field is a child
    /// element.
    #[must_use]
    pub fn attribute_name(&self) -> Option<&'static str> {
        self.wire_name.strip_prefix('@')
    }

    /// Returns whether the field may be absent.
    #[must_use]
    pub const fn presence(&self) -> Presence {
        self.presence
    }

    /// Returns whether the field holds one value, a list or a map.
    #[must_use]
    pub const fn multiplicity(&self) -> Multiplicity {
        self.multiplicity
    }

    /// Returns what each value of the field is.
    #[must_use]
    pub const fn target(&self) -> FieldTarget {
        self.target
    }

    /// Returns what is known of the order and identity of the items of a
    /// [`Multiplicity::List`]; `None` for a field of another multiplicity.
    ///
    /// The generator writes what a source states, and nothing else: the semantics of each
    /// list come from the child types of the source-deploy-retrieve registry and of its
    /// presets, and a list they do not state is [`ListSemantics::Unclassified`].
    #[must_use]
    pub const fn list_semantics(&self) -> Option<ListSemantics> {
        self.list_semantics
    }

    /// Returns what the text of the field is, when a reference page states it: the name of an
    /// object, the path of a field or a formula.
    ///
    /// `None` for a field that does not hold [`ScalarKind::String`], and for a string field no
    /// entry of the generator's text kinds names. The Rust type of a field with a kind is the
    /// type of [`text`](crate::text) the kind names.
    #[must_use]
    pub const fn text_kind(&self) -> Option<TextKind> {
        self.text_kind
    }

    /// Returns the descriptor of the generated type the field holds, or `None` when it holds a
    /// scalar or untyped JSON.
    #[must_use]
    pub const fn target_type(&self) -> Option<&'static TypeDescriptor> {
        match self.target {
            FieldTarget::Type(target) => Some(target.get()),
            FieldTarget::Scalar(_) | FieldTarget::Untyped => None,
        }
    }
}

/// Whether a field may be absent.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{Described, Multiplicity, Presence};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let api_version = ApexClass::DESCRIPTOR.field("apiVersion").expect("ApexClass has apiVersion");
/// assert_eq!(api_version.presence(), Presence::Required);
/// assert_eq!(api_version.multiplicity(), Multiplicity::One);
///
/// let status = ApexClass::DESCRIPTOR.field("status").expect("ApexClass has status");
/// assert_eq!(status.presence(), Presence::Optional);
/// let target = status.target_type().expect("status holds a generated enum");
/// assert_eq!(target.rust_name(), "ApexCodeUnitStatus");
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Presence {
    /// The field is always present (the TypeScript member has no `?` and no `| undefined`).
    Required,
    /// The field may be absent: the Rust field is an `Option`.
    Optional,
}

/// Whether a field holds one value, a list of values or a map of values keyed by string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Multiplicity {
    /// One value.
    One,
    /// A list (`T[]` in TypeScript, `Vec<T>` in Rust); in XML, the element repeats.
    List,
    /// A map keyed by string (`Record<string, T>` or `{ [key: string]: T }` in TypeScript,
    /// `BTreeMap<String, T>` in Rust).
    Map,
}

/// What is known of a list: whether the order of its items, or a key of each, says what the
/// list holds.
///
/// Salesforce documents none of this for most lists. The generator gives a list the semantics
/// a source states, such as the `uniqueIdElement` that the registry of source-deploy-retrieve
/// gives a child type, and leaves every other list [`Unclassified`](Self::Unclassified), so
/// that software comparing two documents knows where it does not know.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "automation")] {
/// use busbar_sf_types::descriptor::{Described, ListSemantics};
/// use busbar_sf_types::metadata::automation::Workflow;
///
/// let alerts = Workflow::DESCRIPTOR.field("alerts").expect("Workflow has alerts");
/// assert_eq!(
///     alerts.list_semantics(),
///     Some(ListSemantics::Set { keys: &["fullName"] })
/// );
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ListSemantics {
    /// The items are a set identified by the values of the `keys` fields of each item: their
    /// order says nothing, and two items with the same keys are one item written twice.
    Set {
        /// The wire names of the fields of the item type whose values identify an item.
        keys: &'static [&'static str],
    },
    /// The order of the items is part of what the list holds.
    Ordered,
    /// No source states whether the order of the items says anything.
    Unclassified,
}

/// What the text of a string field is, as the reference page of its type states it.
///
/// A field of a kind has the Rust type of [`text`](crate::text) that the kind names. The type
/// holds the text exactly as a document writes it. The types of an object name and of a field
/// path refuse a text that does not have their form; the type of a formula accepts every
/// text. The page states what the text names; [`text`](crate::text) says what the form of a
/// field path rests on.
///
/// The set grows with the kinds the generator's text kinds file states, so the enum is
/// non-exhaustive and a `match` on it outside this crate needs a wildcard arm.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "objects")] {
/// use busbar_sf_types::descriptor::{Described, TextKind};
/// use busbar_sf_types::metadata::objects::CustomField;
///
/// let formula = CustomField::DESCRIPTOR.field("formula").expect("CustomField has formula");
/// assert_eq!(formula.text_kind(), Some(TextKind::Formula));
/// let label = CustomField::DESCRIPTOR.field("label").expect("CustomField has label");
/// assert_eq!(label.text_kind(), None);
/// # }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TextKind {
    /// The API name of an object, such as `Account` or `Invoice__c` (Rust
    /// [`ObjectName`](crate::text::ObjectName)).
    ObjectName,
    /// The API name of an object, a `.`, and the API name of a field of it, such as
    /// `Account.Industry` (Rust [`FieldPath`](crate::text::FieldPath)).
    FieldPath,
    /// One formula of the platform's formula language (Rust
    /// [`Formula`](crate::text::Formula)).
    Formula,
}

/// What each value of a field is: another generated type, a scalar, or untyped JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum FieldTarget {
    /// A generated struct or enum.
    Type(TypeRef),
    /// A scalar.
    Scalar(ScalarKind),
    /// Any JSON value (`serde_json::Value`): the TypeScript type has no Rust type, such as
    /// `any` or a name no input declares.
    Untyped,
}

/// The kind of a scalar field value.
///
/// TypeScript has one number type. A field whose numeric kind the Metadata API schema gives is
/// [`Int`](Self::Int), [`Long`](Self::Long) or [`Decimal`](Self::Decimal); any other `number`
/// is [`Number`](Self::Number). The set grows with what the generator reads, so the enum is
/// non-exhaustive and a `match` on it outside this crate needs a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScalarKind {
    /// Text (`string`, Rust `String`, or the type of the field's
    /// [`text_kind`](FieldDescriptor::text_kind) when it has one).
    String,
    /// A boolean (`boolean`, Rust `bool`).
    Boolean,
    /// A number of no known kind (`number`, Rust `f64`).
    Number,
    /// A number that the schema gives as `xsd:int` (Rust `i32`).
    Int,
    /// A number that the schema gives as `xsd:long` (Rust `i64`).
    Long,
    /// A number that the schema gives as `xsd:double` (Rust [`Decimal`](crate::Decimal)), which
    /// keeps the scale a document wrote.
    Decimal,
    /// A calendar date, a timestamp or a time of day (the JavaScript `Date`, Rust
    /// [`TemporalValue`](crate::temporal_value::TemporalValue)).
    TemporalValue,
    /// An element that states its XML Schema type through `xsi:type` or `xsi:nil` (Rust
    /// `XsiValue`, in the module `xsi_value`, compiled with the Cargo feature of every type
    /// that has a field of it).
    XsiValue,
}
