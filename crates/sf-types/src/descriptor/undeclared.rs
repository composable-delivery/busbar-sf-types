//! [`undeclared_elements`] and [`undeclared_values`], which find what a metadata document holds
//! that a type does not declare: elements, and the values of enums.

// What a document is checked as: with the `api-versions` feature an API version, and without
// it the declarations of the types alone. Both files define `At` and `Reported`.
#[cfg_attr(feature = "api-versions", path = "undeclared/at_version.rs")]
pub(super) mod at;
pub(crate) mod message;

use super::{
    catalog, FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
    TypeKind, TypeRef,
};
use crate::document::{scan, Limits, Sink, Token};
use crate::traits::XmlError;
use at::{At, Reported};
use quick_xml::escape::unescape;
use quick_xml::events::BytesStart;

/// One element or attribute of a document that the type it was checked against does not
/// declare.
///
/// [`undeclared_elements`] returns one for each such element and attribute, in document order.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct UndeclaredElement {
    path: String,
    pub(crate) reported: Reported,
}

impl UndeclaredElement {
    /// Returns the element names from the root to the element, joined by `/`, such as
    /// `CustomObject/fields/notAField`.
    ///
    /// Each name is the element's local name; a namespace prefix is not part of it. The path
    /// of an attribute is that of its element, then `/@` and the attribute's name as the
    /// document writes it, such as `CustomObject/fields/@notAnAttribute`.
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
    pub(crate) reported: Reported,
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

/// One element of a document that states `xsi:nil="true"` and whose field cannot be without a
/// value.
///
/// [`nil_required_elements`] returns one for each such element, in document order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NilRequiredElement {
    path: String,
}

impl NilRequiredElement {
    /// Returns the element names from the root to the element, joined by `/`, such as
    /// `ProfilePasswordPolicy/profile`.
    ///
    /// Each name is the element's local name. It has the form of
    /// [`UndeclaredElement::path`].
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// The most elements the document checks accept open at once, the root included, and the
/// deepest nesting a typed read follows.
///
/// The document checks are [`undeclared_elements`], [`undeclared_values`] and
/// [`nil_required_elements`]. A document nested deeper is an error for each. A typed read
/// ([`Document::read`](crate::document::Document::read),
/// [`Document::update`](crate::document::Document::update),
/// [`XmlSerializable::from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml))
/// returns an error for a document nested deeper, whatever [`Limits`](crate::document::Limits)
/// the document was parsed under, because the deserializer recurses on the call stack.
/// [`Limits::DEFAULT`](crate::document::Limits::DEFAULT) has this value as its `max_depth`.
pub const UNDECLARED_MAX_DEPTH: usize = 128;

/// The longest local name, in bytes, that the document checks accept for an element.
///
/// The document checks are [`undeclared_elements`], [`undeclared_values`] and
/// [`nil_required_elements`]. A document holding an element with a longer name is an error.
pub const UNDECLARED_MAX_NAME_LEN: usize = 255;

/// The most results each of [`undeclared_elements`], [`undeclared_values`] and
/// [`nil_required_elements`] returns.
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
    /// What [`nil_required_elements`] returns.
    pub(crate) nil_required: Vec<NilRequiredElement>,
}

/// Returns every element of the metadata XML document `xml` that the type described by
/// `descriptor` does not declare, in document order.
///
/// The document is read, not deserialized: a typed read, such as
/// [`XmlSerializable::from_metadata_xml`], refuses a document that holds such an element with
/// [`XmlError::Undeclared`], which lists what this function returns. Nothing is parsed into a
/// value, so a value that would not deserialize is not an error here.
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
/// With the `api-versions` feature on, the result is that of `undeclared_elements_at` for the
/// last of the `SUPPORTED_API_VERSIONS`.
///
/// Names are compared by local name: a namespace prefix and every `xmlns` declaration are
/// ignored. A child element is never matched with an attribute field.
///
/// An attribute of a checked element is reported, with the path of its element followed by
/// `/@` and its name, such as `LightningComponentBundle/targets/@notAnAttribute`, unless it
/// is a namespace declaration, has the prefix `xsi`, or is an
/// [attribute field](FieldDescriptor::is_attribute) of the struct the element holds. An
/// element that holds a scalar or an enum declares no attribute.
///
/// Text is not checked here: [`undeclared_values`] checks the text of the elements that hold
/// an enum, and a typed read refuses text between the child elements of a struct.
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
/// [`XmlSerializable::from_metadata_xml`], refuses a document that holds such text with
/// [`XmlError::UndeclaredValues`] when it holds no undeclared element, and this function
/// returns each element that holds such text, with its path, for either document.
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
/// With the `api-versions` feature on, the result is that of `undeclared_values_at` for the
/// last of the `SUPPORTED_API_VERSIONS`.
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

