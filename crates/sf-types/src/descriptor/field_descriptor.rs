//! [`FieldDescriptor`] and the facts it is made of.

use super::{TypeDescriptor, TypeRef, VersionRange};
use serde::Serialize;

/// The description of one field of a generated struct.
///
/// The Rust type of a field is assembled from its facts: [`Presence::Optional`] wraps it in
/// `Option`, [`Multiplicity::List`] in `Vec` and [`Multiplicity::Map`] in
/// `BTreeMap<String, _>`, around the [`FieldTarget`]. `Option<Vec<T>>` is optional and a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FieldDescriptor {
    pub(crate) rust_name: &'static str,
    pub(crate) wire_name: &'static str,
    pub(crate) presence: Presence,
    pub(crate) multiplicity: Multiplicity,
    pub(crate) target: FieldTarget,
    pub(crate) versions: Option<VersionRange>,
}

/// Builds a field descriptor in a `const` or `static`, as
/// [`TypeDescriptor::new`](super::TypeDescriptor::new) shows.
impl FieldDescriptor {
    /// Returns the descriptor of the field `rust_name`, written as `wire_name`, with its
    /// presence, multiplicity and target. Its [`versions`](Self::versions) are `None`;
    /// [`with_versions`](Self::with_versions) sets them.
    #[must_use]
    pub const fn new(
        rust_name: &'static str,
        wire_name: &'static str,
        presence: Presence,
        multiplicity: Multiplicity,
        target: FieldTarget,
    ) -> Self {
        Self {
            rust_name,
            wire_name,
            presence,
            multiplicity,
            target,
            versions: None,
        }
    }

    /// Sets [`versions`](Self::versions) to `versions`.
    #[must_use]
    pub const fn with_versions(self, versions: VersionRange) -> Self {
        Self {
            versions: Some(versions),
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

    /// Returns the API versions in which an org is known to declare the field in its type, or
    /// `None` when the field's history is not known.
    ///
    /// | Field | Versions |
    /// |---|---|
    /// | a field that an org's `describeValueType` replies show absent from its type at one of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) | the supported versions at which they do not |
    /// | any other generated field | `None` |
    /// | a field described with [`new`](Self::new) | `None`, unless [`with_versions`](Self::with_versions) sets them |
    ///
    /// The replies show a field absent at a version when they list the fields of its type at
    /// that version without it and list it at another version. They are not a complete list
    /// of what an org declares, so `None` does not say that every version declares the field.
    /// [`undeclared_elements`](super::undeclared_elements) refuses a field at a version only
    /// when its range is `Some` and does not contain the version.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::descriptor::Described;
    /// use busbar_sf_types::metadata::apex::ApexClass;
    ///
    /// let status = ApexClass::DESCRIPTOR.field("status").expect("declared");
    /// assert_eq!(status.versions(), None);
    /// # }
    /// ```
    #[must_use]
    pub const fn versions(&self) -> Option<VersionRange> {
        self.versions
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
/// use busbar_sf_types::descriptor::Presence;
///
/// assert_ne!(Presence::Optional, Presence::Required);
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
    /// Text (`string`, Rust `String`).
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
    /// A calendar date or a timestamp (the JavaScript `Date`, Rust
    /// [`DateOrTimestamp`](crate::date_or_timestamp::DateOrTimestamp)).
    DateOrTimestamp,
    /// An element that states its XML Schema type through `xsi:type` or `xsi:nil` (Rust
    /// `XsiValue`, in the module `xsi_value`, compiled with the Cargo feature of every type
    /// that has a field of it).
    XsiValue,
}
