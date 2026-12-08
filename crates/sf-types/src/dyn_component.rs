//! Parsing a metadata document into the component type that a string names.
//!
//! [`XmlSerializable::from_metadata_xml`] needs the Rust type at compile time. When only the
//! type's name is known, as text, [`parse_component`] parses the document into the generated
//! type of that name and returns it as a [`DynComponent`].
//!
//! [`parse_component_strict`] first checks that the document holds nothing the type does not
//! declare, and `parse_component_strict_at` (with the `api-versions` feature) makes that check
//! for an API version. [`read_component`] reads a [`Document`] as the type that a string names,
//! and [`update_component`] writes a [`DynComponent`] back into a [`Document`].
//!
//! This module is behind the `dyn-component` Cargo feature, because it instantiates a
//! deserializer for every enabled component type. A name is looked up among the types whose
//! own feature is enabled; the name of a type whose feature is off is [`UnknownType`] like any
//! other unknown name.
//!
//! A name is a metadata component or settings type, or the name of a child type of the
//! [registry](crate#terms), such as `CustomFieldTranslation`. In source format a child type
//! is a document of its own, whose root element is the child type's name; its generated type
//! implements [`MetadataType`] under that name, and [`DynComponent::descriptor`] returns the
//! descriptor of that generated type.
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
use crate::descriptor::{
    undeclared, Described, NilRequiredElement, Reported, TypeDescriptor, Undeclared,
    UndeclaredElement, UndeclaredValue,
};
use crate::document::{check_root, Document, Limits, UpdateError};
use crate::traits::{deserialize_unchecked, XmlError, XmlSerializable};
use std::any::Any;
use std::fmt;
use thiserror::Error;

/// Deserializes a document, scanned under the limits, into a component.
type ParseFn = fn(&str, &Limits) -> Result<Box<dyn DynComponent>, XmlError>;

/// How to parse a document into one component type; the generated table holds one for each
/// enabled type.
struct Parser {
    /// The local name the root element of a document of the type must have.
    root: &'static str,
    /// Deserializes a document into the type. The caller has checked the root element and has
    /// scanned the document under the limits it passes.
    parse: ParseFn,
}

