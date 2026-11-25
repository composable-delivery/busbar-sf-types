//! Reading a list of enum values from elements that each hold the text of one value.
//!
//! Salesforce writes a list of enum values as repeated elements, such as
//! `<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>`. For an enum
//! that is an item of a sequence, the XML deserializer offers the element's name as the
//! variant, so the derived implementation refuses the document. [`from_text`] and
//! [`optional_from_text`] are the `deserialize_with` functions of the list fields of an enum:
//! each item is read as the text of its element, the way a field that is a single enum is, and
//! is not trimmed.
//!
//! Writing and the JSON form need no function: a list of enums is written as one element per
//! item and is a JSON array of strings without them.

use serde::de::{Deserialize, DeserializeOwned, Deserializer, IntoDeserializer};

/// The text of one element, read as a string.
struct Text(String);

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self)
    }
}

/// Reads a list of `T` from elements whose text is each a value of `T`.
///
/// `T` is a generated enum, an [`OpenEnum`](crate::open_enum::OpenEnum); the generated types
/// name this function in `#[serde(deserialize_with = "...")]` on their fields of type
/// `Vec<T>`. A JSON array of strings is read the same way. Each item is read from a string
/// that this function owns, so `T` is [`DeserializeOwned`]: a type that borrows from its input
/// is refused when the code is compiled.
///
/// # Errors
///
/// Returns the error `T` gives for an item's text, which for a generated enum is an item that
/// is not declared and is empty or only whitespace.
///
/// # Examples
///
/// ```compile_fail
/// use busbar_sf_types::enum_list::from_text;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Name<'a>(&'a str);
///
/// fn read<'de, D: serde::Deserializer<'de>>(deserializer: D) {
///     let _ = from_text::<D, Name<'de>>(deserializer);
/// }
/// ```
pub fn from_text<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    Vec::<Text>::deserialize(deserializer)?
        .into_iter()
        .map(|Text(text)| T::deserialize(text.into_deserializer()))
        .collect()
}

/// Reads `Some(list)` of `T` from elements whose text is each a value of `T`.
///
/// The `deserialize_with` function of a field of type `Option<Vec<T>>`, which is `None` when no
/// element is present. See [`from_text`].
///
/// # Errors
///
/// Returns the error `T` gives for an item's text, which for a generated enum is an item that
/// is not declared and is empty or only whitespace.
pub fn optional_from_text<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    from_text(deserializer).map(Some)
}
