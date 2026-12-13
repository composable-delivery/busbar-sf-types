//! The traits that read and write the generated types, and the error of reading and writing.
//!
//! | Trait | Provides | Implemented by |
//! |---|---|---|
//! | [`MetadataType`] | The Metadata API name, root element and `fullName` of a component | the generated types that are the document of a component, a settings type or a registry child type |
//! | [`XmlSerializable`] | [`from_metadata_xml`](XmlSerializable::from_metadata_xml) and [`to_metadata_xml`](XmlSerializable::to_metadata_xml) | every [`MetadataType`] |
//! | [`PackageComponent`] | [`package_member`](PackageComponent::package_member), the name a `package.xml` lists | every [`MetadataType`] |
//! | [`JsonSerializable`] | The value as JSON and back | the settings types and the Tooling API records of the `packaging` module |
//! | [`SettingsType`] | The key of a type in a scratch org definition and the name of its one component | the generated types of [`TypeKind::Settings`](crate::descriptor::TypeKind::Settings) |
//! | [`ToolingType`] | The Tooling API object name of a record | the Tooling API records of the `packaging` module |
//!
//! [`XmlError`] is the error of the typed reads and writes, of
//! [`Document::read`](crate::document::Document::read) and of the document checks of
//! [`descriptor`](crate::descriptor).

use crate::descriptor::UNDECLARED_MAX_DEPTH;
use crate::document::check_root;
use serde::{de::DeserializeOwned, Serialize};
use std::num::NonZeroUsize;
use thiserror::Error;

/// The error returned by [`XmlSerializable::to_metadata_xml`] and
/// [`XmlSerializable::from_metadata_xml`], and by the functions that read a document.
///
/// The message of a variant is a fixed sentence that names no value, so it can be logged when
/// the document is not trusted. The underlying error, whose text can quote the document, is
/// reachable through [`source`](std::error::Error::source).
///
/// The `api-versions` feature adds the variant `UnsupportedApiVersion`, whose message names
/// the API version the caller gave and the supported versions, and quotes no document.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum XmlError {
    /// A value was not serialized to XML.
    #[error("the value does not serialize to XML")]
    Serialize(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A document was not read.
    #[error("the document does not deserialize")]
    Deserialize(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A document was to be checked as an API version that is not one of the
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS). Only
    /// [`undeclared_elements_at`](crate::descriptor::undeclared_elements_at) and
    /// [`undeclared_values_at`](crate::descriptor::undeclared_values_at) return it.
    #[cfg(feature = "api-versions")]
    #[error(transparent)]
    UnsupportedApiVersion(#[from] crate::descriptor::UnsupportedApiVersionError),
}

pub use crate::component::MetadataType;
use crate::component::XsiNamespaces;
use crate::document::{scan, Limits, Sink, Token};

/// Whether the serialized text `xml` holds an attribute named with the prefix `xsi`, and
/// whether the value of an `xsi:type` attribute uses the prefix `xsd`.
///
/// The text is scanned, so the characters of a text value or an attribute value other than
/// `xsi:type` are not taken for an attribute. It is the serializer's own text and is scanned
/// under [`Limits::UNBOUNDED`], so that whether a value serializes does not depend on the
/// [`XsiNamespaces`] of its type.
fn xsi_use(xml: &str) -> Result<(bool, bool), XmlError> {
    #[derive(Default)]
    struct Use {
        xsi: bool,
        xsd: bool,
    }
    impl Sink for Use {
        type Error = XmlError;

        fn token(&mut self, token: Token<'_>, _offset: usize) -> Result<(), XmlError> {
            let Token::Open { start, .. } = token else {
                return Ok(());
            };
            for attribute in start.attributes().flatten() {
                if attribute.key.as_ref().starts_with("xsi:") {
                    self.xsi = true;
                    if attribute.key.as_ref() == "xsi:type" {
                        self.xsd |= attribute.value.starts_with("xsd:");
                    }
                }
            }
            Ok(())
        }
    }
    let mut found = Use::default();
    scan(xml, &Limits::UNBOUNDED, &mut found).map_err(|e| XmlError::Serialize(Box::new(e)))?;
    Ok((found.xsi, found.xsd))
}

/// The namespace that the `xsi` prefix of `xsi:type` and `xsi:nil` stands for.
const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The namespace that the `xsd` prefix of a type such as `xsd:boolean` stands for.
const XSD_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// A type that is written to and read from a JSON value with its own serde implementations.
///
/// The settings types implement it, and their JSON is what a scratch org definition holds for
/// them; the Tooling API records of the `packaging` module implement it, and their JSON is the
/// record. The methods are named for the first use and serialize every implementor the same
/// way.
pub trait JsonSerializable: Serialize + DeserializeOwned + Send + Sync + Clone + 'static {
    /// Returns the value as JSON: for a settings type, what a scratch org definition holds for
    /// it.
    ///
    /// # Errors
    ///
    /// Returns the error of [`serde_json::to_value`] when the value does not serialize.
    fn to_scratch_def_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::to_value(self)
    }

    /// Reads a value from JSON: for a settings type, what a scratch org definition holds for
    /// it.
    ///
    /// # Errors
    ///
    /// Returns the error of [`serde_json::from_value`] when `value` is not valid for the type.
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
///
/// The generated types that implement it are those of
/// [`TypeKind::Settings`](crate::descriptor::TypeKind::Settings).
pub trait SettingsType: JsonSerializable {
    /// The settings key name in scratch org definitions (e.g., "securitySettings").
    const SCRATCH_DEF_KEY: &'static str;

