//! [`undeclared_elements`] and [`undeclared_values`], which find what a metadata document holds
//! that a type does not declare: elements, and the values of enums.

use super::{
    catalog, FieldDescriptor, FieldTarget, Multiplicity, TypeDescriptor, TypeKind, TypeRef,
};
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

/// One element of a document whose text is not a value that the enum of its field declares.
///
/// [`undeclared_values`] returns one for each such element, in document order. It holds where
/// the value is, which enum it was checked against and the text that was read.
/// [`path`](Self::path) and [`enum_type`](Self::enum_type) name nothing of the document but
/// its element names; [`text`](Self::text) is text of the document, for a caller that may
/// quote it. The [`Debug`](std::fmt::Debug) output shows the path and the enum's name and
/// not the text.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct UndeclaredValue {
    path: String,
    enum_type: TypeRef,
    text: String,
}

impl std::fmt::Debug for UndeclaredValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UndeclaredValue")
            .field("path", &self.path)
            .field("enum_type", &self.enum_type().rust_name())
            .finish_non_exhaustive()
    }
}

impl UndeclaredValue {
    /// Returns the element names from the root to the element that holds the value, joined by
    /// `/`, such as `CustomObject/fields/type`.
    ///
    /// Each name is the element's local name; a namespace prefix is not part of it. It has the
    /// form of [`UndeclaredElement::path`].
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the descriptor of the enum the element's field holds, whose
    /// [`declared_values`](TypeDescriptor::declared_values) do not include the element's text.
    ///
    /// Its [`rust_name`](TypeDescriptor::rust_name) and
    /// [`salesforce_name`](TypeDescriptor::salesforce_name) name the enum.
    #[must_use]
    pub fn enum_type(&self) -> &'static TypeDescriptor {
        self.enum_type.get()
    }

    /// Returns the text of the element, which the enum does not declare: its character data
    /// and CDATA sections, with entity references resolved, as [`undeclared_values`] compared
    /// it.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The most elements [`undeclared_elements`] and [`undeclared_values`] accept open at once,
/// the root included, and the deepest nesting a typed read follows.
///
/// A document nested deeper is an error for both functions. A typed read
/// ([`Document::read`](crate::document::Document::read),
/// [`Document::update`](crate::document::Document::update),
/// [`XmlSerializable::from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml))
/// returns an error for a document nested deeper, whatever [`Limits`](crate::document::Limits)
/// the document was parsed under, because the deserializer recurses on the call stack.
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT) has this value as its `max_depth`.
pub const UNDECLARED_MAX_DEPTH: usize = 128;

/// The longest local name, in bytes, that [`undeclared_elements`] and [`undeclared_values`]
/// accept for an element.
///
/// A document holding an element with a longer name is an error.
pub const UNDECLARED_MAX_NAME_LEN: usize = 255;

/// The most elements [`undeclared_elements`] returns, and the most [`undeclared_values`]
/// returns.
///
/// When a result reaches this length the function records no more, so a result of exactly
/// this length may be incomplete.
pub const UNDECLARED_MAX_REPORTED: usize = 1000;

