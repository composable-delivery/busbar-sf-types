//! Reading an optional [`XsiValue`] from an element that carries `xsi:nil="true"`.
//!
//! The XML reader gives `None` for an optional field whose element has `xsi:nil="true"`, which
//! drops the element. [`SomeXsiValue`] is the way the `Option<XsiValue>` fields of generated
//! types are read: the element is read as an [`XsiValue`] with its `xsi:nil` attribute, and the
//! field is `None` only when the element is absent.

use crate::struct_reader::ReadAs;
use crate::xsi_value::XsiValue;
use serde::{Deserialize, Deserializer};

/// The way an optional [`XsiValue`] is read: `Some(value)` from an element, including one with
/// `xsi:nil="true"`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SomeXsiValue;

impl ReadAs<Option<XsiValue>> for SomeXsiValue {
    fn read_as<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<XsiValue>, D::Error> {
        XsiValue::deserialize(deserializer).map(Some)
    }
}