/// Returns every element of the metadata XML document `xml` that states `xsi:nil="true"` and
/// whose field, in the type described by `descriptor`, cannot be without a value, in document
/// order.
///
/// An org writes an element that has no value as `<profile xsi:nil="true"/>`. A typed read,
/// such as [`XmlSerializable::from_metadata_xml`], gives `None` for it in an optional field.
/// In a field that is not optional it has nothing to give, and refuses the document with
/// [`XmlError::NilRequired`] when it holds nothing undeclared. This function returns each such
/// element, so that the type can be corrected to declare the field optional.
///
/// The elements are found as [`undeclared_elements`] finds them, with the same root rule and
/// local-name comparison, and nothing is checked inside an element that function reports or
/// does not check. A declared element is reported when its attribute `xsi:nil` is `true` or
/// `1` and its field is not one of these:
///
/// | Field | A nil element is |
/// |---|---|
/// | [`Presence::Optional`] and [`Multiplicity::One`] | read as `None` |
/// | a [`ScalarKind::XsiValue`] | kept, with the attribute |
/// | [`FieldTarget::Untyped`] or [`Multiplicity::Map`] | not checked |
///
/// The whole text is read under [`Limits::DEFAULT`], as [`undeclared_elements`] reads it, and
/// at most [`UNDECLARED_MAX_REPORTED`] elements are returned.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] in the cases [`undeclared_elements`] does.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{nil_required_elements, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata"
///     xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
///     <apiVersion xsi:nil="true"/>
/// </ApexClass>"#;
///
/// let nil = nil_required_elements(ApexClass::DESCRIPTOR, xml)?;
/// assert_eq!(nil.len(), 1);
/// assert_eq!(nil[0].path(), "ApexClass/apiVersion");
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
///
/// [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml
pub fn nil_required_elements(
    descriptor: &'static TypeDescriptor,
    xml: &str,
) -> Result<Vec<NilRequiredElement>, XmlError> {
    Ok(undeclared(descriptor, xml)?.nil_required)
}

/// Scans `xml` once and returns what [`undeclared_elements`], [`undeclared_values`] and
/// [`nil_required_elements`] return for `descriptor`.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] in the cases [`undeclared_elements`] does.
fn undeclared(descriptor: &'static TypeDescriptor, xml: &str) -> Result<Undeclared, XmlError> {
    check(descriptor, At::latest(), xml, &Limits::DEFAULT)
}

/// Scans `xml` once under `limits` and refuses a document that holds what the type described
/// by `descriptor` does not declare. Every typed read makes this check before it deserializes.
///
/// The one scan checks all of this: that the text is well-formed, within `limits`, holds a
/// root element and no document type declaration, and holds nothing after the root but
/// whitespace, comments and processing instructions; that the root element is named
/// [`descriptor.salesforce_name()`](TypeDescriptor::salesforce_name); and what
/// [`undeclared_elements`], [`undeclared_values`] and [`nil_required_elements`] find.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] in the cases [`undeclared_elements`] does, with `limits`
/// for [`Limits::DEFAULT`], and otherwise the error of [`Undeclared::into_result`]. A root
/// element of another name is an [`XmlError::Undeclared`] that lists the root alone.
pub(crate) fn check_declared(
    descriptor: &'static TypeDescriptor,
    xml: &str,
    limits: &Limits,
) -> Result<(), XmlError> {
    check(descriptor, At::latest(), xml, limits)?.into_result()
}

impl Undeclared {
    /// Returns the error for the first kind of finding that is not empty, in the order
    /// elements, values, nil elements.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Undeclared`] when an element is undeclared,
    /// [`XmlError::UndeclaredValues`] when none is and an enum value is undeclared, and
    /// [`XmlError::NilRequired`] when neither is and an element states `xsi:nil` in a field
    /// that needs a value.
    pub(crate) fn into_result(self) -> Result<(), XmlError> {
        if !self.elements.is_empty() {
            return Err(XmlError::Undeclared(self.elements));
        }
        if !self.values.is_empty() {
            return Err(XmlError::UndeclaredValues(self.values));
        }
        if !self.nil_required.is_empty() {
            return Err(XmlError::NilRequired(self.nil_required));
        }
        Ok(())
    }
}

