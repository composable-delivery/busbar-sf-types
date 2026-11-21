//! [`SchemaAdditions`]: the file that holds what the declarations lack.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The namespace of the XML Schema built-in types.
pub(super) const XSD_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// The XML Schema scalar names an [`Element`] may have as its type.
///
/// A WSDL that gives an element another type of the XML Schema namespace is refused by
/// [`Wsdl::parse`](super::Wsdl::parse).
pub const XSD_SCALARS: &[&str] = &[
    "anyType",
    "anyURI",
    "base64Binary",
    "boolean",
    "byte",
    "date",
    "dateTime",
    "decimal",
    "double",
    "float",
    "int",
    "integer",
    "long",
    "short",
    "string",
    "time",
];

/// What Metadata API WSDL files declare and the TypeScript declarations lack.
///
/// The JSON of this type is the additions file. Every map is a [`BTreeMap`], and every list is
/// sorted except the values of an enumeration in [`enums`](Self::enums) and the elements of a
/// type, which keep the order of the WSDL files, so the same inputs give the same bytes.
///
/// [`from_json`](Self::from_json) refuses a key that is not a field of this type or of the types
/// it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaAdditions {
    /// The version of the file's format, [`FORMAT`](Self::FORMAT) for a file this crate writes.
    pub format: u64,
    /// The WSDL files read, sorted by label.
    pub sources: Vec<Source>,
    /// Each complex type the declarations lack entirely, by name.
    pub types: BTreeMap<String, AddedType>,
    /// For a type the declarations have, each element they lack, by type name.
    pub elements: BTreeMap<String, Vec<Element>>,
    /// Each enumeration the declarations lack entirely, by name, with its values in WSDL order.
    pub enums: BTreeMap<String, Vec<String>>,
    /// For an enumeration the declarations have, each value they lack, by enumeration name.
    pub enum_values: BTreeMap<String, Vec<String>>,
    /// For each element the declarations have as `number`, its numeric kind, by type name and
    /// element name.
    pub numbers: BTreeMap<String, BTreeMap<String, NumericKind>>,
    /// For each element the declarations have as one value and the WSDL has as a list, the
    /// element names, by type name, in ascending order.
    pub lists: BTreeMap<String, BTreeSet<String>>,
    /// Every type name that an element in [`types`](Self::types) or
    /// [`elements`](Self::elements) has as its type, and that no WSDL file read declares, in
    /// ascending order. The element is written with that name.
    #[serde(default)]
    pub undeclared: Vec<String>,
}

/// One WSDL file that was read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The label the caller gave the file.
    pub label: String,
    /// The API version, such as `68.0`, read from the path of the WSDL's SOAP address. Nothing
    /// else of the address is kept.
    pub api_version: String,
}

/// A complex type the declarations lack entirely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddedType {
    /// The type it extends, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// Its own elements: those of the first WSDL file that declares the type in its order,
    /// then those only a later file declares.
    pub elements: Vec<Element>,
}

/// One element of a complex type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    /// The element's name.
    pub name: String,
    /// An XML Schema scalar name listed in [`XSD_SCALARS`], or the name of a complex type or an
    /// enumeration.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Whether the element may be absent (`minOccurs="0"`).
    pub optional: bool,
    /// Whether the element repeats (`maxOccurs` above 1 or `unbounded`).
    pub list: bool,
}

impl Element {
    /// Returns whether the element's type is an XML Schema scalar.
    #[must_use]
    pub fn is_scalar(&self) -> bool {
        XSD_SCALARS.contains(&self.type_name.as_str())
    }
}

/// The numeric kind the WSDL gives an element that the declarations type as `number`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericKind {
    /// `xsd:int`.
    Int,
    /// `xsd:long`.
    Long,
    /// `xsd:double`.
    Double,
}

impl NumericKind {
    /// Returns the kind of the XML Schema scalar `name`, or `None` when it is not `int`, `long`
    /// or `double`.
    #[must_use]
    pub fn of_scalar(name: &str) -> Option<Self> {
        match name {
            "int" => Some(Self::Int),
            "long" => Some(Self::Long),
            "double" => Some(Self::Double),
            _ => None,
        }
    }
}

impl Default for SchemaAdditions {
    /// Returns additions of the current [`FORMAT`](Self::FORMAT) that hold nothing.
    fn default() -> Self {
        Self {
            format: Self::FORMAT,
            sources: Vec::new(),
            types: BTreeMap::new(),
            elements: BTreeMap::new(),
            enums: BTreeMap::new(),
            enum_values: BTreeMap::new(),
            numbers: BTreeMap::new(),
            lists: BTreeMap::new(),
            undeclared: Vec::new(),
        }
    }
}

/// Why additions JSON was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AdditionsReadError {
    /// The text is not JSON, or is not additions: a key is missing, unknown or of another type.
    #[error("not a schema additions file: {0}")]
    Json(#[from] serde_json::Error),
    /// The file is of a format this crate does not read.
    #[error("the additions file has format {found}, and this crate reads format {supported}")]
    UnsupportedFormat {
        /// The `format` of the file.
        found: u64,
        /// The format this crate reads, [`SchemaAdditions::FORMAT`].
        supported: u64,
    },
    /// An element is named twice in the [`lists`](SchemaAdditions::lists) of one type.
    #[error("the lists of `{owner}` name the element `{element}` twice")]
    DuplicateList {
        /// The type.
        owner: String,
        /// The element.
        element: String,
    },
}

impl SchemaAdditions {
    /// The version of the file's format that this crate writes and reads.
    pub const FORMAT: u64 = 1;

    /// Returns the additions as pretty-printed JSON ending in a newline.
    ///
    /// # Errors
    ///
    /// Returns the [`serde_json::Error`] of the serializer, which does not happen for this type.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }

    /// Reads additions from JSON written by [`to_json`](Self::to_json).
    ///
    /// # Errors
    ///
    /// Returns [`AdditionsReadError::UnsupportedFormat`] when the `format` key is an integer other
    /// than [`FORMAT`](Self::FORMAT), checked before any other key is read, and
    /// [`AdditionsReadError::Json`] for text that is not JSON, lacks `format`, or has a key that
    /// is not a field of the file.
    pub fn from_json(json: &str) -> Result<Self, AdditionsReadError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        if let Some(found) = value.get("format").and_then(serde_json::Value::as_u64) {
            if found != Self::FORMAT {
                return Err(AdditionsReadError::UnsupportedFormat {
                    found,
                    supported: Self::FORMAT,
                });
            }
        }
        check_lists(&value)?;
        Ok(serde_json::from_value(value)?)
    }
}

/// Checks that no array of the `lists` object of `value` names an element twice, which the
/// set that holds it would hide.
fn check_lists(value: &serde_json::Value) -> Result<(), AdditionsReadError> {
    let Some(lists) = value.get("lists").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    for (owner, elements) in lists {
        let mut seen = BTreeSet::new();
        for element in elements
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| e.as_str())
        {
            if !seen.insert(element) {
                return Err(AdditionsReadError::DuplicateList {
                    owner: owner.clone(),
                    element: element.to_owned(),
                });
            }
        }
    }
    Ok(())
}
