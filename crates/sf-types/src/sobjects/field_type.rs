//! [`FieldType`].

use crate::open_enum::{self, OpenEnum};

/// The type of a field's value, as the describe names it (describe `type`).
///
/// Each declared variant is the describe's name for a type and says which Rust type a
/// generated record holds such a value in. The 26 declared variants are the types a standard
/// describe at API version 68.0 uses. The enum is an [`OpenEnum`]: a describe that names any
/// other type, such as one a later Salesforce release adds, reads into
/// [`Other`](Self::Other) with the text exactly as the describe gave it, and is written back
/// as that text. A declared name is matched exactly, so `DateTime` is not
/// [`DateTime`](Self::DateTime), and blank text is refused.
///
/// Its JSON Schema lists the declared names and accepts any string with a character other than
/// whitespace.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::FieldType;
///
/// let field_type: FieldType = serde_json::from_str("\"datetime\"")?;
/// assert_eq!(field_type, FieldType::DateTime);
/// assert_eq!(serde_json::to_value(FieldType::AnyType)?, "anyType");
///
/// let later: FieldType = serde_json::from_str("\"vector\"")?;
/// assert_eq!(later, FieldType::Other("vector".to_owned()));
/// assert_eq!(serde_json::to_value(&later)?, "vector");
/// assert!(serde_json::from_str::<FieldType>("\" \"").is_err());
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FieldType {
    /// The record's own ID (`id`): a [`RecordId`](crate::record_id::RecordId).
    Id,
    /// The ID of another record (`reference`): a [`RecordId`](crate::record_id::RecordId),
    /// whatever the number of target objects.
    Reference,
    /// `true` or `false` (`boolean`): a `bool`.
    Boolean,
    /// Text of at most [`length`](super::SObjectFieldDescriptor::length) characters
    /// (`string`): a `String`.
    String,
    /// Long or rich text (`textarea`): a `String`.
    TextArea,
    /// One value of a list (`picklist`): the field's `<Object><Field>Value` enum when the
    /// picklist is restricted, a `String` otherwise.
    Picklist,
    /// Several values of a list, joined by `;` on the wire (`multipicklist`): a
    /// `Vec<String>`, or a `Vec` of the field's value enum when restricted.
    MultiPicklist,
    /// A picklist that also accepts other text (`combobox`): a `String`.
    Combobox,
    /// A 32-bit integer (`int`): an `i32`.
    Int,
    /// A 64-bit integer (`long`): an `i64`.
    Long,
    /// A floating-point number (`double`): an `f64`.
    Double,
    /// An amount of money (`currency`): a `rust_decimal::Decimal`, so no cent is rounded.
    Currency,
    /// A percentage (`percent`): an `f64`.
    Percent,
    /// A calendar date (`date`): a [`jiff::civil::Date`].
    Date,
    /// An instant to the millisecond (`datetime`): a [`DateTime`](super::DateTime), which
    /// wraps a [`jiff::Timestamp`].
    ///
    /// Salesforce writes it as `2024-05-01T12:34:56.000+0000`. A record writes it in RFC 3339
    /// form in UTC, `2024-05-01T12:34:56Z`, and with exactly three fraction digits when the
    /// millisecond is not zero, `2024-05-01T12:34:56.789Z`; anything finer is truncated.
    /// Salesforce accepts both forms on input.
    DateTime,
    /// A time of day (`time`), written as `12:34:56.000Z`: a [`TimeOfDay`](super::TimeOfDay).
    Time,
    /// A URL (`url`): a `String`.
    Url,
    /// An email address (`email`): a `String`.
    Email,
    /// A telephone number (`phone`): a `String`.
    Phone,
    /// Text Salesforce stores encrypted and shows masked (`encryptedstring`): a
    /// `secrecy::SecretString`; the field is always [`secret`](super::SObjectFieldDescriptor::secret).
    EncryptedString,
    /// Binary content (`base64`): a `String`, the URL of the content in a REST record body.
    Base64,
    /// A compound postal address (`address`): an [`Address`](super::Address).
    Address,
    /// A compound geolocation (`location`): a [`Location`](super::Location).
    Location,
    /// A value whose type another field decides, such as `OldValue` of a history record
    /// (`anyType`): a `serde_json::Value`.
    AnyType,
    /// A structured value whose type the [`soap_type`](super::SObjectFieldDescriptor::soap_type)
    /// names (`complexvalue`): a `serde_json::Value` in a generated record. In an object
    /// that also has a declared type, such as `SubscriberPackageVersion`, the field keeps
    /// the declared struct (see [one type per object](super#one-type-per-salesforce-object)).
    ComplexValue,
    /// A JSON document (`json`): a `serde_json::Value`.
    Json,
    /// A type the declared variants do not name, with the describe's text exactly.
    Other(String),
}

