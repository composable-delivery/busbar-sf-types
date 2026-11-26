//! Reading a list of enum values from elements that each hold the text of one value.
//!
//! Salesforce writes a list of enum values as repeated elements, such as
//! `<aggregateTypes>Sum</aggregateTypes><aggregateTypes>Average</aggregateTypes>`.
//! [`from_text`] is the `deserialize_with` function of the list fields of a generated enum:
//! each item is read as the text of its element, the way a field that is a single enum is, and
//! is not trimmed. A declared text is its variant, any other text that is not blank is the
//! enum's catch-all variant holding the text exactly, and blank text is an error.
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

/// A field type [`from_text`] reads: `Vec<T>`, or `Option<Vec<T>>` for a list that is `None`
/// when no element is present.
pub trait EnumList: Sized {
    /// The type of one item.
    type Item: DeserializeOwned;

    /// Returns the field value that holds `items`.
    fn from_items(items: Vec<Self::Item>) -> Self;
}

impl<T: DeserializeOwned> EnumList for Vec<T> {
    type Item = T;

    fn from_items(items: Vec<T>) -> Self {
        items
    }
}

impl<T: DeserializeOwned> EnumList for Option<Vec<T>> {
    type Item = T;

    fn from_items(items: Vec<T>) -> Self {
        Some(items)
    }
}

/// Reads a list of `T` from elements whose text is each a value of `T`.
///
/// `L` is `Vec<T>` or `Option<Vec<T>>`, and `T` is a generated enum, an
/// [`OpenEnum`](crate::open_enum::OpenEnum); the generated types name this function in
/// `#[serde(deserialize_with = "...")]` on their fields of those types. A JSON array of strings
/// is read the same way. Each item is read from a string that this function owns, so `T` is
/// [`DeserializeOwned`]: a type that borrows from its input is refused when the code is
/// compiled.
///
/// # Errors
///
/// Returns the error `T` gives for an item's text, which for a generated enum is an item that
/// is not declared and is empty or only whitespace.
pub fn from_text<'de, D, L>(deserializer: D) -> Result<L, D::Error>
where
    D: Deserializer<'de>,
    L: EnumList,
{
    Vec::<Text>::deserialize(deserializer)?
        .into_iter()
        .map(|Text(text)| L::Item::deserialize(text.into_deserializer()))
        .collect::<Result<Vec<_>, _>>()
        .map(L::from_items)
}
