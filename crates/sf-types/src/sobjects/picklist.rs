//! [`ListedValue`], [`Picklist`] and [`Unlisted`]: a restricted picklist's value, split by
//! direction.

use std::fmt;
use std::hash::Hash;
use std::marker::PhantomData;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// One listed value of a restricted picklist field, as a closed generated enum, such as
/// `ScratchOrgInfoEditionValue`.
///
/// The enum has one unit variant per value the describe lists, each with its wire text as a
/// `#[serde(rename)]`, and **no** other variant: a value of it is always one Salesforce
/// listed. It is what a `New<Object>` field holds, so a create body never carries an
/// unlisted value. A record field holds a [`Picklist`] of it instead, which also keeps text
/// a newer release added.
///
/// | Side | Field type | Reads | Writes | JSON Schema |
/// |---|---|---|---|---|
/// | sent (`New<Object>`) | `V` | a listed value, else an error | a listed value | `{"type": "string", "enum": [<listed>]}` |
/// | read (record) | [`Picklist<V>`] | any text, never failing | the text read | `{"anyOf": [{"type": "string", "enum": [<listed>]}, {"type": "string"}]}` |
///
/// A value enum has no variant for unlisted text: tolerance on the read side is
/// [`Picklist`]'s alone.
///
/// The derived serde form reads the value's text and, in self-describing formats, serde's
/// single-key map form of the same listed value, and nothing else.
///
/// # Examples
///
/// The enum `sf-typegen` emits for `ScratchOrgInfo.Status`:
///
/// ```
/// use busbar_sf_types::sobjects::ListedValue;
///
/// #[derive(
///     Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
///     serde::Serialize, serde::Deserialize,
/// )]
/// #[non_exhaustive]
/// pub enum ScratchOrgInfoStatusValue {
///     #[serde(rename = "New")]
///     New,
///     #[serde(rename = "Active")]
///     Active,
/// }
///
/// impl ListedValue for ScratchOrgInfoStatusValue {
///     const LISTED: &'static [Self] = &[Self::New, Self::Active];
///
///     fn as_str(self) -> &'static str {
///         match self {
///             Self::New => "New",
///             Self::Active => "Active",
///         }
///     }
/// }
///
/// assert_eq!(ScratchOrgInfoStatusValue::from_wire("Active"), Some(ScratchOrgInfoStatusValue::Active));
/// assert_eq!(ScratchOrgInfoStatusValue::from_wire("Frozen"), None);
/// assert!(serde_json::from_str::<ScratchOrgInfoStatusValue>("\"Frozen\"").is_err());
/// ```
pub trait ListedValue:
    Copy + Eq + Ord + Hash + fmt::Debug + Serialize + DeserializeOwned + 'static
{
    /// Every listed value, in describe order.
    const LISTED: &'static [Self];

    /// Returns the value's wire text, such as `Active`.
    fn as_str(self) -> &'static str;

    /// Returns the listed value whose wire text is `text`, compared exactly, or `None`.
    #[must_use]
    fn from_wire(text: &str) -> Option<Self> {
        Self::LISTED
            .iter()
            .copied()
            .find(|value| value.as_str() == text)
    }
}

/// The value of a restricted picklist field as read from the server: a listed value, or the
/// text of one this crate does not list. One generic type serves every picklist.
///
/// Reading never fails on text and never loses it: serde tries `V` first, then
/// [`Unlisted`], which accepts only text that is **not** a listed value. So a value equal to
/// a listed one is always [`Listed`](Self::Listed), and two `Picklist`s are equal exactly when
/// their wire texts are. It is written back as the text it was read from. Its JSON Schema is
/// `{"anyOf": [<V's schema>, {"type": "string"}]}`.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::sobjects::{ListedValue, Picklist};
/// # #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
/// # enum Status { #[serde(rename = "Active")] Active }
/// # impl ListedValue for Status {
/// #     const LISTED: &'static [Self] = &[Self::Active];
/// #     fn as_str(self) -> &'static str { "Active" }
/// # }
///
/// let read: Picklist<Status> = serde_json::from_str("\"Active\"")?;
/// assert_eq!(read, Picklist::Listed(Status::Active));
/// let newer: Picklist<Status> = serde_json::from_str("\"Frozen\"")?;
/// assert_eq!(newer.as_str(), "Frozen");
/// assert_eq!(newer.listed(), None);
/// assert_eq!(serde_json::to_string(&newer)?, "\"Frozen\"");
/// assert_eq!(Picklist::<Status>::from_wire("Active"), read);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(untagged, bound(deserialize = "V: ListedValue"))]
pub enum Picklist<V: ListedValue> {
    /// A value this crate lists.
    Listed(V),
    /// Text that is not a listed value, such as a value a newer release added.
    Unrecognized(#[cfg_attr(feature = "schemars", schemars(with = "String"))] Unlisted<V>),
}

impl<V: ListedValue> Picklist<V> {
    /// Returns the value a read of `text` gives.
    #[must_use]
    pub fn from_wire(text: &str) -> Self {
        match V::from_wire(text) {
            Some(value) => Self::Listed(value),
            None => Self::Unrecognized(Unlisted {
                text: text.to_owned(),
                listed: PhantomData,
            }),
        }
    }

    /// Returns the listed value, or `None` for unrecognised text.
    #[must_use]
    pub fn listed(&self) -> Option<V> {
        match self {
            Self::Listed(value) => Some(*value),
            Self::Unrecognized(_) => None,
        }
    }

    /// Returns the wire text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Listed(value) => value.as_str(),
            Self::Unrecognized(unlisted) => unlisted.as_str(),
        }
    }
}

impl<V: ListedValue> From<V> for Picklist<V> {
    fn from(value: V) -> Self {
        Self::Listed(value)
    }
}

/// Text that is not a listed value of `V`, as [`Picklist::Unrecognized`] holds it.
///
/// It is built only by reading or by [`Picklist::from_wire`], both of which refuse a listed
/// text, so it never holds one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(
    try_from = "String",
    into = "String",
    bound(serialize = "V: ListedValue", deserialize = "V: ListedValue")
)]
pub struct Unlisted<V: ListedValue> {
    text: String,
    listed: PhantomData<fn() -> V>,
}

impl<V: ListedValue> Unlisted<V> {
    /// Returns the text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl<V: ListedValue> TryFrom<String> for Unlisted<V> {
    type Error = ListedTextError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if V::from_wire(&text).is_some() {
            Err(ListedTextError)
        } else {
            Ok(Self {
                text,
                listed: PhantomData,
            })
        }
    }
}

impl<V: ListedValue> From<Unlisted<V>> for String {
    fn from(unlisted: Unlisted<V>) -> Self {
        unlisted.text
    }
}

/// An error returned when text given as [`Unlisted`] is a listed value. It does not hold the
/// text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[error("the text is a listed value of the picklist")]
pub struct ListedTextError;
