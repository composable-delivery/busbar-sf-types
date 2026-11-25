//! [`undeclared_elements`], which finds what a metadata document holds that a type does not
//! declare.

use super::{catalog, FieldDescriptor, FieldTarget, Multiplicity, TypeDescriptor};
use crate::document::{scan, Limits, Sink, Token};
use crate::traits::XmlError;
use quick_xml::escape::unescape;
use quick_xml::events::BytesStart;

/// One element of a document that the type it was checked against does not declare.
///
/// [`undeclared_elements`] returns one for each such element, in document order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UndeclaredElement {
    path: String,
}

impl UndeclaredElement {
    /// Returns the element names from the root to the element, joined by `/`, such as
    /// `CustomObject/fields/notAField`.
    ///
    /// Each name is the element's local name; a namespace prefix is not part of it.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// The most elements [`undeclared_elements`] accepts open at once, the root included, and the
/// deepest nesting a typed read follows.
///
/// A document nested deeper is an error for [`undeclared_elements`]. A typed read
/// ([`Document::read`](crate::document::Document::read),
/// [`Document::update`](crate::document::Document::update),
/// [`XmlSerializable::from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml))
/// returns an error for a document nested deeper, whatever [`Limits`](crate::document::Limits)
/// the document was parsed under, because the deserializer recurses on the call stack.
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT) has this value as its `max_depth`.
pub const UNDECLARED_MAX_DEPTH: usize = 128;

/// The longest local name, in bytes, that [`undeclared_elements`] accepts for an element.
///
/// A document holding an element with a longer name is an error.
pub const UNDECLARED_MAX_NAME_LEN: usize = 255;

/// The most elements [`undeclared_elements`] returns.
///
/// When the result reaches this length the function records no more elements, so a result of
/// exactly this length may be incomplete.
pub const UNDECLARED_MAX_REPORTED: usize = 1000;

/// What the children of an open element are checked against.
#[derive(Clone, Copy)]
enum Scope {
    /// Each child must be a field of this type.
    Fields(&'static TypeDescriptor),
    /// The element holds an enum value or a scalar, so every child is undeclared.
    NoChildren,
    /// Nothing inside the element is checked.
    Unchecked,
}

/// Returns every element of the metadata XML document `xml` that the type described by
/// `descriptor` does not declare, in document order.
///
/// The document is read, not deserialized: serde, as [`XmlSerializable::from_metadata_xml`]
/// uses it, ignores an element the Rust type has no field for, and this function reports
/// each one. Nothing is parsed into a value, so a value that would not deserialize is not an
/// error here.
///
/// The root element must be named [`descriptor.salesforce_name()`](TypeDescriptor::salesforce_name);
/// when it is not, the result is the root alone and nothing below it is checked. A child of
/// an element typed by a struct is declared when the struct has a
/// [`field`](TypeDescriptor::field) of that name, the fields merged in from the bases
/// included. An undeclared element is reported once and its content is not read. The
/// children of a declared field are checked against the type it holds: a struct's fields, or,
/// for an enum or a scalar, nothing, so any child there is undeclared. A field of
/// [`Multiplicity::Map`] or of [`FieldTarget::Untyped`] holds content that is not checked.
///
/// An element with an `xsi:type` attribute whose value names a type of the
/// [`catalog`] that [`extends`](TypeDescriptor::extends) the field's type is checked against
/// that type.
///
/// Names are compared by local name: a namespace prefix and every `xmlns` declaration are
/// ignored. Attributes and text are not checked: an attribute is never reported, whether the
/// type declares it as an [attribute field](FieldDescriptor::is_attribute) or not, and a
/// child element is never matched with an attribute field.
///
/// The document is input from outside the process, so the whole text is read under
/// [`Limits::DEFAULT`]: at most [`UNDECLARED_MAX_DEPTH`] elements open at once, a name of at
/// most [`UNDECLARED_MAX_NAME_LEN`] bytes, and the size, attribute and node limits of
/// [`Limits`]. The limits apply to content that is not checked as well, and to the text after
/// the report is full: at most [`UNDECLARED_MAX_REPORTED`] elements are returned, and the
/// function reads on after the last one it returns, so a result of exactly that length may be
/// incomplete but the document has passed every limit.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] when the document is not well-formed XML, holds no root
/// element, holds content after the root other than whitespace, comments and processing
/// instructions, holds a document type declaration, or passes a bound of [`Limits::DEFAULT`].
/// The source of the error for a refused limit states the limit and does not quote the
/// document.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_elements, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Active</status>
///     <packageName>unknown</packageName>
/// </ApexClass>"#;
///
/// let undeclared = undeclared_elements(ApexClass::DESCRIPTOR, xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/packageName");
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
///
/// [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml
pub fn undeclared_elements(
    descriptor: &'static TypeDescriptor,
    xml: &str,
) -> Result<Vec<UndeclaredElement>, XmlError> {
    let mut checker = Checker {
        descriptor,
        found: Vec::new(),
        path: Vec::new(),
        scopes: Vec::new(),
    };
    scan(xml, &Limits::DEFAULT, &mut checker)?;
    Ok(checker.found)
}

/// The [`Sink`] that follows the open elements of a document and records the undeclared ones.
struct Checker {
    descriptor: &'static TypeDescriptor,
    found: Vec<UndeclaredElement>,
    /// The names of the open elements that are checked, from the root. A subtree that is not
    /// checked costs a depth and no name.
    path: Vec<String>,
    /// The scope of the children of each open element, from the root.
    scopes: Vec<Scope>,
}

impl Sink for Checker {
    type Error = XmlError;

