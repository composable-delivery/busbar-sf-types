//! [`XsiValue`], an element whose XML Schema type the document states.
//!
//! Salesforce writes the value of a custom metadata record as
//! `<value xsi:type="xsd:boolean">false</value>`, and an absent one as
//! `<value xsi:nil="true"/>`. [The declarations](crate#terms) type such a field as `any`, which holds neither
//! the `xsi:type` attribute nor the `xsi:nil` attribute. [`XsiValue`] holds both attributes
//! and the element's text as written, so a document that has no other attribute and no child
//! element on the `value` element is written back with the same `value` element.

use crate::struct_reader::{read_single, skip_xml_markup_attribute, FromMap, Keys};
use jiff::civil::Date;
use jiff::Timestamp;
use serde::de::MapAccess;
use serde::{Deserialize, Deserializer, Serialize};

/// The `xsi:type` of text.
const XSD_STRING: &str = "xsd:string";
/// The `xsi:type` of `true` or `false`.
const XSD_BOOLEAN: &str = "xsd:boolean";
/// The `xsi:type` of a whole number.
const XSD_INT: &str = "xsd:int";
/// The `xsi:type` of a number.
const XSD_DOUBLE: &str = "xsd:double";
/// The `xsi:type` of a date.
const XSD_DATE: &str = "xsd:date";
/// The `xsi:type` of a date and time.
const XSD_DATE_TIME: &str = "xsd:dateTime";

/// An element with an optional `xsi:type` attribute, an optional `xsi:nil` attribute and
/// optional text.
///
/// Three things of the element are kept: the value of the `xsi:type` attribute, the value of
/// the `xsi:nil` attribute and the element's text. Each is kept as written: the type is the
/// attribute's value with its prefix (`xsd:boolean`), and the text is not interpreted. The
/// text is `None` for an element with no content, which includes
/// `<value xsi:type="xsd:string"></value>`; that element is written as
/// `<value xsi:type="xsd:string"/>`.
///
/// Anything else on the element is not kept and is not written back: its other attributes
/// and its child elements.
///
/// The read accessors interpret the text by the stated type only; a value that states no type
/// has no typed reading. They recognise the `xsd` prefix as written by Salesforce, and the
/// typed ones (everything but [`as_str`](Self::as_str)) ignore leading and trailing XML
/// whitespace in the text, as the XML Schema types do. [`as_str`](Self::as_str) returns the
/// text exactly.
///
/// # JSON
///
/// The fields are the keys `@xsi:type`, `@xsi:nil` and `$text`, each left out when `None`. One
/// derived name serves both formats, so the keys are the names of the XML attributes and text.
///
/// # Reading attribute names
///
/// The XML reader gives an attribute's name without its prefix, so the field names `@xsi:type`
/// and `@xsi:nil` alone would match no attribute. The fields therefore also accept the keys
/// `@type` and `@nil`. A typed read of a document refuses an attribute named `type` or `nil`
/// that does not have the prefix `xsi`, as it refuses every attribute a type does not
/// declare, so the keys are those of `xsi:type` and `xsi:nil`. The writer always writes the
/// `xsi` prefix. A key that is none of these is refused.
///
/// # Building a value
///
/// [`string`](Self::string), [`boolean`](Self::boolean), [`int`](Self::int),
/// [`double`](Self::double), [`date`](Self::date) and [`date_time`](Self::date_time) each
/// return the value of one XML Schema type, written as an org writes it, and
/// [`nil`](Self::nil) returns the absent value. The struct is `#[non_exhaustive]`: a value of
/// another type, or one written another way, is built with [`new`](Self::new) and the `with_`
/// methods.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::xsi_value::XsiValue;
///
/// let value = XsiValue::boolean(false);
/// assert_eq!(value.xsi_type.as_deref(), Some("xsd:boolean"));
/// assert_eq!(value.as_bool(), Some(false));
/// assert_eq!(value.as_f64(), None);
///
/// assert_eq!(XsiValue::double(42.0).text.as_deref(), Some("42.0"));
/// assert!(XsiValue::nil().is_nil());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub struct XsiValue {
    /// The value of the `xsi:type` attribute, such as `xsd:string`.
    #[serde(rename = "@xsi:type", default, skip_serializing_if = "Option::is_none")]
    pub xsi_type: Option<String>,
    /// The value of the `xsi:nil` attribute, such as `true`.
    #[serde(rename = "@xsi:nil", default, skip_serializing_if = "Option::is_none")]
    pub xsi_nil: Option<String>,
    /// The text of the element.
    #[serde(rename = "$text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl<'de> Deserialize<'de> for XsiValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::struct_reader::deserialize(deserializer)
    }
}

/// Each attribute is read from the key of its field and from the key the XML reader gives,
/// which is the attribute's name without its prefix.
impl<'de> FromMap<'de> for XsiValue {
    const NAME: &'static str = "XsiValue";
    const FIELDS: &'static [&'static str] = &["@xsi:type", "@type", "@xsi:nil", "@nil", "$text"];

    fn from_map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        let (mut xsi_type, mut xsi_nil, mut text) = (None, None, None);
        while let Some(key) = map.next_key_seed(Keys(Self::FIELDS))? {
            match key {
                Some(0 | 1) => read_single(&mut xsi_type, "@xsi:type", &mut map)?,
                Some(2 | 3) => read_single(&mut xsi_nil, "@xsi:nil", &mut map)?,
                Some(4) => read_single(&mut text, "$text", &mut map)?,
                _ => skip_xml_markup_attribute(&mut map)?,
            }
        }
        Ok(Self {
            xsi_type: xsi_type.unwrap_or_default(),
            xsi_nil: xsi_nil.unwrap_or_default(),
            text: text.unwrap_or_default(),
        })
    }
}