    /// The name of the type's one component, such as `Security` for `SecuritySettings`: the
    /// member a `package.xml` lists under the type `Settings`, and the name of the file
    /// `settings/Security.settings`.
    ///
    /// [`TypeDescriptor::settings_member`](crate::descriptor::TypeDescriptor::settings_member)
    /// is the same name.
    const MEMBER_NAME: &'static str;
}

/// Reads and writes a [`MetadataType`] as the XML document of a Metadata API component.
///
/// Every [`MetadataType`] implements it. A typed write is a new document, not an edit of the
/// text that was read: it keeps neither the order of the elements nor the comments.
/// [`Document`](crate::document::Document) holds the text losslessly.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
/// use busbar_sf_types::traits::XmlSerializable;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Active</status>
/// </ApexClass>"#;
///
/// let mut class = ApexClass::from_metadata_xml(xml)?;
/// assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));
///
/// class.status = Some(ApexCodeUnitStatus::Inactive);
/// let written = class.to_metadata_xml()?;
/// assert!(written.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ApexClass xmlns="));
/// assert!(written.contains("<status>Inactive</status>"));
/// assert_eq!(ApexClass::from_metadata_xml(&written)?, class);
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
pub trait XmlSerializable: MetadataType {
    /// Writes the value as the XML document of a component.
    ///
    /// The text starts with the XML declaration `<?xml version="1.0" encoding="UTF-8"?>` and a
    /// newline. The root element is named
    /// [`XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT) and declares the default namespace
    /// `http://soap.sforce.com/2006/04/metadata`. It declares `xmlns:xsi` and `xmlns:xsd` only
    /// as the type's [`XSI_NAMESPACES`](MetadataType::XSI_NAMESPACES) says, and only when the
    /// written text uses an attribute with the `xsi` prefix. An optional field that is `None`
    /// is not written.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Serialize`] when the value does not serialize, when the serialized
    /// text does not start with the root element, or when the scan for `xsi` attributes
    /// refuses the serialized text.
    fn to_metadata_xml(&self) -> Result<String, XmlError> {
        // The root element is `XML_ROOT_ELEMENT`, not the name of the Rust struct: a document
        // type's root is the name of the registry child type it stands for.
        let xml = quick_xml::se::to_string_with_root(Self::XML_ROOT_ELEMENT, self)
            .map_err(|e| XmlError::Serialize(Box::new(e)))?;

        // The serialized text starts with the root's start tag. The namespace declarations go
        // right after the name, so an attribute the serializer wrote on the root stays.
        let after_name = xml
            .strip_prefix('<')
            .and_then(|tag| tag.strip_prefix(Self::XML_ROOT_ELEMENT))
            .filter(|rest| rest.starts_with(['>', '/', ' ', '\t', '\r', '\n']))
            .ok_or_else(|| {
                XmlError::Serialize(
                    format!(
                        "could not find the root element '{}' in the serialized XML",
                        Self::XML_ROOT_ELEMENT
                    )
                    .into(),
                )
            })?;
        let (xsi, xsd) = match Self::XSI_NAMESPACES {
            XsiNamespaces::BothWhenUsed => {
                let (xsi, _) = xsi_use(&xml)?;
                (xsi, xsi)
            }
            XsiNamespaces::WhenUsed => xsi_use(&xml)?,
            _ => (false, false),
        };
        let mut namespaces = String::new();
        if xsi {
            namespaces.push_str(&format!(" xmlns:xsi=\"{XSI_NAMESPACE}\""));
        }
        if xsd {
            namespaces.push_str(&format!(" xmlns:xsd=\"{XSD_NAMESPACE}\""));
        }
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
    /// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT); the scan also checks that the
    /// local name of the root element is
    /// [`XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT) and that only whitespace, comments
    /// and processing instructions follow the root.
    /// [`Document`](crate::document::Document) is the lossless tree of the same text.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Deserialize`] when the document is not well-formed, exceeds a bound
    /// of [`Limits::DEFAULT`](crate::document::Limits::DEFAULT), has a root element of
    /// another name, has other content after the
    /// root element, is not valid for the type, or has more than
    /// [`SEPARATED_LIST_MAX_EVENTS`] events between two items of one list. The source of a
    /// refusal by the scan does not quote the document.
    fn from_metadata_xml(xml: &str) -> Result<Self, XmlError> {
        check_root(xml, Self::XML_ROOT_ELEMENT)?;
        deserialize_unchecked(xml, &Limits::DEFAULT)
    }
}

/// Deserializes `xml` into `T` without scanning it, under the bounds `limits` gives.
///
/// The caller has scanned the text under `limits` already, so the deserializer's own limits are
/// the ones that follow from `limits`:
///
/// - Namespace declarations in scope: [`namespace_bindings_bound`], at most
///   [`Limits::max_attributes`] declarations on each of at most [`Limits::max_depth`] open
///   elements.
/// - Nesting of structures: [`typed_read_depth`], the smaller of [`Limits::max_depth`] and
///   [`UNDECLARED_MAX_DEPTH`]. The deserializer counts the elements that are being read as a
///   structure, a map or an enum. The element being read is one of them at most once, because
///   a generated type is a structure or an enum whose variants hold no value, and the open
///   elements number at most [`Limits::max_depth`]. The deserializer recurses on the call
///   stack, so the count is bounded by [`UNDECLARED_MAX_DEPTH`] whatever `limits` allow. The
///   integration test `deserializer_depth` parses the sources of this crate and fails for a
///   type that a component reaches and that breaks the count.
///
/// A text that exceeds either is an [`XmlError::Deserialize`].
pub(crate) fn deserialize_unchecked<T: MetadataType>(
    xml: &str,
    limits: &Limits,
) -> Result<T, XmlError> {
    let mut deserializer = quick_xml::de::Deserializer::from_str(xml);
    deserializer.event_buffer_size(NonZeroUsize::new(SEPARATED_LIST_MAX_EVENTS));
    deserializer
        .resolver_mut()
        .set_max_namespace_bindings(namespace_bindings_bound(limits));
    deserializer.recursion_limit(typed_read_depth(limits));
    T::deserialize(&mut deserializer).map_err(|e| XmlError::Deserialize(Box::new(e)))
}

/// The most elements a typed read follows open at once under `limits`: the smaller of
/// [`Limits::max_depth`] and [`UNDECLARED_MAX_DEPTH`].
fn typed_read_depth(limits: &Limits) -> usize {
    limits.max_depth().min(UNDECLARED_MAX_DEPTH)
}

/// The most namespace declarations that a text within `limits` has in scope at once: each of at
/// most [`Limits::max_depth`] open elements declares at most [`Limits::max_attributes`].
fn namespace_bindings_bound(limits: &Limits) -> usize {
    limits.max_attributes().saturating_mul(limits.max_depth())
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
    /// Returns the name under which the component is a member of a package manifest, which is
    /// its [`api_name`](MetadataType::api_name), or `None` when it has none.
    fn package_member(&self) -> Option<String> {
        self.api_name().map(str::to_owned)
    }
}

impl<T: MetadataType> PackageComponent for T {}

/// The examples of the crate's README, compiled and run as documentation tests when the
/// features they use are enabled.
#[cfg(all(
    doctest,
    feature = "apex",
    feature = "dyn-component",
    feature = "registry"
))]
#[doc = include_str!("../README.md")]
mod readme_examples {}