    fn token(&mut self, token: Token<'_>, _offset: usize) -> Result<(), XmlError> {
        match token {
            Token::Open { start, empty, .. } => {
                let name = local_name(start);
                let scope = if let Some(&parent) = self.scopes.last() {
                    child_scope(parent, name, start, &self.path, &mut self.found)?
                } else if self.descriptor.salesforce_name() == Some(name) {
                    Scope::Fields(self.descriptor)
                } else {
                    record(
                        &mut self.found,
                        UndeclaredElement {
                            path: name.to_owned(),
                        },
                    );
                    Scope::Unchecked
                };
                if !empty {
                    if !matches!(scope, Scope::Unchecked) {
                        self.path.push(name.to_owned());
                    }
                    self.scopes.push(scope);
                }
            }
            Token::Close(_) => {
                if let Some(scope) = self.scopes.pop() {
                    if !matches!(scope, Scope::Unchecked) {
                        self.path.pop();
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// Adds `element` to `found` unless it already holds [`UNDECLARED_MAX_REPORTED`] elements.
fn record(found: &mut Vec<UndeclaredElement>, element: UndeclaredElement) {
    if found.len() < UNDECLARED_MAX_REPORTED {
        found.push(element);
    }
}

/// Decides whether the child `name` of an element whose children are checked by `parent` is
/// declared, records it when it is not, and returns the scope of its own children.
fn child_scope(
    parent: Scope,
    name: &str,
    start: &BytesStart<'_>,
    path: &[String],
    found: &mut Vec<UndeclaredElement>,
) -> Result<Scope, XmlError> {
    let undeclared = |found: &mut Vec<UndeclaredElement>| {
        record(
            found,
            UndeclaredElement {
                path: format!("{}/{name}", path.join("/")),
            },
        );
        Scope::Unchecked
    };
    match parent {
        Scope::Unchecked => Ok(Scope::Unchecked),
        Scope::NoChildren => Ok(undeclared(found)),
        Scope::Fields(owner) => match owner.field(name) {
            None => Ok(undeclared(found)),
            Some(field) => field_scope(field, start),
        },
    }
}

/// Returns the scope of the children of an element that holds `field`.
fn field_scope(field: &FieldDescriptor, start: &BytesStart<'_>) -> Result<Scope, XmlError> {
    if field.multiplicity() == Multiplicity::Map {
        return Ok(Scope::Unchecked);
    }
    Ok(match field.target() {
        FieldTarget::Untyped => Scope::Unchecked,
        FieldTarget::Scalar(_) => Scope::NoChildren,
        FieldTarget::Type(target) => {
            let declared = target.get();
            if declared.kind() == super::TypeKind::Enum {
                Scope::NoChildren
            } else {
                Scope::Fields(subtype(declared, start)?.unwrap_or(declared))
            }
        }
    })
}

/// Returns the type the element's `xsi:type` attribute names, when the catalog holds a type
/// of that name that extends `declared`.
fn subtype(
    declared: &'static TypeDescriptor,
    start: &BytesStart<'_>,
) -> Result<Option<&'static TypeDescriptor>, XmlError> {
    for attribute in start.attributes() {
        let attribute = attribute.map_err(malformed)?;
        let key = attribute.key;
        let is_xsi_type = key.local_name().as_ref() == "type"
            && key.prefix().is_some_and(|prefix| prefix.as_ref() == "xsi");
        if !is_xsi_type {
            continue;
        }
        let value = unescape(&attribute.value).map_err(malformed)?;
        let named = value.rsplit(':').next().unwrap_or_default();
        return Ok(catalog()
            .types_named(named)
            .find(|candidate| candidate.extends(declared)));
    }
    Ok(None)
}

/// Returns the local name of an element.
fn local_name<'a>(start: &'a BytesStart<'_>) -> &'a str {
    start.local_name().into_inner()
}

fn malformed(error: impl std::error::Error + Send + Sync + 'static) -> XmlError {
    XmlError::Deserialize(Box::new(error))
}
