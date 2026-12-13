//! [`DescribeFieldType`] and [`RustType`]: the mapping of each describe type to a Rust type.

use serde::{Deserialize, Serialize};

/// The describe `type` of a field: the 26 types a standard describe at API version 68.0 uses.
///
/// Each variant names the [`RustType`] a generated record holds the value in, which
/// [`rust_type`](Self::rust_type) returns. A describe file with any other type fails to
/// parse, so a new Salesforce type stops the generation instead of becoming text. It mirrors
/// the declared variants of `busbar_sf_types::sobjects::FieldType`, which also holds any other
/// type's text.
///
/// The mapping reads the `type` alone. A describe may name targets (`referenceTo`) on a field
/// whose type is not `reference`, such as `ApexTrigger.EntityDefinitionId`, a `string`
/// naming `EntityDefinition`: the field keeps its describe type (`String`, not `RecordId`),
/// its descriptor's `reference_to` records the targets as described, and no typed
/// `Reference` is generated for it.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::sobjects::{DescribeFieldType, RustType};
///
/// let field_type: DescribeFieldType = serde_json::from_str("\"datetime\"")?;
/// assert_eq!(field_type.rust_type(), RustType::DateTime);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DescribeFieldType {
    /// `id`: [`RustType::RecordId`].
    #[serde(rename = "id")]
    Id,
    /// `reference`: [`RustType::RecordId`], whatever the number of targets.
    #[serde(rename = "reference")]
    Reference,
    /// `boolean`: [`RustType::Bool`].
    #[serde(rename = "boolean")]
    Boolean,
    /// `string`: [`RustType::String`].
    #[serde(rename = "string")]
    String,
    /// `textarea`: [`RustType::String`].
    #[serde(rename = "textarea")]
    TextArea,
    /// `picklist`: [`RustType::Picklist`].
    #[serde(rename = "picklist")]
    Picklist,
    /// `multipicklist`: [`RustType::MultiPicklist`].
    #[serde(rename = "multipicklist")]
    MultiPicklist,
    /// `combobox`: [`RustType::String`].
    #[serde(rename = "combobox")]
    Combobox,
    /// `int`: [`RustType::I32`].
    #[serde(rename = "int")]
    Int,
    /// `long`: [`RustType::I64`].
    #[serde(rename = "long")]
    Long,
    /// `double`: [`RustType::F64`].
    #[serde(rename = "double")]
    Double,
    /// `currency`: [`RustType::Decimal`].
    #[serde(rename = "currency")]
    Currency,
    /// `percent`: [`RustType::F64`].
    #[serde(rename = "percent")]
    Percent,
    /// `date`: [`RustType::Date`].
    #[serde(rename = "date")]
    Date,
    /// `datetime`: [`RustType::DateTime`].
    #[serde(rename = "datetime")]
    DateTime,
    /// `time`: [`RustType::Time`].
    #[serde(rename = "time")]
    Time,
    /// `url`: [`RustType::String`].
    #[serde(rename = "url")]
    Url,
    /// `email`: [`RustType::String`].
    #[serde(rename = "email")]
    Email,
    /// `phone`: [`RustType::String`].
    #[serde(rename = "phone")]
    Phone,
    /// `encryptedstring`: [`RustType::Secret`].
    #[serde(rename = "encryptedstring")]
    EncryptedString,
    /// `base64`: [`RustType::String`], the content's URL in a REST record body.
    #[serde(rename = "base64")]
    Base64,
    /// `address`: [`RustType::Address`].
    #[serde(rename = "address")]
    Address,
    /// `location`: [`RustType::Location`].
    #[serde(rename = "location")]
    Location,
    /// `anyType`: [`RustType::Json`].
    #[serde(rename = "anyType")]
    AnyType,
    /// `complexvalue`: [`RustType::ComplexValue`].
    #[serde(rename = "complexvalue")]
    ComplexValue,
    /// `json`: [`RustType::Json`].
    #[serde(rename = "json")]
    Json,
}

impl DescribeFieldType {
    /// Every describe type, in declaration order.
    pub const ALL: [Self; 26] = [
        Self::Id,
        Self::Reference,
        Self::Boolean,
        Self::String,
        Self::TextArea,
        Self::Picklist,
        Self::MultiPicklist,
        Self::Combobox,
        Self::Int,
        Self::Long,
        Self::Double,
        Self::Currency,
        Self::Percent,
        Self::Date,
        Self::DateTime,
        Self::Time,
        Self::Url,
        Self::Email,
        Self::Phone,
        Self::EncryptedString,
        Self::Base64,
        Self::Address,
        Self::Location,
        Self::AnyType,
        Self::ComplexValue,
        Self::Json,
    ];

