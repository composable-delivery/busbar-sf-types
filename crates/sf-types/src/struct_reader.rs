//! The reading of a generated struct from the entries of a map.
//!
//! The generator writes `impl Deserialize` for each struct of the crate, as a [`FromMap`]
//! implementation that [`deserialize`] drives. Each field is held in a slot while the entries
//! are read: a [`Single`] for a field that one element or attribute gives, a [`List`] for a
//! field that is a list. A key is read as many times as it comes up:
//!
//! - a [`Single`] refused the second time, as serde's derived implementation refuses it, with
//!   the error of [`duplicate_field`](serde::de::Error::duplicate_field);
//! - a [`List`] appends the items of each occurrence to those it holds, so the items of one
//!   list may be separated by other elements and the document is read in one pass, without
//!   holding the events between them. The XML deserializer reads the adjacent elements of one
//!   name as the value of one key, and the key comes up again for a later run of them. A
//!   JSON object has the key once, with an array.
//!
//! A key that no field declares is read and dropped. A field that no entry gave is its
//! `Default` when it has one, and is otherwise refused with the error of
//! [`missing_field`](serde::de::Error::missing_field).
//!
//! The implementation reads a struct from a map, which every self-describing format gives, and
//! not from a sequence, which serde's derived implementation also accepts. No format writes
//! these structs as a sequence.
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

/// A key of a map, as the struct that reads it sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A key that is the name of a field.
    Declared(&'static str),
    /// Any other key.
    Undeclared,
}

/// The seed that reads a key and finds it among the names of the fields.
#[derive(Debug, Clone, Copy)]
pub struct Keys(pub &'static [&'static str]);

impl<'de> DeserializeSeed<'de> for Keys {
    type Value = Key;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Key, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl<'de> Visitor<'de> for Keys {
    type Value = Key;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Key, E> {
        Ok(self
            .0
            .iter()
            .copied()
            .find(|field| *field == name)
            .map_or(Key::Undeclared, Key::Declared))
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

/// Reads and drops every entry of `map`, for a struct with no field.
///
/// # Errors
///
/// Returns the error of the map.
pub fn ignore_entries<'de, A: MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map.next_key::<IgnoredAny>()?.is_some() {
        ignore(&mut map)?;
    }
    Ok(())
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

/// The slot of a field that one entry gives.
#[derive(Debug)]
pub struct Single<F> {
    name: &'static str,
    value: Option<F>,
}

impl<F> Single<F> {
    /// An empty slot for the field with the serde name `name`.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self { name, value: None }
    }

    /// Reads the value of the next entry into the slot.
    ///
    /// # Errors
    ///
    /// Returns the error for a field that comes up twice, or the error of the map.
    pub fn read<'de, A>(&mut self, map: &mut A) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
        F: Deserialize<'de>,
    {
        self.unseen::<A::Error>()?;
        self.value = Some(map.next_value()?);
        Ok(())
    }

    /// Reads the value of the next entry into the slot the way `R` does.
    ///
    /// # Errors
    ///
    /// Returns the error for a field that comes up twice, or the error of the map.
    pub fn read_as<'de, R, A>(&mut self, map: &mut A) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
        R: ReadAs<F>,
    {
        self.unseen::<A::Error>()?;
        self.value = Some(map.next_value_seed(As::<F, R>(PhantomData))?);
        Ok(())
    }

    fn unseen<E: Error>(&self) -> Result<(), E> {
        match self.value {
            Some(_) => Err(E::duplicate_field(self.name)),
            None => Ok(()),
        }
    }

    /// The value of the field, which the entries had to give.
    ///
    /// The map is taken only to name the error type.
    ///
    /// # Errors
    ///
    /// Returns the error for a missing field when no entry gave the field.
    pub fn required<'de, A: MapAccess<'de>>(self, _map: &A) -> Result<F, A::Error> {
        let name = self.name;
        self.value.ok_or_else(|| A::Error::missing_field(name))
    }

    /// The value of the field, or its `Default` when no entry gave it.
    pub fn or_default(self) -> F
    where
        F: Default,
    {
        self.value.unwrap_or_default()
    }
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

/// The slot of a field that is a list: the items of every entry of its key, in the order the
/// entries come.
#[derive(Debug)]
pub struct List<F>(F);

impl<F: Appendable> List<F> {
    /// An empty slot.
    #[must_use]
    pub fn new() -> Self {
        Self(F::default())
    }

    /// Reads the value of the next entry and appends its items.
    ///
    /// # Errors
    ///
    /// Returns the error of the map.
    pub fn read<'de, A>(&mut self, map: &mut A) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
        F: Deserialize<'de>,
    {
        self.0.append(map.next_value()?);
        Ok(())
    }

    /// Reads the value of the next entry the way `R` does and appends its items.
    ///
    /// # Errors
    ///
    /// Returns the error of the map.
    pub fn read_as<'de, R, A>(&mut self, map: &mut A) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
        R: ReadAs<F>,
    {
        self.0.append(map.next_value_seed(As::<F, R>(PhantomData))?);
        Ok(())
    }

    /// The items held, which are none when no entry came.
    #[must_use]
    pub fn finish(self) -> F {
        self.0
    }
}

impl<F: Appendable> Default for List<F> {
    fn default() -> Self {
        Self::new()
    }
}
