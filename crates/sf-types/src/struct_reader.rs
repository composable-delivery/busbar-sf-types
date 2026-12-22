//! The reading of a generated struct that holds a list or map field from the entries of a map.
//!
//! For each struct with a list or map field, the generator writes `impl Deserialize` as a
//! [`FromMap`] implementation that [`deserialize`] drives. Each field is held in a local slot
//! while the entries are read: an `Option<F>` for a field that one element or attribute gives,
//! and an [`Appendable`] collection for a list or map field. [`Keys`] maps each wire name to
//! its field index so `from_map` dispatches with an integer match:
//!
//! - [`read_single`] / [`read_single_as`] refuse a second occurrence of a single field with
//!   [`duplicate_field`](serde::de::Error::duplicate_field);
//! - [`append`] / [`append_as`] append the items of each occurrence to those already held, so
//!   the items of one list may be separated by other elements and the document is read in one
//!   pass without holding the events between them. The XML deserializer reads adjacent elements
//!   of one name as the value of one key, and the key comes up again for a later run of them.
//!   A JSON object has the key once, with an array.
//!
//! A key that no field declares is read and dropped with [`ignore`]. A required single field
//! that no entry gave is refused with [`missing_field`](serde::de::Error::missing_field) via
//! [`required`]; an optional or defaulted field takes its `Default`.
//!
//! The implementation reads a struct from a map, which every self-describing format gives, and
//! not from a sequence, which serde's derived implementation also accepts. No format writes
//! these structs as a sequence.
//!
//! Structs without any list or map field derive `serde::Deserialize` directly.
//!
//! The module is public because the generated code names it, and is hidden from the
//! documentation: it is no part of the API of the crate.

use serde::de::{
    Deserialize, DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, Visitor,
};
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

/// A struct that is read from the entries of a map.
pub trait FromMap<'de>: Sized {
    /// The name of the struct, which an error names.
    const NAME: &'static str;

    /// The names of the keys the struct reads, in the order of its fields.
    const FIELDS: &'static [&'static str];

    /// Reads the struct from the entries of `map`.
    ///
    /// # Errors
    ///
    /// Returns the error of the map, of a value, of a field that comes up twice that is not a
    /// list, or of a field that is required and does not come up.
    fn from_map<A: MapAccess<'de>>(map: A) -> Result<Self, A::Error>;
}

/// Reads a `T` from a deserializer by asking it for a struct and reading the map it gives.
///
/// # Errors
///
/// Returns the deserializer's error, or that of [`FromMap::from_map`].
pub fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: FromMap<'de>,
    D: Deserializer<'de>,
{
    deserializer.deserialize_struct(T::NAME, T::FIELDS, StructVisitor(PhantomData))
}

/// The visitor that reads a `T` from a map.
struct StructVisitor<T>(PhantomData<fn() -> T>);

impl<'de, T: FromMap<'de>> Visitor<'de> for StructVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "struct {}", T::NAME)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::from_map(map)
    }
}

/// The seed that reads a key and returns its index in the slice of field names, or `None` for
/// an undeclared key.
#[derive(Debug, Clone, Copy)]
pub struct Keys(pub &'static [&'static str]);

