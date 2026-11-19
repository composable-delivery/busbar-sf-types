//! [`FieldType`].

use serde::{Deserialize, Serialize};

/// The type of a field's value, as the describe names it (describe `type`).
///
/// Each variant serializes as the describe's name and says which Rust type a generated record
/// holds such a value in. The list is the 26 types a standard describe at API version 68.0
/// uses; it grows with Salesforce, so the enum is `#[non_exhaustive]`.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::FieldType;
///
/// let field_type: FieldType = serde_json::from_str("\"datetime\"")?;
/// assert_eq!(field_type, FieldType::DateTime);
/// assert_eq!(serde_json::to_value(FieldType::AnyType)?, "anyType");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum FieldType {
    /// The record's own ID (`id`): a [`RecordId`](crate::record_id::RecordId).
    #[serde(rename = "id")]
    Id,
    /// The ID of another record (`reference`): a [`RecordId`](crate::record_id::RecordId),
    /// whatever the number of target objects.
    #[serde(rename = "reference")]
    Reference,
    /// `true` or `false` (`boolean`): a `bool`.
    #[serde(rename = "boolean")]
    Boolean,
    /// Text of at most [`length`](super::SObjectFieldDescriptor::length) characters
    /// (`string`): a `String`.
    #[serde(rename = "string")]
    String,
    /// Long or rich text (`textarea`): a `String`.
    #[serde(rename = "textarea")]
    TextArea,
    /// One value of a list (`picklist`): the field's `<Object><Field>Value` enum when the
    /// picklist is restricted, a `String` otherwise.
    #[serde(rename = "picklist")]
    Picklist,
    /// Several values of a list, joined by `;` on the wire (`multipicklist`): a
    /// `Vec<String>`, or a `Vec` of the field's value enum when restricted.
    #[serde(rename = "multipicklist")]
    MultiPicklist,
    /// A picklist that also accepts other text (`combobox`): a `String`.
    #[serde(rename = "combobox")]
    Combobox,
    /// A 32-bit integer (`int`): an `i32`.
    #[serde(rename = "int")]
    Int,
    /// A 64-bit integer (`long`): an `i64`.
    #[serde(rename = "long")]
    Long,
    /// A floating-point number (`double`): an `f64`.
    #[serde(rename = "double")]
    Double,
    /// An amount of money (`currency`): a `rust_decimal::Decimal`, so no cent is rounded.
    #[serde(rename = "currency")]
    Currency,
    /// A percentage (`percent`): an `f64`.
    #[serde(rename = "percent")]
    Percent,
    /// A calendar date (`date`): a [`jiff::civil::Date`].
    #[serde(rename = "date")]
    Date,
    /// An instant to the millisecond (`datetime`): a [`DateTime`](super::DateTime), which
    /// wraps a [`jiff::Timestamp`].
    ///
    /// Salesforce writes it as `2024-05-01T12:34:56.000+0000`. A record writes it in RFC 3339
    /// form in UTC, `2024-05-01T12:34:56Z`, and with exactly three fraction digits when the
    /// millisecond is not zero, `2024-05-01T12:34:56.789Z`; anything finer is truncated.
    /// That Salesforce accepts this form on create and update is to be confirmed.
    #[serde(rename = "datetime")]
    DateTime,
    /// A time of day (`time`), written as `12:34:56.000Z`: a [`TimeOfDay`](super::TimeOfDay).
    #[serde(rename = "time")]
    Time,
    /// A URL (`url`): a `String`.
    #[serde(rename = "url")]
    Url,
    /// An email address (`email`): a `String`.
    #[serde(rename = "email")]
    Email,
    /// A telephone number (`phone`): a `String`.
    #[serde(rename = "phone")]
    Phone,
    /// Text Salesforce stores encrypted and shows masked (`encryptedstring`): a
    /// `secrecy::SecretString`; the field is always [`secret`](super::SObjectFieldDescriptor::secret).
    #[serde(rename = "encryptedstring")]
    EncryptedString,
    /// Binary content (`base64`): a `String`, the URL of the content in a REST record body.
    #[serde(rename = "base64")]
    Base64,
    /// A compound postal address (`address`): an [`Address`](super::Address).
    #[serde(rename = "address")]
    Address,
    /// A compound geolocation (`location`): a [`Location`](super::Location).
    #[serde(rename = "location")]
    Location,
    /// A value whose type another field decides, such as `OldValue` of a history record
    /// (`anyType`): a `serde_json::Value`.
    #[serde(rename = "anyType")]
    AnyType,
    /// A structured value whose type the [`soap_type`](super::SObjectFieldDescriptor::soap_type)
    /// names (`complexvalue`): a `serde_json::Value` in a generated record. In an object
    /// that also has a declared type, such as `SubscriberPackageVersion`, the field keeps
    /// the declared struct (see [one type per object](super#one-type-per-salesforce-object)).
    #[serde(rename = "complexvalue")]
    ComplexValue,
    /// A JSON document (`json`): a `serde_json::Value`.
    #[serde(rename = "json")]
    Json,
}
