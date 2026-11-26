//! [`OpenEnum`]: an enum of the values a declaration lists that also holds any other value's
//! text.
//!
//! Every enum this crate generates from a union of string literals is `#[non_exhaustive]` and
//! has, after one unit variant per declared value, a variant that holds the text of a value
//! the declaration does not list, such as a value a later Salesforce release added. That
//! variant is named `Other`, or `Undeclared` when a declared value is named `Other` (then
//! `Undeclared2`, `Undeclared3` and so on, should those be declared too).
//!
//! | Direction | Declared text | Other non-blank text | Empty or whitespace-only text |
//! |---|---|---|---|
//! | read, XML and JSON | its variant | the catch-all variant, with the text exactly | an error |
//! | written | the declared text | the text the catch-all holds | never produced by a read |
//!
//! A declared value is matched exactly, so text with padding around a declared value is not
//! that value. The JSON Schema of the enum lists the declared values and accepts any string:
//! `{"anyOf": [{"type": "string", "enum": [<declared>]}, {"type": "string"}]}`.
//!
//! Empty text is an error rather than a value so that an optional field of such an enum
//! reads an empty element as `None`.
//!
//! The generated `Serialize`, `Deserialize` and `JsonSchema` implementations of these enums
//! are written through the trait, so a caller uses [`OpenEnum::from_wire`] and
//! [`OpenEnum::as_str`] and does not call a function of this module.
//!
//! # Examples
//!
//! ```
//! use busbar_sf_types::open_enum::OpenEnum;
//!
//! #[derive(Debug, PartialEq)]
//! enum Mode {
//!     Fast,
//!     Other(String),
//! }
//!
//! impl OpenEnum for Mode {
//!     const DECLARED: &'static [&'static str] = &["fast"];
//!
//!     fn declared(text: &str) -> Option<Self> {
//!         match text {
//!             "fast" => Some(Self::Fast),
//!             _ => None,
//!         }
//!     }
//!
//!     fn undeclared(text: String) -> Self {
//!         Self::Other(text)
//!     }
//!
//!     fn as_str(&self) -> &str {
//!         match self {
//!             Self::Fast => "fast",
//!             Self::Other(text) => text,
//!         }
//!     }
//! }
//!
//! assert_eq!(Mode::from_wire("fast"), Mode::Fast);
//! assert_eq!(Mode::from_wire("warp"), Mode::Other("warp".to_owned()));
//! assert_eq!(Mode::from_wire("warp").as_str(), "warp");
//! ```

use serde::de::{self, Deserializer, Unexpected, Visitor};
use serde::Serializer;
use std::any;
use std::fmt;
use std::marker::PhantomData;

/// An enum of declared values with one more variant that holds the text of any other value.
///
/// Every generated enum implements it. A read gives the declared variant for a declared text
/// and the catch-all variant only for text that is not declared, so two read values are equal
/// exactly when their texts are.
pub trait OpenEnum: Sized {
    /// The wire text of each declared value, in declaration order.
    const DECLARED: &'static [&'static str];

    /// Returns the declared value whose wire text is `text`, compared exactly, or `None`.
    fn declared(text: &str) -> Option<Self>;

    /// Returns the catch-all variant holding `text`.
    ///
    /// It does not check `text`: [`from_wire`](Self::from_wire) is the constructor that gives
    /// a declared text its declared variant.
    fn undeclared(text: String) -> Self;

    /// Returns the value's wire text: a declared value's text, or the text the catch-all
    /// variant holds.
    fn as_str(&self) -> &str;

    /// Returns the value a read of `text` gives: the declared value whose wire text is `text`,
    /// or the catch-all variant holding `text`.
    ///
    /// Unlike a read, it does not refuse empty text.
    #[must_use]
    fn from_wire(text: &str) -> Self {
        Self::declared(text).unwrap_or_else(|| Self::undeclared(text.to_owned()))
    }
}

/// Writes `value` as its wire text.
///
/// # Errors
///
/// Returns the serializer's error when it cannot write a string.
pub(crate) fn serialize<T: OpenEnum, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(value.as_str())
}

/// Reads a `T` from text: the declared value of that text, else the catch-all variant holding
/// the text exactly.
///
/// The deserializer is asked for a string, so the XML deserializer offers the text of the
/// element or attribute, and a JSON value that is not a string is refused.
///
/// # Errors
///
/// Returns the deserializer's error when the value is not text, and an invalid-value error
/// when the text is not declared and is empty or only whitespace.
pub(crate) fn deserialize<'de, T: OpenEnum, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    deserializer.deserialize_str(WireText(PhantomData))
}

/// Reads the text of a `T`.
struct WireText<T>(PhantomData<fn() -> T>);

impl<T: OpenEnum> WireText<T> {
    /// The error for `text`, which is not declared and is blank.
    fn blank<E: de::Error>(&self, text: &str) -> E {
        E::invalid_value(Unexpected::Str(text), self)
    }
}

impl<T: OpenEnum> Visitor<'_> for WireText<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a value of `{}`: one of its declared values or other text that is not blank",
            any::type_name::<T>()
        )
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<T, E> {
        if let Some(value) = T::declared(text) {
            return Ok(value);
        }
        if text.trim().is_empty() {
            return Err(self.blank(text));
        }
        Ok(T::undeclared(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<T, E> {
        if let Some(value) = T::declared(&text) {
            return Ok(value);
        }
        if text.trim().is_empty() {
            return Err(self.blank(&text));
        }
        Ok(T::undeclared(text))
    }
}

/// The JSON Schema of `T`: a declared value, or any string that holds a character other than
/// whitespace, which is what [`deserialize`] accepts; and `description` when there is one.
#[cfg(feature = "schemars")]
#[must_use]
pub(crate) fn json_schema<T: OpenEnum>(description: Option<&str>) -> schemars::Schema {
    let mut schema = schemars::json_schema!({
        "anyOf": [
            { "type": "string", "enum": T::DECLARED },
            { "type": "string", "pattern": "\\S" },
        ]
    });
    if let Some(description) = description {
        schema.insert("description".to_owned(), description.into());
    }
    schema
}