/// The parser of the type `T` with the descriptor of `T`; the generated table holds one for
/// each enabled type.
fn entry<T: MetadataType + fmt::Debug>() -> (Parser, &'static TypeDescriptor) {
    fn parse<T: MetadataType + fmt::Debug>(
        xml: &str,
        limits: &Limits,
    ) -> Result<Box<dyn DynComponent>, XmlError> {
        deserialize_unchecked::<T>(xml, limits)
            .map(|component| Box::new(component) as Box<dyn DynComponent>)
    }
    let parser = Parser {
        root: T::XML_ROOT_ELEMENT,
        parse: parse::<T>,
    };
    (parser, <T as Described>::DESCRIPTOR)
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
///
/// A method of this trait that mirrors a method of a per-type trait carries the prefix
/// `erased_`: [`erased_api_name`](Self::erased_api_name) mirrors [`MetadataType::api_name`] and
/// [`erased_to_metadata_xml`](Self::erased_to_metadata_xml) mirrors
/// [`XmlSerializable::to_metadata_xml`]. The method names of this trait never coincide with
/// those of a per-type trait, so a caller that imports both calls either on a concrete
/// generated type without ambiguity.
pub trait DynComponent: sealed::Sealed + fmt::Debug + Any + Send + Sync {
    /// Returns the descriptor of the component's type.
    fn descriptor(&self) -> &'static TypeDescriptor;

    /// Returns the component's `fullName`, as [`MetadataType::api_name`] does.
    fn erased_api_name(&self) -> Option<&str>;

    /// Serializes the component to Metadata API XML, as
    /// [`XmlSerializable::to_metadata_xml`] does.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Serialize`] when the component cannot be serialized.
    fn erased_to_metadata_xml(&self) -> Result<String, XmlError>;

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

    fn erased_api_name(&self) -> Option<&str> {
        MetadataType::api_name(self)
    }

    fn erased_to_metadata_xml(&self) -> Result<String, XmlError> {
        XmlSerializable::to_metadata_xml(self)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

/// How many paths the messages of [`ParseComponentError::Undeclared`],
/// [`ParseComponentError::UndeclaredValues`] and [`ParseComponentError::NilRequired`] list.
const UNDECLARED_DISPLAYED: usize = 10;

/// The reason a document was not parsed into the component type named for it.
///
/// A message is fixed text or element paths: the message of [`Xml`](Self::Xml) does not repeat
/// the [`XmlError`], which is reachable through [`source`](std::error::Error::source), and the
/// messages of [`Undeclared`](Self::Undeclared),
/// [`UndeclaredValues`](Self::UndeclaredValues) and [`NilRequired`](Self::NilRequired) list at
/// most the first 10 paths. No message
/// and no [`Debug`] output holds the text of an element; [`UndeclaredValue::text`] returns the
/// text of an undeclared value.
///
/// With the `api-versions` feature, the messages of [`Undeclared`](Self::Undeclared) and
/// [`UndeclaredValues`](Self::UndeclaredValues) also state API versions; the message of
/// [`NilRequired`](Self::NilRequired) does not. A document
/// checked as a version before the last supported one is named with it, and each path is
/// followed by the versions that are known to declare what it names: `(declared in 68.0)`,
/// or, for a former field or value whose versions contain the version checked,
/// `(declared in 66.0 to 67.0, which the types of 68.0 do not hold)`. The feature adds the
/// variant `UnsupportedApiVersion`, whose message is that of its `UnsupportedApiVersionError`.
///
/// ```text
/// the document holds elements the type does not declare at 67.0: ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub enum ParseComponentError {
    /// No enabled component type has this name.
    UnknownType {
        /// The name that was looked up.
        type_name: String,
    },
    /// The document is not valid for the type.
    Xml(XmlError),
    /// The document holds elements the type does not declare. Only the strict parses,
    /// [`parse_component_strict`] and `parse_component_strict_at`, return it.
    Undeclared(Vec<UndeclaredElement>),
    /// The document declares nothing the type lacks, and holds elements whose text is not a
    /// value the enum of their field declares. Only the strict parses return it.
    UndeclaredValues(Vec<UndeclaredValue>),
    /// The document declares nothing the type lacks, and holds elements that state
    /// `xsi:nil="true"` in a field that cannot be without a value. Only the strict parses
    /// return it.
    NilRequired(Vec<NilRequiredElement>),
    /// The API version is not one of the
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS). Only
    /// [`parse_component_strict_at`] returns it.
    #[cfg(feature = "api-versions")]
    UnsupportedApiVersion(crate::descriptor::UnsupportedApiVersionError),
}

/// Writes the version `found` was checked as, when it is stated, then `before_paths`, the
/// first [`UNDECLARED_DISPLAYED`] of `found`, separated by commas, and how many more there
/// are. `found` gives the path of each and what is reported of it.
fn write_found<'a>(
    f: &mut fmt::Formatter<'_>,
    before_paths: &str,
    found: impl ExactSizeIterator<Item = (&'a str, &'a Reported)>,
) -> fmt::Result {
    let more = found.len().saturating_sub(UNDECLARED_DISPLAYED);
    for (index, (path, reported)) in found.take(UNDECLARED_DISPLAYED).enumerate() {
        if index == 0 {
            reported.write_version(f)?;
            f.write_str(before_paths)?;
        } else {
            f.write_str(", ")?;
        }
        f.write_str(path)?;
        reported.write_declared_in(f)?;
    }
    if more > 0 {
        write!(f, " and {more} more")?;
    }
    Ok(())
}

impl fmt::Display for ParseComponentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownType { type_name } => {
                write!(f, "no metadata component type is named {type_name}")
            }
            Self::Xml(_) => f.write_str("the document is not valid for the type"),
            Self::Undeclared(elements) => {
                f.write_str("the document holds elements the type does not declare")?;
                let found = elements.iter().map(|e| (e.path(), &e.reported));
                write_found(f, ": ", found)
            }
            Self::UndeclaredValues(values) => {
                f.write_str("the document holds enum values the type does not declare")?;
                let found = values.iter().map(|v| (v.path(), &v.reported));
                write_found(f, ", in: ", found)
            }
            Self::NilRequired(elements) => {
                f.write_str(
                    "the document states xsi:nil for elements the type requires a value of: ",
                )?;
                let more = elements.len().saturating_sub(UNDECLARED_DISPLAYED);
                for (index, element) in elements.iter().take(UNDECLARED_DISPLAYED).enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    f.write_str(element.path())?;
                }
                if more > 0 {
                    write!(f, " and {more} more")?;
                }
                Ok(())
            }
            #[cfg(feature = "api-versions")]
            Self::UnsupportedApiVersion(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ParseComponentError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Xml(error) => Some(error),
            Self::UnknownType { .. }
            | Self::Undeclared(_)
            | Self::UndeclaredValues(_)
            | Self::NilRequired(_) => None,
            #[cfg(feature = "api-versions")]
            Self::UnsupportedApiVersion(_) => None,
        }
    }
}