impl XsiValue {
    /// Returns a value with no `xsi:type`, no `xsi:nil` and no text.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the absent value, `xsi:nil="true"` with no type and no text.
    #[must_use]
    pub fn nil() -> Self {
        Self::new().with_xsi_nil("true")
    }

    /// Returns the `xsd:string` value whose text is `text`.
    ///
    /// The empty string is the value with no text, which [`as_str`](Self::as_str) reads as
    /// the empty string.
    #[must_use]
    pub fn string(text: impl Into<String>) -> Self {
        let text = text.into();
        let value = Self::new().with_xsi_type(XSD_STRING);
        if text.is_empty() {
            value
        } else {
            value.with_text(text)
        }
    }

    /// Returns the `xsd:boolean` value `true` or `false`.
    #[must_use]
    pub fn boolean(value: bool) -> Self {
        Self::typed(XSD_BOOLEAN, if value { "true" } else { "false" })
    }

    /// Returns the `xsd:int` value of `value`.
    ///
    /// An org accepts this type for a number field and returns the number as `xsd:double`.
    #[must_use]
    pub fn int(value: i32) -> Self {
        Self::typed(XSD_INT, value.to_string())
    }

    /// Returns the `xsd:double` value of `value`.
    ///
    /// The text is the shortest decimal that reads back as `value`, with at least one digit
    /// after the point, as an org writes it: `42.0`, `12.5`. A number too large or too small
    /// for that is written with an exponent, and the values that are not numbers as XML Schema
    /// names them: `INF`, `-INF` and `NaN`.
    #[must_use]
    pub fn double(value: f64) -> Self {
        let text = if value.is_nan() {
            "NaN".to_owned()
        } else if value == f64::INFINITY {
            "INF".to_owned()
        } else if value == f64::NEG_INFINITY {
            "-INF".to_owned()
        } else {
            format!("{value:?}")
        };
        Self::typed(XSD_DOUBLE, text)
    }

    /// Returns the `xsd:date` value of `date`, written `YYYY-MM-DD`.
    #[must_use]
    pub fn date(date: Date) -> Self {
        Self::typed(XSD_DATE, date.to_string())
    }

    /// Returns the `xsd:dateTime` value of `instant`, written in UTC with milliseconds as an
    /// org writes it: `2026-01-31T12:30:00.000Z`. A part of `instant` finer than a millisecond
    /// is not written.
    #[must_use]
    pub fn date_time(instant: Timestamp) -> Self {
        Self::typed(
            XSD_DATE_TIME,
            instant.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
        )
    }

    /// Returns the value of type `xsi_type` whose text is `text`.
    fn typed(xsi_type: &str, text: impl Into<String>) -> Self {
        Self::new().with_xsi_type(xsi_type).with_text(text)
    }

    /// Sets the value of the `xsi:type` attribute, such as `xsd:string`.
    #[must_use]
    pub fn with_xsi_type(mut self, xsi_type: impl Into<String>) -> Self {
        self.xsi_type = Some(xsi_type.into());
        self
    }

    /// Sets the value of the `xsi:nil` attribute, such as `true`.
    #[must_use]
    pub fn with_xsi_nil(mut self, xsi_nil: impl Into<String>) -> Self {
        self.xsi_nil = Some(xsi_nil.into());
        self
    }

    /// Sets the text of the element.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Returns whether `xsi:nil` is `true` or `1`, the two true values of `xsd:boolean`.
    #[must_use]
    pub fn is_nil(&self) -> bool {
        matches!(self.xsi_nil.as_deref(), Some("true" | "1"))
    }

    /// Returns the text of a value whose type is `xsd:string`; an element with no text is the
    /// empty string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        self.text_of(XSD_STRING)
            .map(|text| text.unwrap_or_default())
    }

    /// Returns the value of a value whose type is `xsd:boolean`, or `None` when the type is
    /// another or the text is not `true`, `false`, `1` or `0`.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self.collapsed_text_of(XSD_BOOLEAN)? {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        }
    }

    /// Returns the number of a value whose type is `xsd:int`, or `None` when the type is
    /// another or the text is not an integer that fits.
    #[must_use]
    pub fn as_i32(&self) -> Option<i32> {
        self.collapsed_text_of(XSD_INT)?.parse().ok()
    }

    /// Returns the number of a value whose type is `xsd:double`, or `None` when the type is
    /// another or the text is not a number.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        self.collapsed_text_of(XSD_DOUBLE)?.parse().ok()
    }

    /// Returns the date of a value whose type is `xsd:date`, or `None` when the type is
    /// another or the text is not a date written `YYYY-MM-DD`.
    #[must_use]
    pub fn as_date(&self) -> Option<Date> {
        self.collapsed_text_of(XSD_DATE)?.parse().ok()
    }

    /// Returns the instant of a value whose type is `xsd:dateTime`, or `None` when the type is
    /// another or the text is not a date and time with an offset.
    #[must_use]
    pub fn as_timestamp(&self) -> Option<Timestamp> {
        self.collapsed_text_of(XSD_DATE_TIME)?.parse().ok()
    }

    /// Returns the text without its leading and trailing XML whitespace when the stated type
    /// is `stated`, and `None` when the type is another or the element has no text. The XML
    /// Schema types of the typed readings collapse that whitespace.
    fn collapsed_text_of(&self, stated: &str) -> Option<&str> {
        self.text_of(stated)?
            .map(|text| text.trim_matches([' ', '\t', '\n', '\r']))
    }

    /// Returns the text when the stated type is `stated`, and `None` otherwise.
    fn text_of(&self, stated: &str) -> Option<Option<&str>> {
        (self.xsi_type.as_deref() == Some(stated)).then_some(self.text.as_deref())
    }
}
