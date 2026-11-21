//! Parsing a metadata document into the component type that a string names.
//!
//! [`XmlSerializable::from_metadata_xml`] needs the Rust type at compile time. When only the
//! type's name is known, as text, [`parse_component`] parses the document into the generated
//! type of that name and returns it as a [`DynComponent`].
//!
//! This module is behind the `dyn-component` Cargo feature, because it instantiates a
//! deserializer for every enabled component type. A name is looked up among the types whose
//! own feature is enabled; the name of a type whose feature is off is [`UnknownType`] like any
//! other unknown name.
//!
//! A name is a metadata component or settings type, or the name of a child type of the
//! source-deploy-retrieve metadata registry, such as `CustomFieldTranslation`. In source format a child
//! type is a document of its own, whose root element is the child type's name; its generated
//! type implements [`MetadataType`] under that name, and [`DynComponent::descriptor`] returns
//! the descriptor of that generated type.
//!
//! [`UnknownType`]: ParseComponentError::UnknownType
//!
//! # Examples
//!
//! ```
//! # #[cfg(feature = "apex")] {
//! use busbar_sf_types::dyn_component::parse_component;
//! use busbar_sf_types::metadata::apex::ApexClass;
//!
//! let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
//!     <apiVersion>66.0</apiVersion>
//!     <status>Active</status>
//! </ApexClass>"#;
//!
//! let component = parse_component("ApexClass", xml)?;
//! assert_eq!(component.descriptor().salesforce_name(), Some("ApexClass"));
//! let class = component.as_any().downcast_ref::<ApexClass>().expect("an ApexClass");
//! assert_eq!(class.api_version, "66.0".parse().expect("a decimal"));
//! # }
//! # Ok::<(), busbar_sf_types::dyn_component::ParseComponentError>(())
//! ```
//!
//! [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml

#[path = "dyn_component_parser.rs"]
mod parser;

use crate::component::MetadataType;
use crate::descriptor::{undeclared_elements, Described, TypeDescriptor, UndeclaredElement};
use crate::traits::{XmlError, XmlSerializable};
use std::any::Any;
use std::fmt;

/// A function that parses a document into one component type; the generated table holds one
/// for each enabled type.
type Parser = fn(&str) -> Result<Box<dyn DynComponent>, XmlError>;

/// The parser of the type `T` with the descriptor of `T`; the generated table holds one for
/// each enabled type.
fn entry<T: MetadataType + fmt::Debug>() -> (Parser, &'static TypeDescriptor) {
    fn parse<T: MetadataType + fmt::Debug>(xml: &str) -> Result<Box<dyn DynComponent>, XmlError> {
        T::from_metadata_xml(xml).map(|component| Box::new(component) as Box<dyn DynComponent>)
    }
    (parse::<T>, <T as Described>::DESCRIPTOR)
}

/// A metadata component whose type is known only at run time.
///
/// Every [`MetadataType`] implements it, and [`parse_component`] returns one. The concrete
/// value is recovered with [`as_any`](Self::as_any) or [`into_any`](Self::into_any) and a
/// downcast to the generated type.
///
/// The trait is sealed: it cannot be implemented directly. Every type that implements
/// [`MetadataType`] and [`Debug`] has it, through a blanket implementation, and a type
/// outside this crate that implements both has it too. Its [`Debug`] output is the concrete
/// type's.
pub trait DynComponent: sealed::Sealed + fmt::Debug + Any + Send + Sync {
    /// Returns the descriptor of the component's type.
    fn descriptor(&self) -> &'static TypeDescriptor;

    /// Returns the component's `fullName`, as [`MetadataType::api_name`] does.
    fn api_name(&self) -> Option<&str>;

    /// Serializes the component to Metadata API XML, as
    /// [`XmlSerializable::to_metadata_xml`] does.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Serialize`] when the component cannot be serialized.
    fn to_metadata_xml(&self) -> Result<String, XmlError>;

    /// Returns the component as [`Any`], for a downcast to its generated type by reference.
    fn as_any(&self) -> &dyn Any;

    /// Returns the boxed component as [`Any`], for a downcast to its generated type by value.
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

mod sealed {
    use crate::component::MetadataType;
    use std::fmt::Debug;

    pub trait Sealed {}