impl<'de> DeserializeSeed<'de> for Keys {
    type Value = Option<usize>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl<'de> Visitor<'de> for Keys {
    type Value = Option<usize>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Self::Value, E> {
        Ok(self.0.iter().position(|field| *field == name))
    }
}

/// Reads and drops the value of a key that no field declares.
///
/// # Errors
///
/// Returns the error of the map.
pub fn ignore<'de, A: MapAccess<'de>>(map: &mut A) -> Result<(), A::Error> {
    map.next_value::<IgnoredAny>().map(drop)
}

/// A way to read a value of type `F` that is not `F`'s own [`Deserialize`], in place of
/// serde's `deserialize_with`.
pub trait ReadAs<F> {
    /// Reads the value.
    ///
    /// # Errors
    ///
    /// Returns the error of the deserializer.
    fn read_as<'de, D: Deserializer<'de>>(deserializer: D) -> Result<F, D::Error>;
}

/// The seed that reads an `F` the way `R` does.
struct As<F, R>(PhantomData<fn() -> (F, R)>);

impl<'de, F, R: ReadAs<F>> DeserializeSeed<'de> for As<F, R> {
    type Value = F;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<F, D::Error> {
        R::read_as(deserializer)
    }
}

/// Reads an `F` the way `R` does: the function a derived struct names in
/// `#[serde(deserialize_with = "...")]`, as `deserialize_as::<R, _, _>`.
///
/// # Errors
///
/// Returns the error of the deserializer.
pub fn deserialize_as<'de, R, F, D>(deserializer: D) -> Result<F, D::Error>
where
    R: ReadAs<F>,
    D: Deserializer<'de>,
{
    R::read_as(deserializer)
}

/// Reads the value of a single-occurrence field into `slot`, refusing a second occurrence.
///
/// # Errors
///
/// Returns the error for a duplicate field if `slot` already holds a value, or the error of
/// the map.
pub fn read_single<'de, F, A>(
    slot: &mut Option<F>,
    name: &'static str,
    map: &mut A,
) -> Result<(), A::Error>
where
    A: MapAccess<'de>,
    F: Deserialize<'de>,
{
    if slot.is_some() {
        return Err(A::Error::duplicate_field(name));
    }
    *slot = Some(map.next_value()?);
    Ok(())
}

/// Reads the value of a single-occurrence field into `slot` the way `R` does, refusing a
/// second occurrence.
///
/// # Errors
///
/// Returns the error for a duplicate field if `slot` already holds a value, or the error of
/// the map.
pub fn read_single_as<'de, R, F, A>(
    slot: &mut Option<F>,
    name: &'static str,
    map: &mut A,
) -> Result<(), A::Error>
where
    A: MapAccess<'de>,
    R: ReadAs<F>,
{
    if slot.is_some() {
        return Err(A::Error::duplicate_field(name));
    }
    *slot = Some(map.next_value_seed(As::<F, R>(PhantomData))?);
    Ok(())
}

/// Unwraps the value of a required field, or returns a missing-field error.
///
/// The map is taken only to name the error type.
///
/// # Errors
///
/// Returns the error for a missing field when `slot` is `None`.
pub fn required<'de, F, A: MapAccess<'de>>(
    slot: Option<F>,
    name: &'static str,
    _map: &A,
) -> Result<F, A::Error> {
    slot.ok_or_else(|| A::Error::missing_field(name))
}

/// A field type that holds the items of a list, and takes the items of a later occurrence of
/// its key after those it holds.
pub trait Appendable: Default {
    /// Adds `more` after the items held.
    fn append(&mut self, more: Self);
}

impl<T> Appendable for Vec<T> {
    fn append(&mut self, more: Self) {
        self.extend(more);
    }
}

impl<V> Appendable for BTreeMap<String, V> {
    fn append(&mut self, more: Self) {
        self.extend(more);
    }
}

/// An optional list is `None` until an occurrence has items, or is the value `None`.
impl<C: Appendable> Appendable for Option<C> {
    fn append(&mut self, more: Self) {
        if let Some(more) = more {
            self.get_or_insert_default().append(more);
        }
    }
}

/// Reads the next entry of a list or map field and appends its items to `slot`.
///
/// # Errors
///
/// Returns the error of the map.
pub fn append<'de, F, A>(slot: &mut F, map: &mut A) -> Result<(), A::Error>
where
    A: MapAccess<'de>,
    F: Appendable + Deserialize<'de>,
{
    slot.append(map.next_value()?);
    Ok(())
}

/// Reads the next entry of a list or map field the way `R` does and appends its items to
/// `slot`.
///
/// # Errors
///
/// Returns the error of the map.
pub fn append_as<'de, R, F, A>(slot: &mut F, map: &mut A) -> Result<(), A::Error>
where
    A: MapAccess<'de>,
    F: Appendable,
    R: ReadAs<F>,
{
    slot.append(map.next_value_seed(As::<F, R>(PhantomData))?);
    Ok(())
}
