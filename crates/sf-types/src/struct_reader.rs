//! The reading of a generated struct from the entries of a map.
//!
//! For each struct, the generator writes `impl Deserialize` as a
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
//! A key that no field declares is refused with
//! [`unknown_field`](serde::de::Error::unknown_field), in XML and in JSON alike, so no read
//! drops a value. The one exception is an XML namespace declaration or `xsi` attribute, which
//! is markup of the document: the check of a document against its type accepts no other
//! undeclared attribute, and the read that follows it, run by `reading_checked_xml`, reads
//! past those with [`skip_xml_markup_attribute`]. A required
//! single field that no entry gave is refused with
//! [`missing_field`](serde::de::Error::missing_field) via [`required`]; an optional or
//! defaulted field takes its `Default`.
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
use std::cell::Cell;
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

/// The seed that reads a key and returns its index in the slice of field names. A key that
/// no field declares is refused with [`unknown_field`](serde::de::Error::unknown_field),
/// except that a read of a checked XML document gives `None` for an attribute's key, which
/// is then markup of the document.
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
        match self.0.iter().position(|field| *field == name) {
            Some(index) => Ok(Some(index)),
            None if name.starts_with('@') && READS_CHECKED_XML.get() => Ok(None),
            None => Err(E::unknown_field(name, self.0)),
        }
    }
}

thread_local! {
    /// Whether the read in progress on this thread is one [`reading_checked_xml`] runs.
    static READS_CHECKED_XML: Cell<bool> = const { Cell::new(false) };
}

/// Runs `read`, a typed read of an XML document whose attributes the check of the document
/// against its type has accepted, and returns what it returns.
///
/// The attributes that check accepts and no field declares are the namespace declarations
/// and the attributes with the prefix `xsi`: markup of the document, which holds nothing of
/// the component. The XML deserializer gives each as a key that begins with `@`, without its
/// prefix, so the key alone does not tell `xsi:type` from an undeclared `type`. During
/// `read`, [`Keys`] therefore gives `None` for a key that begins with `@` and that no field
/// declares, where any other read refuses it.
pub(crate) fn reading_checked_xml<T>(read: impl FnOnce() -> T) -> T {
    /// Restores the flag when the read returns or unwinds.
    struct Restore(bool);

    impl Drop for Restore {
        fn drop(&mut self) {
            READS_CHECKED_XML.set(self.0);
        }
    }

    let _restore = Restore(READS_CHECKED_XML.replace(true));
    read()
}

/// Reads and drops the value of an XML markup attribute that no field declares: the value of
/// a key for which [`Keys`] gives `None`.
///
/// # Errors
///
/// Returns the error of the map.
pub fn skip_xml_markup_attribute<'de, A: MapAccess<'de>>(map: &mut A) -> Result<(), A::Error> {
    map.next_value::<IgnoredAny>().map(drop)
}

/// A record of many fields, read by assigning each entry of a map to its field.
///
/// serde's derived implementation holds each field in a `let` of its own, and each `let`
/// opens a scope inside the one before. For a record of over a thousand fields, a crate that
/// deserializes it in a build with debug information overflows the stack of `rustc` while it
/// writes those scopes. The generator implements this trait for such a record instead.
pub trait ReadFields<'de>: Sized {
    /// The name of the struct, which an error names.
    const NAME: &'static str;

    /// The names of the keys the struct reads, in the order of its fields.
    const FIELDS: &'static [&'static str];

    /// The indexes in [`FIELDS`](Self::FIELDS) of the keys that must come up.
    const REQUIRED: &'static [usize];

    /// The struct before any entry is read. A required field holds a placeholder, which no
    /// read returns.
    fn unset() -> Self;

    /// Reads the value of the entry of the field at `index`.
    ///
    /// # Errors
    ///
    /// Returns the error of the map.
    fn read_field<A: MapAccess<'de>>(&mut self, index: usize, map: &mut A) -> Result<(), A::Error>;
}

/// Reads a record from a map as serde's derived implementation does: a key of no field is
/// ignored, and a field that comes up twice, or a required one that does not come up, is
/// refused.
///
/// # Errors
///
/// Returns the deserializer's error, or that of a duplicate or a missing field.
pub fn deserialize_fields<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: ReadFields<'de>,
    D: Deserializer<'de>,
{
    deserializer.deserialize_struct(T::NAME, T::FIELDS, FieldsVisitor(PhantomData))
}

/// The visitor that reads a `T` from a map.
struct FieldsVisitor<T>(PhantomData<fn() -> T>);

impl<'de, T: ReadFields<'de>> Visitor<'de> for FieldsVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "struct {}", T::NAME)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<T, A::Error> {
        let mut record = T::unset();
        let mut seen = vec![false; T::FIELDS.len()];
        while let Some(index) = map.next_key_seed(FieldKey::<T>(PhantomData))? {
            let Some(index) = index else {
                map.next_value::<IgnoredAny>()?;
                continue;
            };
            if std::mem::replace(&mut seen[index], true) {
                return Err(A::Error::duplicate_field(T::FIELDS[index]));
            }
            record.read_field(index, &mut map)?;
        }
        match T::REQUIRED.iter().find(|&&index| !seen[index]) {
            Some(&index) => Err(A::Error::missing_field(T::FIELDS[index])),
            None => Ok(record),
        }
    }
}

/// The seed that reads a key of a `T` and returns the index of its field.
struct FieldKey<T>(PhantomData<fn() -> T>);

impl<'de, T: ReadFields<'de>> DeserializeSeed<'de> for FieldKey<T> {
    type Value = Option<usize>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl<'de, T: ReadFields<'de>> Visitor<'de> for FieldKey<T> {
    type Value = Option<usize>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Self::Value, E> {
        Ok(T::FIELDS.iter().position(|field| *field == name))
    }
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