/// The parser and descriptor of the type named `type_name`.
fn lookup(type_name: &str) -> Result<(Parser, &'static TypeDescriptor), ParseComponentError> {
    parser::parser(type_name).ok_or_else(|| ParseComponentError::UnknownType {
        type_name: type_name.to_owned(),
    })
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
/// not declare is ignored, and text an enum of the type does not declare is an error of the
/// read. [`parse_component_strict`] reports every such element and every such text instead.
///
/// The text is scanned once, under [`Limits::DEFAULT`](crate::document::Limits::DEFAULT), and
/// then deserialized; the scan also checks the root element and what follows it, as
/// [`XmlSerializable::from_metadata_xml`] does. Both parse functions read the whole document
/// under the same limits.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnknownType`] when no enabled component type has the name,
/// and [`ParseComponentError::Xml`] when the document is not valid for the type, has a root
/// element of another name, or exceeds a bound of
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT).
pub fn parse_component(
    type_name: &str,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parser, _descriptor) = lookup(type_name)?;
    check_root(xml, parser.root)?;
    Ok((parser.parse)(xml, &Limits::DEFAULT)?)
}

/// Reads the [`Document`] `document` into the generated type whose Salesforce name is
/// `type_name`.
///
/// This is [`Document::read`] for the type that a string names, as [`parse_component`] is
/// [`XmlSerializable::from_metadata_xml`]: an element the type does not declare is ignored, and
/// the text is not scanned again, because [`Document::parse`] checked it.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnknownType`] when no enabled component type has the name,
/// and [`ParseComponentError::Xml`] when the local name of the document's root element is not
/// the type's root element name or the content is not valid for the type.
pub fn read_component(
    type_name: &str,
    document: &Document,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parser, _descriptor) = lookup(type_name)?;
    Ok(document.read_as(parser.root, parser.parse)?)
}

/// Parses the metadata document `xml` into the generated type whose Salesforce name is
/// `type_name`, after checking that the document holds no element and no enum value that the
/// type does not declare and no `xsi:nil` in a field that needs a value.
///
/// The check is [`undeclared_elements`], [`undeclared_values`] and
/// [`nil_required_elements`](crate::descriptor::nil_required_elements) with the type's
/// descriptor, made in one scan of the whole text under
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT); the document is deserialized only
/// when the check finds nothing. A document whose root element has another name is reported
/// as undeclared.
///
/// The results are reported in the order elements, values, nil elements: a document that holds
/// undeclared elements and undeclared values is refused with
/// [`ParseComponentError::Undeclared`], which lists the elements alone;
/// [`ParseComponentError::UndeclaredValues`] is returned only for a document that holds no
/// undeclared element, and [`ParseComponentError::NilRequired`] only for one that holds
/// neither. [`undeclared_values`] gives the values of either document.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnknownType`] when no enabled component type has the name,
/// [`ParseComponentError::Undeclared`] when the document holds an element the type does not
/// declare, [`ParseComponentError::UndeclaredValues`] when it holds no such element and holds
/// an element whose text is not a value the enum of its field declares,
/// [`ParseComponentError::NilRequired`] when it holds neither and holds an element that states
/// `xsi:nil="true"` in a field that cannot be without a value, as
/// [`nil_required_elements`](crate::descriptor::nil_required_elements) finds it, and
/// [`ParseComponentError::Xml`] when the document is not valid for the type.
///
/// [`undeclared_elements`]: crate::descriptor::undeclared_elements
/// [`undeclared_values`]: crate::descriptor::undeclared_values
pub fn parse_component_strict(
    type_name: &str,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parser, descriptor) = lookup(type_name)?;
    parse_declared(parser, undeclared(descriptor, xml)?, xml)
}

/// Parses the metadata document `xml` into the generated type whose Salesforce name is
/// `type_name`, after checking that the document holds no element and no enum value that the
/// type does not declare at the API version `version`, and no `xsi:nil` in a field that needs a
/// value; `version` is the version the document's package
/// states. Only the `api-versions` feature has this function.
///
/// It is [`parse_component_strict`] with the check made by
/// [`undeclared_elements_at`](crate::descriptor::undeclared_elements_at),
/// [`undeclared_values_at`](crate::descriptor::undeclared_values_at) for `version`, and the
/// check of [`nil_required_elements`](crate::descriptor::nil_required_elements) in the same
/// scan. The check is against the types of the last supported version, less what an org is
/// known not to declare at `version`. A type, a field or a value whose history is not known is accepted at
/// every supported version, and an element or a value that an org declared only at earlier
/// versions is refused at every version, because the types do not hold it. A document whose
/// type an org is known not to declare at `version` is reported as undeclared.
///
/// # Errors
///
/// Returns [`ParseComponentError::UnsupportedApiVersion`] when a component type has the name
/// and `version` is not one of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS),
/// and otherwise the errors of [`parse_component_strict`], for what the type does not declare
/// at `version`.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::ApiVersion;
/// use busbar_sf_types::dyn_component::{parse_component_strict_at, ParseComponentError};
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <packageName>unknown</packageName>
/// </ApexClass>"#;
///
/// let Err(ParseComponentError::Undeclared(elements)) =
///     parse_component_strict_at("ApexClass", ApiVersion::new(67), xml)
/// else {
///     panic!("ApexClass declares no packageName");
/// };
/// assert_eq!(elements[0].path(), "ApexClass/packageName");
/// # }
/// ```
#[cfg(feature = "api-versions")]
pub fn parse_component_strict_at(
    type_name: &str,
    version: crate::descriptor::ApiVersion,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    let (parser, descriptor) = lookup(type_name)?;
    crate::descriptor::check_supported(version)
        .map_err(ParseComponentError::UnsupportedApiVersion)?;
    let found = crate::descriptor::undeclared_at(descriptor, version, xml)?;
    parse_declared(parser, found, xml)
}