/// What an open element is checked against.
#[derive(Clone, Copy)]
enum Scope {
    /// Each child must be a field of this type.
    Fields(&'static TypeDescriptor),
    /// The element holds a value of this enum: every child is undeclared, and its text must be
    /// one of the enum's declared values.
    Value(&'static TypeDescriptor),
    /// The element holds a scalar, so every child is undeclared.
    NoChildren,
    /// Nothing inside the element is checked.
    Unchecked,
}

/// What one scan of a document found that a type does not declare.
#[derive(Debug, Default)]
pub(crate) struct Undeclared {
    /// What [`undeclared_elements`] returns.
    pub(crate) elements: Vec<UndeclaredElement>,
    /// What [`undeclared_values`] returns.
    pub(crate) values: Vec<UndeclaredValue>,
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
/// child element is never matched with an attribute field. [`undeclared_values`] checks the
/// text of the elements that hold an enum.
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
    Ok(undeclared(descriptor, xml)?.elements)
}

/// Returns every element of the metadata XML document `xml` whose field, in the type
/// described by `descriptor`, holds a generated enum and whose text is not a value the enum
/// declares, in document order.
///
/// The document is read, not deserialized: a typed read, such as
/// [`XmlSerializable::from_metadata_xml`], keeps text an enum does not declare in the enum's
/// catch-all variant, and this function reports each element that holds such text. The text
/// itself is not returned.
///
/// The elements are found as [`undeclared_elements`] finds them, with the same root rule,
/// `xsi:type` rule and local-name comparison, and nothing is checked inside an element that
/// function reports or does not check. An element is checked when its field's
/// [`target`](FieldDescriptor::target) is a type of [`TypeKind::Enum`], whether the field
/// holds [one value](Multiplicity::One) or is a [list](Multiplicity::List), which the document
/// writes as one element per item. Each such element is judged alone:
///
/// | Text of the element | Reported |
/// |---|---|
/// | one of the enum's [`declared_values`](TypeDescriptor::declared_values), exactly | no |
/// | empty or only whitespace, including an empty-element tag | no |
/// | any other text, including a declared value with whitespace around it | yes |
///
/// This is what a typed read does with the same text: a declared value is matched exactly and
/// without trimming, so a value the enum was given because documents write it, such as one in
/// lower case, is declared and its other spellings are not. Empty and whitespace-only text is
/// not a value: a typed read gives `None` for it in an optional field and refuses it anywhere
/// else, and this function leaves both to the read.
///
/// The text of an element is its character data and CDATA sections, in order, with entity and
/// character references resolved; comments, processing instructions and child elements add
/// nothing to it. An `xsi:nil` attribute is not consulted: a nil element holds no text and so
/// no value, and one that does hold text is checked like any other element.
///
/// A descriptor of [`TypeKind::Enum`] built with [`TypeDescriptor::new`] and given no
/// [`declared_values`](TypeDescriptor::with_declared_values) declares none, so every element
/// that holds it and has text is reported.
///
/// The whole text is read under [`Limits::DEFAULT`], as [`undeclared_elements`] reads it, and
/// at most [`UNDECLARED_MAX_REPORTED`] elements are returned: the function reads on after the
/// last one it returns, so a result of exactly that length may be incomplete but the document
/// has passed every limit.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] in the cases [`undeclared_elements`] does.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_values, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Retired</status>
/// </ApexClass>"#;
///
/// let undeclared = undeclared_values(ApexClass::DESCRIPTOR, xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/status");
/// assert_eq!(undeclared[0].enum_type().rust_name(), "ApexCodeUnitStatus");
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
///
/// [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml
pub fn undeclared_values(
    descriptor: &'static TypeDescriptor,
    xml: &str,
) -> Result<Vec<UndeclaredValue>, XmlError> {
    Ok(undeclared(descriptor, xml)?.values)
}

/// Scans `xml` once and returns both what [`undeclared_elements`] and what
/// [`undeclared_values`] return for `descriptor`.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] in the cases [`undeclared_elements`] does.
pub(crate) fn undeclared(
    descriptor: &'static TypeDescriptor,
    xml: &str,
) -> Result<Undeclared, XmlError> {
    let mut checker = Checker {
        descriptor,
        found: Undeclared::default(),
        path: Vec::new(),
        scopes: Vec::new(),
        text: String::new(),
    };
    scan(xml, &Limits::DEFAULT, &mut checker)?;
    Ok(checker.found)
}

/// The [`Sink`] that follows the open elements of a document and records the undeclared ones
/// and the undeclared enum values.
struct Checker {
    descriptor: &'static TypeDescriptor,
    found: Undeclared,
    /// The names of the open elements that are checked, from the root. A subtree that is not
    /// checked costs a depth and no name.
    path: Vec<String>,
    /// The scope of each open element, from the root.
    scopes: Vec<Scope>,
    /// The text read so far of the innermost open element, when its scope is
    /// [`Scope::Value`]. Such an element has no checked element inside it, so one buffer
    /// serves every one of them.
    text: String,
}

impl Checker {
    /// Whether text read now belongs to an element that holds an enum value.
    fn reads_value(&self) -> bool {
        matches!(self.scopes.last(), Some(Scope::Value(_)))
    }

    fn open(&mut self, start: &BytesStart<'_>, empty: bool) -> Result<(), XmlError> {
        let name = local_name(start);
        let scope = if let Some(&parent) = self.scopes.last() {
            child_scope(parent, name, start, &self.path, &mut self.found.elements)?
        } else if self.descriptor.salesforce_name() == Some(name) {
            Scope::Fields(self.descriptor)
        } else {
            record(
                &mut self.found.elements,
                UndeclaredElement {
                    path: name.to_owned(),
                },
            );
            Scope::Unchecked
        };
        // An empty-element tag holds no text, which is not a value, and has no end tag.
        if empty {
            return Ok(());
        }
        match scope {
            Scope::Unchecked => {}
            Scope::Value(_) => {
                self.text.clear();
                self.path.push(name.to_owned());
            }
            Scope::Fields(_) | Scope::NoChildren => self.path.push(name.to_owned()),
        }
        self.scopes.push(scope);
        Ok(())
    }

    fn close(&mut self) {
        let Some(scope) = self.scopes.pop() else {
            return;
        };
        if let Scope::Value(enum_type) = scope {
            if !is_declared_or_blank(enum_type, &self.text) {
                record(
                    &mut self.found.values,
                    UndeclaredValue {
                        path: self.path.join("/"),
                        enum_type: TypeRef::new(enum_type),
                        text: self.text.clone(),
                    },
                );
            }
        }
        if !matches!(scope, Scope::Unchecked) {
            self.path.pop();
        }
    }
}

impl Sink for Checker {
    type Error = XmlError;

    fn token(&mut self, token: Token<'_>, _offset: usize) -> Result<(), XmlError> {
        match token {
            Token::Open { start, empty, .. } => self.open(start, empty)?,
            Token::Close(_) => self.close(),
            Token::Text(raw) if self.reads_value() => {
                self.text.push_str(&unescape(raw).map_err(malformed)?);
            }
            Token::CData(raw) if self.reads_value() => self.text.push_str(cdata_content(raw)),
            _ => {}
        }
        Ok(())
    }
}

/// Whether a typed read of `text` as `enum_type` gives a declared variant, or gives no value
/// because the text is blank.
///
/// It decides as the reader of a generated enum does: the declared values are compared exactly
/// first, and only then is text that is empty or whitespace taken for no value.
fn is_declared_or_blank(enum_type: &TypeDescriptor, text: &str) -> bool {
    enum_type.declared_values().contains(&text) || text.trim().is_empty()
}

/// Returns what a CDATA section, written as `<![CDATA[...]]>`, holds.
fn cdata_content(raw: &str) -> &str {
    raw.strip_prefix("<![CDATA[")
        .and_then(|rest| rest.strip_suffix("]]>"))
        .unwrap_or(raw)
}

/// Adds `item` to `found` unless it already holds [`UNDECLARED_MAX_REPORTED`] items.
fn record<T>(found: &mut Vec<T>, item: T) {
    if found.len() < UNDECLARED_MAX_REPORTED {
        found.push(item);
    }
}

/// Decides whether the child `name` of an element whose scope is `parent` is declared, records
/// it when it is not, and returns its own scope.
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
        Scope::Value(_) | Scope::NoChildren => Ok(undeclared(found)),
        Scope::Fields(owner) => match owner.field(name) {
            None => Ok(undeclared(found)),
            Some(field) => field_scope(field, start),
        },
    }
}

/// Returns the scope of an element that holds `field`.
fn field_scope(field: &FieldDescriptor, start: &BytesStart<'_>) -> Result<Scope, XmlError> {
    if field.multiplicity() == Multiplicity::Map {
        return Ok(Scope::Unchecked);
    }
    Ok(match field.target() {
        FieldTarget::Untyped => Scope::Unchecked,
        FieldTarget::Scalar(_) => Scope::NoChildren,
        FieldTarget::Type(target) => {
            let declared = target.get();
            if declared.kind() == TypeKind::Enum {
                Scope::Value(declared)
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
