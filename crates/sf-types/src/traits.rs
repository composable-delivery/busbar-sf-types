//! Core traits for type-safe Salesforce API interactions.
//!
//! These traits can be used as bounds in API client generics to enable
//! type-safe metadata operations.

use crate::descriptor::document::check_root;
use serde::{de::DeserializeOwned, Serialize};
use std::num::NonZeroUsize;

/// Error type for XML serialization operations
#[derive(Debug, Clone)]
pub enum XmlError {
    /// Error during serialization
    Serialize(String),
    /// Error during deserialization
    Deserialize(String),
}

impl std::fmt::Display for XmlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XmlError::Serialize(msg) => write!(f, "XML serialization error: {}", msg),
            XmlError::Deserialize(msg) => write!(f, "XML deserialization error: {}", msg),
        }
    }
}

impl std::error::Error for XmlError {}

pub use crate::component::MetadataType;

/// The namespace that the `xsi` prefix of `xsi:type` and `xsi:nil` stands for.
const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The namespace that the `xsd` prefix of a type such as `xsd:boolean` stands for.
const XSD_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// Trait for types that support JSON serialization for scratch org definitions.
pub trait JsonSerializable: Serialize + DeserializeOwned + Send + Sync + Clone + 'static {
    fn to_scratch_def_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::to_value(self)
    }

    fn from_scratch_def_json(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(value)
    }
}

/// Core trait for Salesforce JSON-only Tooling API types (e.g., packaging).
pub trait ToolingType: Serialize + DeserializeOwned + Send + Sync + Clone + 'static {
    /// The Tooling API SObject name (e.g., "Package2", "Package2Version").
    const TOOLING_TYPE_NAME: &'static str;
}

/// Trait specifically for org Settings types.
pub trait SettingsType: JsonSerializable {
    /// The settings key name in scratch org definitions (e.g., "securitySettings").
    const SCRATCH_DEF_KEY: &'static str;
}

/// Trait for types that support XML serialization (Metadata API format).
pub trait XmlSerializable: MetadataType {
    /// Serialize to Salesforce Metadata API XML format with proper namespace.
    fn to_metadata_xml(&self) -> Result<String, XmlError> {
        // The root element is `XML_ROOT_ELEMENT`, not the name of the Rust struct: a document
        // type's root is the name of the registry child type it stands for.
        let xml = quick_xml::se::to_string_with_root(Self::XML_ROOT_ELEMENT, self)
            .map_err(|e| XmlError::Serialize(e.to_string()))?;

        // The serialized text starts with the root's start tag. The namespace declarations go
        // right after the name, so an attribute the serializer wrote on the root stays.
        let after_name = xml
            .strip_prefix('<')
            .and_then(|tag| tag.strip_prefix(Self::XML_ROOT_ELEMENT))
            .filter(|rest| rest.starts_with(['>', '/', ' ', '\t', '\r', '\n']))
            .ok_or_else(|| {
                XmlError::Serialize(format!(
                    "Could not find root element '{}' in serialized XML",
                    Self::XML_ROOT_ELEMENT
                ))
            })?;
        let namespaces = if Self::DECLARES_XSI_NAMESPACES {
            format!(" xmlns:xsi=\"{XSI_NAMESPACE}\" xmlns:xsd=\"{XSD_NAMESPACE}\"")
        } else {
            String::new()
        };
        Ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root} xmlns=\"http://soap.sforce.com/2006/04/metadata\"{namespaces}{after_name}",
            root = Self::XML_ROOT_ELEMENT
        ))
    }

    /// Deserialize from Salesforce Metadata API XML format.
    ///
    /// The items of a list may have other elements of the same parent between them. The events
    /// of those elements are held until the next item is read, up to
    /// [`SEPARATED_LIST_MAX_EVENTS`].
    ///
    /// The text is scanned once, without building a tree, under
    /// [`Limits::DEFAULT`](crate::descriptor::Limits::DEFAULT); the scan also checks that the
    /// local name of the root element is
    /// [`XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT) and that only whitespace, comments
    /// and processing instructions follow the root.
    /// [`Document`](crate::descriptor::Document) is the lossless tree of the same text.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Deserialize`] when the document is not well-formed, passes a bound
    /// of [`Limits::DEFAULT`](crate::descriptor::Limits::DEFAULT), has a root element of
    /// another name, has other content after the
    /// root element, is not valid for the type, or has more than
    /// [`SEPARATED_LIST_MAX_EVENTS`] events between two items of one list. The message of a
    /// refusal by the scan does not quote the document.
    fn from_metadata_xml(xml: &str) -> Result<Self, XmlError> {
        check_root(xml, Self::XML_ROOT_ELEMENT)?;
        deserialize_unchecked(xml)
    }
}

/// Deserializes `xml` into `T` without checking its limits or its root element.
///
/// The caller has scanned the text already.
pub(crate) fn deserialize_unchecked<T: MetadataType>(xml: &str) -> Result<T, XmlError> {
    let mut deserializer = quick_xml::de::Deserializer::from_str(xml);
    deserializer.event_buffer_size(NonZeroUsize::new(SEPARATED_LIST_MAX_EVENTS));
    T::deserialize(&mut deserializer).map_err(|e| XmlError::Deserialize(e.to_string()))
}

/// The most XML events [`XmlSerializable::from_metadata_xml`] holds between two items of one
/// list that are not adjacent.
///
/// An element, its end, and a run of text each count as events, so an element with children
/// counts every event inside it. A document whose list items are adjacent holds no events, so
/// its size is not limited by this constant. A document with more events than this between two
/// items of one list is an [`XmlError::Deserialize`].
pub const SEPARATED_LIST_MAX_EVENTS: usize = 1_000_000;

/// Blanket implementation: all MetadataType types automatically support XML serialization
impl<T: MetadataType> XmlSerializable for T {}

/// Trait for types that represent package components.
pub trait PackageComponent: MetadataType {
    fn package_member(&self) -> Option<String> {
        self.api_name().map(str::to_owned)
    }
}

impl<T: MetadataType> PackageComponent for T {}
