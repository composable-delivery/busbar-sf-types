//! Core traits for type-safe Salesforce API interactions.
//!
//! These traits can be used as bounds in API client generics to enable
//! type-safe metadata operations.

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

        // Inject namespace into the root tag:
        // Find the first occurrence of "<{XML_ROOT_ELEMENT}" that's followed by either '>' or whitespace
        let search_pattern = format!("<{}", Self::XML_ROOT_ELEMENT);
        if let Some(pos) = xml.find(&search_pattern) {
            // Find the end of the opening tag (either '>' or '/>')
            if let Some(end_pos) = xml[pos..].find('>') {
                let tag_end = pos + end_pos;
                let opening_tag = &xml[pos..=tag_end];

                // Check if it's a self-closing tag
                let is_self_closing = opening_tag.ends_with("/>");

                // Create replacement with namespace
                let namespaces = if Self::DECLARES_XSI_NAMESPACES {
                    format!(" xmlns:xsi=\"{XSI_NAMESPACE}\" xmlns:xsd=\"{XSD_NAMESPACE}\"")
                } else {
                    String::new()
                };
                let replacement = if is_self_closing {
                    format!(
                        "<{} xmlns=\"http://soap.sforce.com/2006/04/metadata\"{namespaces}/>",
                        Self::XML_ROOT_ELEMENT
                    )
                } else {
                    format!(
                        "<{} xmlns=\"http://soap.sforce.com/2006/04/metadata\"{namespaces}>",
                        Self::XML_ROOT_ELEMENT
                    )
                };

                // Replace the opening tag
                let xml_with_ns = format!("{}{}{}", &xml[..pos], replacement, &xml[tag_end + 1..]);

                // Add XML declaration
                return Ok(format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}",
                    xml_with_ns
                ));
            }
        }

        // Fallback: if we couldn't find/parse the tag properly, return an error
        Err(XmlError::Serialize(format!(
            "Could not find root element '{}' in serialized XML",
            Self::XML_ROOT_ELEMENT
        )))
    }

    /// Deserialize from Salesforce Metadata API XML format.
    ///
    /// The items of a list may have other elements of the same parent between them. The events
    /// of those elements are held until the next item is read, up to
    /// [`SEPARATED_LIST_MAX_EVENTS`].
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Deserialize`] when the document is not valid for the type, or when
    /// more than [`SEPARATED_LIST_MAX_EVENTS`] events lie between two items of one list.
    fn from_metadata_xml(xml: &str) -> Result<Self, XmlError> {
        let mut deserializer = quick_xml::de::Deserializer::from_str(xml);
        deserializer.event_buffer_size(NonZeroUsize::new(SEPARATED_LIST_MAX_EVENTS));
        Self::deserialize(&mut deserializer).map_err(|e| XmlError::Deserialize(e.to_string()))
    }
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
