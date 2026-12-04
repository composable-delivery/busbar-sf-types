//! [`DeclaredEnum`]: an enum that holds exactly the values a declaration lists.
//!
//! Every enum this crate generates from a union of string literals has one unit variant per
//! declared value and no other variant, so a `match` on it names every value there is.
//!
//! | Direction | Declared text | Any other text |
//! |---|---|---|
//! | read, XML and JSON | its variant | an error that holds the text and lists the declared values |
//! | written | the declared text | not representable |
//!
//! A declared value is matched exactly, so text with padding around a declared value is not
//! that value. The JSON Schema of the enum is `{"type": "string", "enum": [<declared>]}`.
//!
//! The declared values are those of the Salesforce API version the crate was generated for
//! ([`API_VERSION`](crate::API_VERSION)). Text that a later version declares is not a value
//! of these types.
//!
//! The generated `Serialize`, `Deserialize` and `JsonSchema` implementations of these enums
//! are written through the trait.
//!
//! # Examples
//!
//! ```
//! use busbar_sf_types::declared_enum::DeclaredEnum;
//!
//! #[derive(Debug, PartialEq)]
//! enum Mode {
//!     Fast,
//!     Slow,
//! }
//!
//! impl DeclaredEnum for Mode {
//!     const DECLARED: &'static [&'static str] = &["fast", "slow"];
//!
//!     fn declared(text: &str) -> Option<Self> {
//!         match text {
//!             "fast" => Some(Self::Fast),
//!             "slow" => Some(Self::Slow),
//!             _ => None,
//!         }
//!     }
//!
//!     fn as_str(&self) -> &'static str {
//!         match self {
//!             Self::Fast => "fast",
//!             Self::Slow => "slow",
//!         }
//!     }
//! }
//!
//! assert_eq!(Mode::declared("fast"), Some(Mode::Fast));
//! assert_eq!(Mode::declared("warp"), None);
//! assert_eq!(Mode::Slow.as_str(), "slow");
//! ```

use serde::de::{self, Deserializer, Visitor};
use serde::Serializer;
use std::any;
use std::fmt;
use std::marker::PhantomData;

/// An enum with one variant for each value a declaration lists, and no other.
///
/// Every generated enum implements it.
pub trait DeclaredEnum: Sized {
    /// The wire text of each declared value, in declaration order.
    const DECLARED: &'static [&'static str];

    /// Returns the value whose wire text is `text`, compared exactly, or `None` when the
    /// declaration lists no such value.
    fn declared(text: &str) -> Option<Self>;

    /// Returns the value's wire text, a member of [`DECLARED`](Self::DECLARED).
    fn as_str(&self) -> &'static str;
}

/// Writes `value` as its wire text.
///
/// # Errors
///
/// Returns the serializer's error when it cannot write a string.
pub(crate) fn serialize<T: DeclaredEnum, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(value.as_str())
}

/// Reads a `T` from text that is one of its declared values.
///
/// The deserializer is asked for a string, so the XML deserializer offers the text of the
/// element or attribute, and a JSON value that is not a string is refused.
///
/// # Errors
///
/// Returns the deserializer's error when the value is not text, and an unknown-variant error
/// that holds the text and lists [`DeclaredEnum::DECLARED`] when the text is not declared.
pub(crate) fn deserialize<'de, T: DeclaredEnum, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    deserializer.deserialize_str(WireText(PhantomData))
}

/// Reads the text of a `T`.
struct WireText<T>(PhantomData<fn() -> T>);

impl<T: DeclaredEnum> Visitor<'_> for WireText<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "one of the declared values of `{}`",
            any::type_name::<T>()
        )
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<T, E> {
        T::declared(text).ok_or_else(|| E::unknown_variant(text, T::DECLARED))
    }
}

/// The JSON Schema of `T`: a string that is one of the declared values, which is what
/// [`deserialize`] accepts; and `description` when there is one.
#[cfg(feature = "schemars")]
#[must_use]
pub(crate) fn json_schema<T: DeclaredEnum>(description: Option<&str>) -> schemars::Schema {
    let mut schema = schemars::json_schema!({ "type": "string", "enum": T::DECLARED });
    if let Some(description) = description {
        schema.insert("description".to_owned(), description.into());
    }
    schema
}
