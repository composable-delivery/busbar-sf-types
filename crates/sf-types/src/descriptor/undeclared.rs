//! [`undeclared_elements`], which finds what a metadata document holds that a type does not
//! declare.

use super::{catalog, FieldDescriptor, FieldTarget, Multiplicity, TypeDescriptor};
use crate::traits::XmlError;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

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
/// ignored. Attributes and text are not checked.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] when the document is not well-formed XML, holds no root
/// element, or holds an element after the root.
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
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    // The names of the open elements, from the root, and the scope of each one's children.
    let mut path: Vec<String> = Vec::new();
    let mut scopes: Vec<Scope> = Vec::new();
    let mut root_seen = false;

    loop {
        let event = reader.read_event().map_err(malformed)?;
        match event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let name = local_name(start)?;
                let scope = if let Some(&parent) = scopes.last() {
                    child_scope(parent, &name, start, &path, &mut found)?
                } else if root_seen {
                    return Err(XmlError::Deserialize(format!(
                        "element `{name}` follows the root element"
                    )));
                } else if descriptor.salesforce_name() == Some(name.as_str()) {
                    Scope::Fields(descriptor)
                } else {
                    found.push(UndeclaredElement { path: name.clone() });
                    Scope::Unchecked
                };
                root_seen = true;
                if matches!(event, Event::Start(_)) {
                    path.push(name);
                    scopes.push(scope);
                }
            }
            Event::End(_) => {
                path.pop();
                scopes.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if !root_seen {
        return Err(XmlError::Deserialize(
            "the document has no root element".to_owned(),
        ));
    }
    if !scopes.is_empty() {
        return Err(XmlError::Deserialize(
            "the document ends inside an open element".to_owned(),
        ));
    }
    Ok(found)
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
        found.push(UndeclaredElement {
            path: format!("{}/{name}", path.join("/")),
        });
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
        let is_xsi_type = key.local_name().as_ref() == b"type"
            && key.prefix().is_some_and(|prefix| prefix.as_ref() == b"xsi");
        if !is_xsi_type {
            continue;
        }
        let value = attribute.unescape_value().map_err(malformed)?;
        let named = value.rsplit(':').next().unwrap_or_default();
        return Ok(catalog()
            .types_named(named)
            .find(|candidate| candidate.extends(declared)));
    }
    Ok(None)
}

/// Returns the local name of an element.
fn local_name(start: &BytesStart<'_>) -> Result<String, XmlError> {
    std::str::from_utf8(start.local_name().as_ref())
        .map(str::to_owned)
        .map_err(malformed)
}

fn malformed(error: impl std::fmt::Display) -> XmlError {
    XmlError::Deserialize(error.to_string())
}