#[cfg(all(test, feature = "ai"))]
mod tests {
    use super::*;
    use crate::metadata::ai::{MLDataDefinition, MLField};

    /// `count` namespace declarations of distinct prefixes.
    fn declarations(count: usize) -> String {
        (0..count)
            .map(|index| format!(" xmlns:p{index}=\"u{index}\""))
            .collect()
    }

    /// An `MLDataDefinition` that is `depth` elements deep, the root included, each an element
    /// the type reads, that declares `per_element` namespaces on each element and `extra` more
    /// on the root. The deepest element is the required `type` of the innermost field, and the
    /// definition and every field above it have their `type` too.
    fn declaring_definition(depth: usize, per_element: usize, extra: usize) -> String {
        let mut names = vec!["MLDataDefinition", "joinFields"];
        names.resize(depth - 1, "relatedField");
        let declared = declarations(per_element);
        let mut xml = String::new();
        for (index, name) in names.iter().enumerate() {
            let more: String = if index == 0 {
                (0..extra)
                    .map(|number| format!(" xmlns:x{number}=\"v{number}\""))
                    .collect()
            } else {
                String::new()
            };
            xml.push_str(&format!(
                "<{name}{declared}{more}><type{declared}>Prediction</type>"
            ));
        }
        for name in names.iter().rev() {
            xml.push_str(&format!("</{name}>"));
        }
        xml
    }