    /// Returns the Rust type a generated record holds a value of this type in, as each
    /// variant's documentation states.
    #[must_use]
    pub fn rust_type(self) -> RustType {
        match self {
            Self::Id | Self::Reference => RustType::RecordId,
            Self::Boolean => RustType::Bool,
            Self::String
            | Self::TextArea
            | Self::Combobox
            | Self::Url
            | Self::Email
            | Self::Phone
            | Self::Base64 => RustType::String,
            Self::Picklist => RustType::Picklist,
            Self::MultiPicklist => RustType::MultiPicklist,
            Self::Int => RustType::I32,
            Self::Long => RustType::I64,
            Self::Double | Self::Percent => RustType::F64,
            Self::Currency => RustType::Decimal,
            Self::Date => RustType::Date,
            Self::DateTime => RustType::DateTime,
            Self::Time => RustType::Time,
            Self::EncryptedString => RustType::Secret,
            Self::Address => RustType::Address,
            Self::Location => RustType::Location,
            Self::AnyType | Self::Json => RustType::Json,
            Self::ComplexValue => RustType::ComplexValue,
        }
    }
}

/// The Rust type a generated record holds a field's value in (inside its `Option`).
///
/// Each variant names the type the generated code writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RustType {
    /// `busbar_sf_types::record_id::RecordId`.
    RecordId,
    /// `bool`.
    Bool,
    /// `String`.
    String,
    /// For a restricted picklist not in
    /// [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS): the closed
    /// `<Object><Field>Value` enum (a `busbar_sf_types::sobjects::ListedValue`) in
    /// `New<Object>`, and `busbar_sf_types::sobjects::Picklist<<Object><Field>Value>` on the
    /// record. `String` otherwise, on both.
    Picklist,
    /// `Vec<String>`, or a `Vec` of the field's value enum when restricted, read from and
    /// written as `;`-joined text by a `serde_with` adapter. No listed object has one yet.
    MultiPicklist,
    /// `i32`.
    I32,
    /// `i64`.
    I64,
    /// `f64`.
    F64,
    /// `rust_decimal::Decimal`; the generator adds `rust_decimal` as an optional dependency
    /// of the object's feature. No listed object has one yet.
    Decimal,
    /// `jiff::civil::Date`.
    Date,
    /// `busbar_sf_types::sobjects::DateTime`, which reads the describe's wire form
    /// `…T12:34:56.000+0000` and writes three fraction digits when the millisecond is not
    /// zero (`jiff::Timestamp` alone writes as few digits as the value needs).
    DateTime,
    /// `busbar_sf_types::sobjects::TimeOfDay`, which reads and writes the wire form
    /// `12:34:56.000Z` (`jiff::civil::Time` alone refuses the `Z`).
    Time,
    /// `secrecy::SecretString`, for an `encryptedstring` field and for every field in
    /// [`SECRET_FIELDS`](super::SECRET_FIELDS) whatever its describe type. Only the record
    /// holds it: a `New<Object>` type leaves a createable secret out and lists it in its
    /// `SUPPLIED_AT_SEND`.
    Secret,
    /// `busbar_sf_types::sobjects::Address`.
    Address,
    /// `busbar_sf_types::sobjects::Location`.
    Location,
    /// `serde_json::Value`.
    Json,
    /// `serde_json::Value`. The sObject generator does not look a `soapType` up in the
    /// declarations; a field of an object with a declared type (a `SOBJECTS` entry with a
    /// `declared_type`) keeps the declared struct, such as
    /// `SubscriberPackageProfileMappings`, because the declarations generator writes that
    /// struct.
    ComplexValue,
}

impl RustType {
    /// Returns the comparison traits a value of this type has, which decide what a record
    /// and a `New<Object>` holding it derive.
    ///
    /// | Types | [`Equality`] |
    /// |---|---|
    /// | every other variant, and every `values` type and value enum | [`EqAndHash`](Equality::EqAndHash) |
    /// | `F64`, `Address`, `Location` (they hold an `f64`) | [`PartialEqOnly`](Equality::PartialEqOnly) |
    /// | `Json`, `ComplexValue` (`serde_json::Value` is `Eq` but not `Hash`) | [`EqOnly`](Equality::EqOnly) |
    /// | `Secret` (`SecretString` is not comparable) | [`None`](Equality::None) |
    ///
    /// A type derives the weakest [`Equality`] of its fields, so a record or a `New…` with no
    /// such field derives `PartialEq, Eq, Hash`. A field holding a declared struct takes that
    /// struct's own equality.
    #[must_use]
    pub fn equality(self) -> Equality {
        match self {
            Self::F64 | Self::Address | Self::Location => Equality::PartialEqOnly,
            Self::Json | Self::ComplexValue => Equality::EqOnly,
            Self::Secret => Equality::None,
            Self::RecordId
            | Self::Bool
            | Self::String
            | Self::Picklist
            | Self::MultiPicklist
            | Self::I32
            | Self::I64
            | Self::Decimal
            | Self::Date
            | Self::DateTime
            | Self::Time => Equality::EqAndHash,
        }
    }
}

/// The comparison traits a generated type derives, from weakest to strongest; the derive of
/// a record or `New<Object>` is the minimum over its fields' [`RustType::equality`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Equality {
    /// No comparison: the type holds a secret.
    None,
    /// `PartialEq` only: the type holds a float.
    PartialEqOnly,
    /// `PartialEq` and `Eq`, not `Hash`: the type holds a `serde_json::Value`.
    EqOnly,
    /// `PartialEq`, `Eq` and `Hash`.
    EqAndHash,
}
