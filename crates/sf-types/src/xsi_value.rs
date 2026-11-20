//! [`XsiValue`], an element whose XML Schema type the document states.
//!
//! Salesforce writes the value of a custom metadata record as
//! `<value xsi:type="xsd:boolean">false</value>`, and an absent one as
//! `<value xsi:nil="true"/>`. The declarations type such a field as `any`, which holds neither
//! the `xsi:type` attribute nor the `xsi:nil` attribute. [`XsiValue`] holds both attributes
//! and the element's text exactly as written, so a document is written back with the same
//! `value` element.

use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize};

/// An element with an optional `xsi:type` attribute, an optional `xsi:nil` attribute and
/// optional text.
///
/// Every field is held as written: the type is the attribute's value with its prefix
/// (`xsd:boolean`), and the text is not interpreted, so writing the value gives back the same
/// attributes and text. The text is `None` for an element with no content, which includes
/// `<value xsi:type="xsd:string"></value>`; that element is written as
/// `<value xsi:type="xsd:string"/>`.
///
/// The read accessors interpret the text by the stated type only; a value that states no type
/// has no typed reading. They recognise the `xsd` prefix as written by Salesforce.
///
/// In JSON the fields are the keys `@xsi:type`, `@xsi:nil` and `$text`, each left out when
/// `None`.
///
/// The XML reader gives an attribute's name without its prefix, so it reads an attribute named
/// `type` or `nil` in any namespace as `xsi:type` or `xsi:nil`; the writer always writes the
/// `xsi` prefix.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::xsi_value::XsiValue;
///
/// let value = XsiValue {
///     xsi_type: Some("xsd:boolean".to_owned()),
///     text: Some("false".to_owned()),
///     ..XsiValue::default()
/// };
/// assert_eq!(value.as_bool(), Some(false));
/// assert_eq!(value.as_f64(), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct XsiValue {
    /// The value of the `xsi:type` attribute, such as `xsd:string`.
    #[serde(
        rename = "@xsi:type",
        alias = "@type",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xsi_type: Option<String>,
    /// The value of the `xsi:nil` attribute, such as `true`.
    #[serde(
        rename = "@xsi:nil",
        alias = "@nil",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xsi_nil: Option<String>,
    /// The text of the element.
    #[serde(rename = "$text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Reads `Some(value)` from an element, including one with `xsi:nil="true"`.
///
/// The XML reader gives `None` for an optional field whose element has `xsi:nil="true"`, which
/// drops the element. The generated types name this function in
/// `#[serde(deserialize_with = "...")]` on their `Option<XsiValue>` fields so that the element
/// is read as an [`XsiValue`] with its `xsi:nil` attribute. The field is `None` only when the
/// element is absent.
///
/// # Errors
///
/// Returns the deserializer's error when the element is not a valid [`XsiValue`].
pub fn some<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<XsiValue>, D::Error> {
    XsiValue::deserialize(deserializer).map(Some)
}

impl XsiValue {
    /// Returns whether `xsi:nil` is `true` or `1`, the two true values of `xsd:boolean`.
    #[must_use]
    pub fn is_nil(&self) -> bool {
        matches!(self.xsi_nil.as_deref(), Some("true" | "1"))
    }

    /// Returns the text of a value whose type is `xsd:string`; an element with no text is the
    /// empty string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        self.text_of("xsd:string")
            .map(|text| text.unwrap_or_default())
    }

    /// Returns the value of a value whose type is `xsd:boolean`, or `None` when the type is
    /// another or the text is not `true`, `false`, `1` or `0`.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self.text_of("xsd:boolean")?? {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        }
    }

    /// Returns the number of a value whose type is `xsd:int`, or `None` when the type is
    /// another or the text is not an integer that fits.
    #[must_use]
    pub fn as_i32(&self) -> Option<i32> {
        self.text_of("xsd:int")??.parse().ok()
    }

    /// Returns the number of a value whose type is `xsd:double`, or `None` when the type is
    /// another or the text is not a number.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        self.text_of("xsd:double")??.parse().ok()
    }

    /// Returns the date of a value whose type is `xsd:date`, or `None` when the type is
    /// another or the text is not a date written `YYYY-MM-DD`.
    #[must_use]
    pub fn as_date(&self) -> Option<Date> {
        self.text_of("xsd:date")??.parse().ok()
    }

    /// Returns the instant of a value whose type is `xsd:dateTime`, or `None` when the type is
    /// another or the text is not a date and time with an offset.
    #[must_use]
    pub fn as_timestamp(&self) -> Option<Timestamp> {
        self.text_of("xsd:dateTime")??.parse().ok()
    }

    /// Returns the text when the stated type is `stated`, and `None` otherwise.
    fn text_of(&self, stated: &str) -> Option<Option<&str>> {
        (self.xsi_type.as_deref() == Some(stated)).then_some(self.text.as_deref())
    }
}