    /// An `MLDataDefinition` whose `fields` are nested `fields` deep, so its text is `fields + 1`
    /// elements deep.
    fn nested_definition(fields: usize) -> MLDataDefinition {
        let mut field = MLField::default();
        for _ in 1..fields {
            field = MLField {
                related_field: Some(Box::new(field)),
                ..MLField::default()
            };
        }
        let mut definition = MLDataDefinition::default();
        definition.join_fields.push(field);
        definition
    }

    #[test]
    fn a_text_with_the_most_declarations_in_scope_the_limits_allow_is_read() {
        let limits = Limits::DEFAULT;
        let xml = declaring_definition(limits.max_depth(), limits.max_attributes(), 0);
        let read = deserialize_unchecked::<MLDataDefinition>(&xml, &limits);
        assert!(read.is_ok(), "{read:?}");
    }

    #[test]
    fn a_text_with_one_more_declaration_in_scope_than_the_limits_allow_is_not_read() {
        let limits = Limits::DEFAULT;
        let xml = declaring_definition(limits.max_depth(), limits.max_attributes(), 1);
        let error = deserialize_unchecked::<MLDataDefinition>(&xml, &limits).expect_err("not read");
        let bound = namespace_bindings_bound(&limits);
        assert_eq!(bound, 8192);
        assert!(
            format!("{error:?}").contains(&format!("TooManyBindings({bound})")),
            "{error:?}"
        );
    }

    #[test]
    fn a_text_nested_as_deep_as_the_limits_allow_is_read() {
        let limits = Limits::DEFAULT;
        let definition = nested_definition(limits.max_depth() - 1);
        let xml = definition.to_metadata_xml().expect("serializes");
        let read = deserialize_unchecked::<MLDataDefinition>(&xml, &limits).expect("read");
        assert_eq!(read, definition);
    }

    #[test]
    fn a_text_nested_one_deeper_than_the_limits_allow_is_not_read() {
        let limits = Limits::DEFAULT;
        let definition = nested_definition(limits.max_depth());
        let xml = definition.to_metadata_xml().expect("serializes");
        let error = deserialize_unchecked::<MLDataDefinition>(&xml, &limits).expect_err("not read");
        assert!(
            format!("{error:?}").contains(&format!("TooDeeplyNested({})", limits.max_depth())),
            "{error:?}"
        );
    }

    #[test]
    fn the_bounds_follow_the_limits_they_are_given() {
        let limits = Limits::DEFAULT.with_max_depth(4).with_max_attributes(3);
        assert_eq!(namespace_bindings_bound(&limits), 12);
        let at = declaring_definition(4, 3, 0);
        assert!(deserialize_unchecked::<MLDataDefinition>(&at, &limits).is_ok());
        let over = declaring_definition(4, 3, 1);
        assert!(deserialize_unchecked::<MLDataDefinition>(&over, &limits).is_err());
        let definition = nested_definition(3);
        let xml = definition.to_metadata_xml().expect("serializes");
        assert!(deserialize_unchecked::<MLDataDefinition>(&xml, &limits).is_ok());
        let xml = nested_definition(4).to_metadata_xml().expect("serializes");
        assert!(deserialize_unchecked::<MLDataDefinition>(&xml, &limits).is_err());
    }
}