    impl<T: MetadataType + Debug> Sealed for T {}
}

impl<T: MetadataType + fmt::Debug> DynComponent for T {
    fn descriptor(&self) -> &'static TypeDescriptor {
        <T as Described>::DESCRIPTOR
    }

    fn api_name(&self) -> Option<&str> {
        MetadataType::api_name(self)
    }

    fn to_metadata_xml(&self) -> Result<String, XmlError> {
        XmlSerializable::to_metadata_xml(self)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

/// How many paths the message of [`ParseComponentError::Undeclared`] lists.
const UNDECLARED_DISPLAYED: usize = 10;

/// The reason a document was not parsed into the component type named for it.
///
/// A message is fixed text or element paths: the message of [`Xml`](Self::Xml) does not repeat
/// the [`XmlError`], which is reachable through [`source`](std::error::Error::source), and the
/// message of [`Undeclared`](Self::Undeclared) lists at most the first 10 paths.
#[derive(Debug)]
#[non_exhaustive]
pub enum ParseComponentError {
    /// No enabled component type has this name.
    UnknownType,
    /// The document is not valid for the type.
    Xml(XmlError),
    /// The document holds elements the type does not declare. Only
    /// [`parse_component_strict`] returns it.
    Undeclared(Vec<UndeclaredElement>),
}

impl fmt::Display for ParseComponentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownType => f.write_str("no metadata component type has this name"),
            Self::Xml(_) => f.write_str("the document is not valid for the type"),
            Self::Undeclared(elements) => {
                f.write_str("the document holds elements the type does not declare: ")?;
                for (index, element) in elements.iter().take(UNDECLARED_DISPLAYED).enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str(element.path())?;
                }
                if elements.len() > UNDECLARED_DISPLAYED {
                    write!(f, " and {} more", elements.len() - UNDECLARED_DISPLAYED)?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ParseComponentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Xml(error) => Some(error),
            Self::UnknownType | Self::Undeclared(_) => None,
        }
    }
}

impl From<XmlError> for ParseComponentError {
    fn from(error: XmlError) -> Self {
        Self::Xml(error)
    }
}

/// Parses the metadata document `xml` into the generated type whose Salesforce name is
/// `type_name`, such as `ApexClass` or `AccountSettings`.
///
/// This is [`XmlSerializable::from_metadata_xml`] for the named type: an element the type does
/// not declare is ignored. [`parse_component_strict`] reports such an element instead. Both
/// read the document under the limits of [`undeclared_elements`]: its maximum depth and
/// element-name length.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnknownType`] when no enabled component type has the name,
/// and [`ParseComponentError::Xml`] when the document is not valid for the type or exceeds
/// those limits.
pub fn parse_component(
    type_name: &str,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parse, _undeclared) = read_document(type_name, xml)?;
    Ok(parse(xml)?)
}

/// Looks up the parser and descriptor of `type_name` and reads `xml` with
/// [`undeclared_elements`] against that descriptor, which
/// refuses a document nested deeper than [`UNDECLARED_MAX_DEPTH`] or holding an element name
/// longer than [`UNDECLARED_MAX_NAME_LEN`], so both parse functions decode under those limits.
///
/// [`UNDECLARED_MAX_DEPTH`]: crate::descriptor::UNDECLARED_MAX_DEPTH
/// [`UNDECLARED_MAX_NAME_LEN`]: crate::descriptor::UNDECLARED_MAX_NAME_LEN
fn read_document(
    type_name: &str,
    xml: &str,
) -> Result<(Parser, Vec<UndeclaredElement>), ParseComponentError> {
    let (parse, descriptor) = parser::parser(type_name).ok_or(ParseComponentError::UnknownType)?;
    Ok((parse, undeclared_elements(descriptor, xml)?))
}

/// Parses the metadata document `xml` into the generated type whose Salesforce name is
/// `type_name`, after checking that the document declares nothing the type lacks.
///
/// The check is [`undeclared_elements`] with the type's descriptor; the document is parsed
/// only when it finds nothing.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnknownType`] when no enabled component type has the name,
/// [`ParseComponentError::Undeclared`] when the document holds an element the type does not
/// declare, and [`ParseComponentError::Xml`] when the document is not valid for the type.
pub fn parse_component_strict(
    type_name: &str,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parse, undeclared) = read_document(type_name, xml)?;
    if !undeclared.is_empty() {
        return Err(ParseComponentError::Undeclared(undeclared));
    }
    Ok(parse(xml)?)
}