/// Scans `xml` once under `limits` and returns what the type described by `descriptor` does
/// not declare when the document is checked as `at`.
fn check(
    descriptor: &'static TypeDescriptor,
    at: At,
    xml: &str,
    limits: &Limits,
) -> Result<Undeclared, XmlError> {
    let mut checker = Checker {
        descriptor,
        at,
        found: Undeclared::default(),
        path: Vec::new(),
        scopes: Vec::new(),
        text: String::new(),
    };
    scan(xml, limits, &mut checker)?;
    Ok(checker.found)
}

/// The [`Sink`] that follows the open elements of a document and records the undeclared ones
/// and the undeclared enum values.
struct Checker {
    descriptor: &'static TypeDescriptor,
    /// What the document is checked as.
    at: At,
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

    /// The path of the child `name` of the innermost open element that is checked.
    fn path_of(&self, name: &str) -> String {
        let mut path = self.path.join("/");
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(name);
        path
    }

    fn open(&mut self, start: &BytesStart<'_>, empty: bool) -> Result<(), XmlError> {
        let name = local_name(start);
        let checked = match self.scopes.last() {
            Some(&parent) => child_scope(parent, name, start, self.at)?,
            None => root_scope(self.descriptor, name, self.at),
        };
        let requires_value = match self.scopes.last() {
            Some(Scope::Fields(owner)) => owner.field(name).is_some_and(requires_value),
            _ => false,
        };
        if checked.is_ok() && requires_value && states_nil(start)? {
            let path = self.path_of(name);
            record(&mut self.found.nil_required, NilRequiredElement { path });
        }
        let scope = checked.unwrap_or_else(|reported| {
            let path = self.path_of(name);
            record(
                &mut self.found.elements,
                UndeclaredElement { path, reported },
            );
            Scope::Unchecked
        });
        self.check_attributes(scope, name, start)?;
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

    /// Records each attribute of the element `name`, whose scope is `scope`, that the type
    /// does not declare, with the path of the element followed by `/@` and the attribute's
    /// name as the document writes it.
    ///
    /// A namespace declaration and an attribute with the prefix `xsi` are markup of the
    /// document and are never recorded. Any other attribute is declared only when the element
    /// holds a struct with an [attribute field](FieldDescriptor::is_attribute) of that name.
    /// The attributes of an element that is not checked are not checked.
    fn check_attributes(
        &mut self,
        scope: Scope,
        name: &str,
        start: &BytesStart<'_>,
    ) -> Result<(), XmlError> {
        if matches!(scope, Scope::Unchecked) {
            return Ok(());
        }
        for attribute in start.attributes() {
            let key = attribute.map_err(malformed)?.key;
            if key.as_namespace_binding().is_some()
                || key.prefix().is_some_and(|prefix| prefix.as_ref() == "xsi")
            {
                continue;
            }
            let attribute: &str = key.as_ref();
            let declared = match scope {
                Scope::Fields(owner) => attribute_field(owner, attribute)
                    .ok_or_else(|| self.at.unknown_field(owner, attribute))
                    .and_then(|field| self.at.holds_field(owner, field)),
                Scope::Value(_) | Scope::NoChildren | Scope::Unchecked => Err(self.at.undeclared()),
            };
            if let Err(reported) = declared {
                let path = format!("{}/@{attribute}", self.path_of(name));
                record(
                    &mut self.found.elements,
                    UndeclaredElement { path, reported },
                );
            }
        }
        Ok(())
    }

    fn close(&mut self) {
        let Some(scope) = self.scopes.pop() else {
            return;
        };
        if let Scope::Value(enum_type) = scope {
            if let Err(reported) = value_or_blank(enum_type, &self.text, self.at) {
                record(
                    &mut self.found.values,
                    UndeclaredValue {
                        path: self.path.join("/"),
                        enum_type: TypeRef::new(enum_type),
                        text: self.text.clone(),
                        reported,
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

/// Checks that a typed read of `text` as `enum_type` gives a declared variant that `at` holds,
/// or gives no value because the text is blank.
///
/// It decides as the reader of a generated enum does: the declared values are compared exactly
/// first, and only then is text that is empty or whitespace taken for no value.
fn value_or_blank(enum_type: &TypeDescriptor, text: &str, at: At) -> Checked<()> {
    if enum_type.declared_values().contains(&text) {
        at.holds_value(enum_type, text)
    } else if text.trim().is_empty() {
        Ok(())
    } else {
        Err(at.unknown_value(enum_type, text))
    }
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

/// What a check of one element or one value gives: `T` when it is declared, and otherwise
/// what is reported of it.
type Checked<T> = Result<T, Reported>;

/// Returns the scope of the root element `name` of a document of the type `descriptor`.
fn root_scope(descriptor: &'static TypeDescriptor, name: &str, at: At) -> Checked<Scope> {
    if descriptor.salesforce_name() != Some(name) {
        return Err(at.undeclared());
    }
    at.holds_type(descriptor)?;
    Ok(Scope::Fields(descriptor))
}

/// Returns the scope of the child `name` of an element whose scope is `parent`.
fn child_scope(
    parent: Scope,
    name: &str,
    start: &BytesStart<'_>,
    at: At,
) -> Result<Checked<Scope>, XmlError> {
    match parent {
        Scope::Unchecked => Ok(Ok(Scope::Unchecked)),
        Scope::Value(_) | Scope::NoChildren => Ok(Err(at.undeclared())),
        Scope::Fields(owner) => match owner.field(name) {
            None => Ok(Err(at.unknown_field(owner, name))),
            Some(field) => field_scope(owner, field, start, at),
        },
    }
}

/// Returns the scope of an element that holds `field`, a field of `owner`.
fn field_scope(
    owner: &TypeDescriptor,
    field: &FieldDescriptor,
    start: &BytesStart<'_>,
    at: At,
) -> Result<Checked<Scope>, XmlError> {
    if let Err(reported) = at.holds_field(owner, field) {
        return Ok(Err(reported));
    }
    if field.multiplicity() == Multiplicity::Map {
        return Ok(Ok(Scope::Unchecked));
    }
    // The type the element holds, and the scope of an element that holds it.
    let (held, scope): (
        &'static TypeDescriptor,
        fn(&'static TypeDescriptor) -> Scope,
    ) = match field.target() {
        FieldTarget::Untyped => return Ok(Ok(Scope::Unchecked)),
        FieldTarget::Scalar(_) => return Ok(Ok(Scope::NoChildren)),
        FieldTarget::Type(target) if target.get().kind() == TypeKind::Enum => {
            (target.get(), Scope::Value)
        }
        FieldTarget::Type(target) => {
            let declared = target.get();
            (subtype(declared, start)?.unwrap_or(declared), Scope::Fields)
        }
    };
    Ok(at.holds_type(held).map(|()| scope(held)))
}

/// Returns the attribute field of `owner` for the attribute a document writes as `attribute`.
fn attribute_field(owner: &TypeDescriptor, attribute: &str) -> Option<&'static FieldDescriptor> {
    owner
        .fields()
        .iter()
        .find(|field| field.wire_name().strip_prefix('@') == Some(attribute))
}

/// Whether an element that holds `field` cannot state `xsi:nil`: the field is checked and has
/// no way to hold an absent value.
fn requires_value(field: &FieldDescriptor) -> bool {
    let unchecked = field.multiplicity() == Multiplicity::Map
        || matches!(
            field.target(),
            FieldTarget::Untyped | FieldTarget::Scalar(ScalarKind::XsiValue)
        );
    let optional =
        field.presence() == Presence::Optional && field.multiplicity() == Multiplicity::One;
    !unchecked && !optional
}

/// Whether the element's `xsi:nil` attribute is `true` or `1`.
fn states_nil(start: &BytesStart<'_>) -> Result<bool, XmlError> {
    for attribute in start.attributes() {
        let attribute = attribute.map_err(malformed)?;
        let key = attribute.key;
        let is_xsi_nil = key.local_name().as_ref() == "nil"
            && key.prefix().is_some_and(|prefix| prefix.as_ref() == "xsi");
        if is_xsi_nil {
            let value = unescape(&attribute.value).map_err(malformed)?;
            return Ok(matches!(value.trim(), "true" | "1"));
        }
    }
    Ok(false)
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
