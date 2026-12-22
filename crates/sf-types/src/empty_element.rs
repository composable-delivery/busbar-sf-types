//! Reading an optional enum, number, decimal or boolean from an element that holds no value.
//!
//! Salesforce writes an empty element, such as `<gender></gender>`, for some absent optional
//! values. The XML deserializer offers that element to the value's type, which refuses it.
//! [`none_if_empty`] and [`NoneIfEmpty`] are the ways the generated types read those fields:
//! an element that is empty or only whitespace is `None`, and any other content is read
//! exactly as it is without them.

use crate::struct_reader::ReadAs;
use serde::de::{Deserialize, DeserializeOwned, Deserializer, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;
use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;

/// Reads `Some(value)` from an element with a value and `None` from an element that is empty
/// or holds only whitespace.
///
/// A value the format marks as absent, such as JSON `null`, is `None`. An element with content
/// that is not a valid `T` is an error. `T` is a generated enum (a
/// [`DeclaredEnum`](crate::declared_enum::DeclaredEnum), for which text that is not blank
/// and not a declared value is such content), a number, a [`Decimal`](crate::Decimal) or a
/// boolean; generated types without list fields use `#[serde(deserialize_with = ...)]` with
/// this function, and generated types with list fields read through [`NoneIfEmpty`].
///
/// # Errors
///
/// Returns the deserializer's error when the element holds content that is not a valid `T`.
pub(crate) fn none_if_empty<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserializer.deserialize_option(OptionProbe {
        marker: PhantomData,
    })
}

/// The way an optional enum, number, decimal or boolean is read by a generated `FromMap`
/// implementation: `Some(value)` from an element with a value, and `None` from one that is
/// empty or holds only whitespace.
// A single-feature build may contain only derived structs calling `none_if_empty`.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct NoneIfEmpty;

impl<T: DeserializeOwned> ReadAs<Option<T>> for NoneIfEmpty {
    fn read_as<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
        none_if_empty(deserializer)
    }
}

/// Reads an optional `T`: an absent value (JSON `null`, or an XML element the deserializer
/// reports as absent) is `None`, and a present value is read through a [`Probe`].
struct OptionProbe<T> {
    marker: PhantomData<T>,
}

impl<'de, T: Deserialize<'de>> Visitor<'de> for OptionProbe<T> {
    type Value = Option<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an optional value")
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        let empty = Cell::new(false);
        match T::deserialize(Probe {
            inner: deserializer,
            empty: &empty,
        }) {
            Ok(value) => Ok(Some(value)),
            Err(_) if empty.get() => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// A deserializer that reads the way `inner` does and records, in `empty`, that the text it
/// was asked to read as a number, a boolean or an enum was empty.
struct Probe<'e, D> {
    inner: D,
    empty: &'e Cell<bool>,
}

/// Defines the `Deserializer` methods that read a number or a boolean through [`Spy`].
macro_rules! spied {
    ($($method:ident)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
                self.inner.$method(Spy { visitor, empty: self.empty })
            }
        )*
    };
}

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Probe<'_, D> {
    type Error = D::Error;

    spied! {
        deserialize_bool
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64
        deserialize_f32 deserialize_f64
        deserialize_str deserialize_string
    }

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.inner.deserialize_any(visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner.deserialize_str(EnumSpy {
            visitor,
            empty: self.empty,
        })
    }

    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }

    forward_to_deserialize_any! {
        i128 u128 char bytes byte_buf option unit unit_struct newtype_struct seq
        tuple tuple_struct map struct identifier ignored_any
    }
}

/// Passes what the deserializer read to `visitor`, except text that is empty, which it records.
///
/// A number or a boolean that the deserializer cannot parse arrives as text.
struct Spy<'e, V> {
    visitor: V,
    empty: &'e Cell<bool>,
}

impl<'de, V: Visitor<'de>> Visitor<'de> for Spy<'_, V> {
    type Value = V::Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.visitor.expecting(formatter)
    }

    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Self::Value, E> {
        self.visitor.visit_bool(value)
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Self::Value, E> {
        self.visitor.visit_i64(value)
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Self::Value, E> {
        self.visitor.visit_u64(value)
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Self::Value, E> {
        self.visitor.visit_f64(value)
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Self::Value, E> {
        if text.trim().is_empty() {
            self.empty.set(true);
            return Err(E::custom("the element is empty"));
        }
        self.visitor.visit_str(text)
    }
}

/// Reads the text of an element as the variant of an enum, except text that is empty, which it
/// records.
struct EnumSpy<'e, V> {
    visitor: V,
    empty: &'e Cell<bool>,
}

impl<'de, V: Visitor<'de>> Visitor<'de> for EnumSpy<'_, V> {
    type Value = V::Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.visitor.expecting(formatter)
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Self::Value, E> {
        if text.trim().is_empty() {
            self.empty.set(true);
            return Err(E::custom("the element is empty"));
        }
        self.visitor.visit_enum(text.into_deserializer())
    }
}