impl OpenEnum for FieldType {
    const DECLARED: &'static [&'static str] = &[
        "id",
        "reference",
        "boolean",
        "string",
        "textarea",
        "picklist",
        "multipicklist",
        "combobox",
        "int",
        "long",
        "double",
        "currency",
        "percent",
        "date",
        "datetime",
        "time",
        "url",
        "email",
        "phone",
        "encryptedstring",
        "base64",
        "address",
        "location",
        "anyType",
        "complexvalue",
        "json",
    ];

    fn declared(text: &str) -> Option<Self> {
        match text {
            "id" => Some(Self::Id),
            "reference" => Some(Self::Reference),
            "boolean" => Some(Self::Boolean),
            "string" => Some(Self::String),
            "textarea" => Some(Self::TextArea),
            "picklist" => Some(Self::Picklist),
            "multipicklist" => Some(Self::MultiPicklist),
            "combobox" => Some(Self::Combobox),
            "int" => Some(Self::Int),
            "long" => Some(Self::Long),
            "double" => Some(Self::Double),
            "currency" => Some(Self::Currency),
            "percent" => Some(Self::Percent),
            "date" => Some(Self::Date),
            "datetime" => Some(Self::DateTime),
            "time" => Some(Self::Time),
            "url" => Some(Self::Url),
            "email" => Some(Self::Email),
            "phone" => Some(Self::Phone),
            "encryptedstring" => Some(Self::EncryptedString),
            "base64" => Some(Self::Base64),
            "address" => Some(Self::Address),
            "location" => Some(Self::Location),
            "anyType" => Some(Self::AnyType),
            "complexvalue" => Some(Self::ComplexValue),
            "json" => Some(Self::Json),
            _ => None,
        }
    }

    fn undeclared(text: String) -> Self {
        Self::Other(text)
    }

    fn as_str(&self) -> &str {
        match self {
            Self::Id => "id",
            Self::Reference => "reference",
            Self::Boolean => "boolean",
            Self::String => "string",
            Self::TextArea => "textarea",
            Self::Picklist => "picklist",
            Self::MultiPicklist => "multipicklist",
            Self::Combobox => "combobox",
            Self::Int => "int",
            Self::Long => "long",
            Self::Double => "double",
            Self::Currency => "currency",
            Self::Percent => "percent",
            Self::Date => "date",
            Self::DateTime => "datetime",
            Self::Time => "time",
            Self::Url => "url",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::EncryptedString => "encryptedstring",
            Self::Base64 => "base64",
            Self::Address => "address",
            Self::Location => "location",
            Self::AnyType => "anyType",
            Self::ComplexValue => "complexvalue",
            Self::Json => "json",
            Self::Other(text) => text,
        }
    }
}

impl serde::Serialize for FieldType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        open_enum::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FieldType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        open_enum::deserialize(deserializer)
    }
}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for FieldType {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "FieldType".into()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        concat!(module_path!(), "::FieldType").into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        open_enum::json_schema::<Self>(None)
    }
}
