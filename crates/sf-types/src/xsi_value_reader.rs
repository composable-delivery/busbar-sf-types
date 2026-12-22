//! Reading an optional [`XsiValue`] from an element that carries `xsi:nil="true"`.
//!
//! The XML reader gives `None` for an optional field whose element has `xsi:nil="true"`, which
//! drops the element. [`some`] and [`SomeXsiValue`] are the ways the `Option<XsiValue>` fields
//! of generated types are read: the element is read as an [`XsiValue`] with its `xsi:nil`
//! attribute, and the field is `None` only when the element is absent.

use crate::struct_reader::ReadAs;
use crate::xsi_value::XsiValue;
use serde::{Deserialize, Deserializer};

/// Reads an optional [`XsiValue`] as `Some(value)` from an element, including one with
/// `xsi:nil="true"`.
///
/// # Errors
///
/// Returns the deserializer's error when the element is not a valid [`XsiValue`].
pub(crate) fn some<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<XsiValue>, D::Error> {
    XsiValue::deserialize(deserializer).map(Some)
}

/// The way an optional [`XsiValue`] is read by a generated `FromMap` implementation:
/// `Some(value)` from an element, including one with `xsi:nil="true"`.
// A single-feature build may contain only derived structs calling `some`.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct SomeXsiValue;

impl ReadAs<Option<XsiValue>> for SomeXsiValue {
    fn read_as<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<XsiValue>, D::Error> {
        some(deserializer)
    }
}