/// Parses `xml` with `parser` when `found`, what a check of the document found that its type
/// does not declare, is empty.
fn parse_declared(
    parser: Parser,
    found: Undeclared,
    xml: &str,
) -> Result<Box<dyn DynComponent>, ParseComponentError> {
    if !found.elements.is_empty() {
        return Err(ParseComponentError::Undeclared(found.elements));
    }
    if !found.values.is_empty() {
        return Err(ParseComponentError::UndeclaredValues(found.values));
    }
    if !found.nil_required.is_empty() {
        return Err(ParseComponentError::NilRequired(found.nil_required));
    }
    Ok((parser.parse)(xml, &Limits::DEFAULT)?)
}

/// Writes `component` into `document`, changing only what differs from what the type of
/// `component` reads from the document now.
///
/// This is [`Document::update`] for a component whose type is known only at run time: the
/// document is read as the component's type with [`read_component`], and the difference
/// between that value and `component`, both serialized, is applied to the document.
///
/// # Errors
///
/// Returns [`UpdateComponentError::UnknownType`] when no enabled component type is named for
/// the root element of the serialized component, and [`UpdateComponentError::Update`] with
/// the [`UpdateError`] of the failed step otherwise:
/// [`UpdateError::RootMismatch`] when the local name of the document's root element is not
/// the component type's, [`UpdateError::Read`] when the document does not read as the type,
/// [`UpdateError::Serialize`] when a value does not serialize,
/// [`UpdateError::Serialized`] when the serialized component is not a document this crate
/// reads, [`UpdateError::Namespace`] when a prefix declaration or an attribute the update
/// writes is bound to another namespace in the document, [`UpdateError::ExceedsLimits`] when
/// the result exceeds the [`Limits`] the document was parsed under,
/// and [`UpdateError::NotApplied`] when the result lost content of the document or does not
/// read back as the component. The document is unchanged when an error is returned.
///
/// The serialized component is first parsed as a [`Document`] under
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT), to find its root element; the
/// update then reads the serialized texts under the limits of `document`.
pub fn update_component(
    document: &mut Document,
    component: &dyn DynComponent,
) -> Result<(), UpdateComponentError> {
    let new = component
        .erased_to_metadata_xml()
        .map_err(UpdateError::Serialize)?;
    let root = Document::parse(&new)
        .map_err(UpdateError::Serialized)?
        .root_local_name()
        .to_owned();
    if document.root_local_name() != root {
        return Err(UpdateError::RootMismatch { expected: root }.into());
    }
    let current = match read_component(&root, document) {
        Ok(current) => current,
        Err(ParseComponentError::UnknownType { type_name }) => {
            return Err(UpdateComponentError::UnknownType { type_name });
        }
        Err(ParseComponentError::Xml(error)) => return Err(UpdateError::Read(error).into()),
        Err(other) => {
            return Err(UpdateError::Read(XmlError::Deserialize(Box::new(other))).into());
        }
    };
    let base = current
        .erased_to_metadata_xml()
        .map_err(UpdateError::Serialize)?;
    document
        .update_texts(&base, &new, |result| {
            read_component(&root, result)
                .ok()?
                .erased_to_metadata_xml()
                .ok()
        })
        .map_err(UpdateComponentError::Update)
}

/// The error returned by [`update_component`].
///
/// The message of [`Update`](Self::Update) does not repeat the [`UpdateError`], which is
/// reachable through [`source`](std::error::Error::source).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum UpdateComponentError {
    /// No enabled component type is named for the root element of the serialized component.
    #[error("no metadata component type is named {type_name}")]
    UnknownType {
        /// The name that was looked up.
        type_name: String,
    },
    /// The component was not written into the document, as
    /// [`Document::update`] reports it.
    #[error("the component was not written into the document")]
    Update(#[source] UpdateError),
}

impl From<UpdateError> for UpdateComponentError {
    fn from(error: UpdateError) -> Self {
        Self::Update(error)
    }
}
