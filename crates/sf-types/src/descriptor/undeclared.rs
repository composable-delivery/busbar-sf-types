//! [`undeclared_elements`] and [`undeclared_values`], which find what a metadata document holds
//! that a type does not declare at an API version: elements, and the values of enums.

use super::api_version::check_supported;
use super::{
    catalog, ApiVersion, FieldDescriptor, FieldTarget, Multiplicity, TypeDescriptor, TypeKind,
    TypeRef, VersionRange,
};
use crate::document::{scan, Limits, Sink, Token};
use crate::traits::XmlError;
use quick_xml::escape::unescape;
use quick_xml::events::BytesStart;
use std::fmt;

/// One element of a document that the type it was checked against does not declare at the API
/// version it was checked as.
///
/// [`undeclared_elements`] returns one for each such element, in document order. Its
/// [`Display`](fmt::Display) is the path, followed by the versions that declare the element
/// when any is known:
///
/// | [`declared_in`](Self::declared_in) | Text |
/// |---|---|
/// | `None` | `CustomObject/notAField` |
/// | versions without the [`version`](Self::version) checked | `ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)` |
/// | versions with it, which is so only for a [former field](TypeDescriptor::former_fields) | the path and `(declared in 66.0 to 67.0, which the types of 68.0 do not hold)`, where `68.0` is [`API_VERSION`](crate::API_VERSION) |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UndeclaredElement {
    path: String,
    version: ApiVersion,
    declared_in: Option<VersionRange>,
}

impl fmt::Display for UndeclaredElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)?;
        write_declared_in(f, self.declared_in, self.version)
    }
}

/// Writes ` (declared in ...)` for what is reported at `version` with `declared_in`.
fn write_declared_in(
    f: &mut fmt::Formatter<'_>,
    declared_in: Option<VersionRange>,
    version: ApiVersion,
) -> fmt::Result {
    match declared_in {
        None => Ok(()),
        Some(versions) if versions.contains(version) => write!(
            f,
            " (declared in {versions}, which the types of {} do not hold)",
            crate::API_VERSION
        ),
        Some(versions) => write!(f, " (declared in {versions})"),
    }
}

impl UndeclaredElement {
    /// Returns the API version the document was checked as.
    #[must_use]
    pub fn version(&self) -> ApiVersion {
        self.version
    }

    /// Returns the element names from the root to the element, joined by `/`, such as
    /// `CustomObject/fields/notAField`.
    ///
    /// Each name is the element's local name; a namespace prefix is not part of it.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the API versions that are known to declare the element; `None` when no version
    /// is known to.
    ///
    /// | Element | Versions |
    /// |---|---|
    /// | a child that is a field of its parent's type, whose range does not contain the version checked | the field's [`versions`](FieldDescriptor::versions) |
    /// | a child that is a field of its parent's type, and that holds a type whose range does not contain the version checked | that type's [`versions`](TypeDescriptor::versions) |
    /// | the root, named for the type, whose range does not contain the version checked | the type's [`versions`](TypeDescriptor::versions) |
    /// | a child named for one of the [`former_fields`](TypeDescriptor::former_fields) of its parent's type | the former field's versions, which can contain the version checked |
    /// | any other element | `None` |
    #[must_use]
    pub fn declared_in(&self) -> Option<VersionRange> {
        self.declared_in
    }
}

/// One element of a document whose text is not a value that the enum of its field declares at
/// the API version the document was checked as.
///
/// [`undeclared_values`] returns one for each such element, in document order. It holds where
/// the value is, which enum it was checked against and the text that was read.
/// [`path`](Self::path) and [`enum_type`](Self::enum_type) name nothing of the document but
/// its element names; [`text`](Self::text) is text of the document, for a caller that may
/// quote it. The [`Debug`](std::fmt::Debug) output shows the path, the enum's name, the
/// version checked and the versions that declare the value, and not the text. The
/// [`Display`](fmt::Display) is the path and the versions, in the form of
/// [`UndeclaredElement`]'s, and not the text.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct UndeclaredValue {
    path: String,
    enum_type: TypeRef,
    text: String,
    version: ApiVersion,
    declared_in: Option<VersionRange>,
}

impl fmt::Debug for UndeclaredValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UndeclaredValue")
            .field("path", &self.path)
            .field("enum_type", &self.enum_type().rust_name())
            .field("version", &self.version)
            .field("declared_in", &self.declared_in)
            .finish_non_exhaustive()
    }
}

impl fmt::Display for UndeclaredValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.path)?;
        write_declared_in(f, self.declared_in, self.version)
    }
}

impl UndeclaredValue {
    /// Returns the API version the document was checked as.
    #[must_use]
    pub fn version(&self) -> ApiVersion {
        self.version
    }

    /// Returns the element names from the root to the element that holds the value, joined by
    /// `/`, such as `CustomObject/fields/type`.
    ///
    /// Each name is the element's local name; a namespace prefix is not part of it. It has the
    /// form of [`UndeclaredElement::path`].
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the descriptor of the enum the element's field holds, which does not declare
    /// the element's text at the version the document was checked as.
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

    /// Returns the API versions that are known to declare the text for the enum; `None` when
    /// no version is known to.
    ///
    /// | Text | Versions |
    /// |---|---|
    /// | one of the enum's [`declared_values`](TypeDescriptor::declared_values), whose range does not contain the version checked | the value's [versions](TypeDescriptor::value_versions) |
    /// | one of the enum's [`former_values`](TypeDescriptor::former_values) | the former value's versions, which can contain the version checked |
    /// | any other text | `None` |
    #[must_use]
    pub fn declared_in(&self) -> Option<VersionRange> {
        self.declared_in
    }
}

/// What a check of one element or one value gives: `T` when it is accepted at the version the
/// document is checked as, and otherwise the `declared_in` of what is reported.
type Checked<T> = Result<T, Option<VersionRange>>;

/// Accepts what states `versions` at `version`: a range that is not known, or one that
/// contains the version.
fn at_version(versions: Option<VersionRange>, version: ApiVersion) -> Checked<()> {
    match versions {
        Some(versions) if !versions.contains(version) => Err(Some(versions)),
        Some(_) | None => Ok(()),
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
/// `descriptor` does not declare at the API version `version`, in document order.
///
/// `version` is the version the document's package states, as its `package.xml` does; the org
/// reads the document as that version.
///
/// The types are those of the last supported version, and the history of most of them is not
/// known. What is declared at `version` is therefore what the types declare, less what an org
/// is known not to declare at `version`: a type or a field whose
/// [`versions`](TypeDescriptor::versions) are a range that does not contain `version`. A
/// type or a field whose versions are `None` is checked as at the last version. This is not
/// the declarations of `version`: a field that the org declared at `version` and that the
/// types do not hold is reported at every version, because the Rust type cannot hold it.
///
/// | Element | Reported when | [`declared_in`](UndeclaredElement::declared_in) |
/// |---|---|---|
/// | the root | it is not named [`descriptor.salesforce_name()`](TypeDescriptor::salesforce_name) | `None` |
/// | the root, named for the type | the type's [`versions`](TypeDescriptor::versions) are a range without `version` | the type's versions |
/// | a child of an element typed by a struct, named for a [`field`](TypeDescriptor::field) of the struct, the fields merged in from the bases included | the field's [`versions`](FieldDescriptor::versions) are a range without `version` | the field's versions |
/// | such a child, whose field is not a [map](Multiplicity::Map) and holds a generated type: the type its `xsi:type` names when that is a type of the [`catalog`] that [`extends`](TypeDescriptor::extends) the field's type, and the field's type otherwise | that type's [`versions`](TypeDescriptor::versions) are a range without `version` | that type's versions |
/// | a child of an element typed by a struct, named for one of the struct's [`former_fields`](TypeDescriptor::former_fields) | always | the former field's versions |
/// | a child of an element typed by a struct, of any other name | always | `None` |
/// | a child of an element that holds an enum or a scalar | always | `None` |
///
/// An element is judged whether it has content or is an empty-element tag.
///
/// The document is read, not deserialized: serde, as [`XmlSerializable::from_metadata_xml`]
/// uses it, ignores an element the Rust type has no field for, and this function reports
/// each one. Nothing is parsed into a value, so a value that would not deserialize is not an
/// error here.
///
/// An undeclared element is reported once and its content is not read; when the root is
/// reported, the result is the root alone. The children of a declared field are checked
/// against the type it holds, or against the type its `xsi:type` names by the rule of the
/// table. A field of [`Multiplicity::Map`] or of [`FieldTarget::Untyped`] holds content that
/// is not checked.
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
/// Returns [`XmlError::UnsupportedApiVersion`] when `version` is not one of the
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS), before the document is read, and
/// [`XmlError::Deserialize`] when the document is not well-formed XML, holds no root
/// element, holds content after the root other than whitespace, comments and processing
/// instructions, holds a document type declaration, or passes a bound of [`Limits::DEFAULT`].
/// The source of the error for a refused limit states the limit and does not quote the
/// document.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_elements, ApiVersion, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Active</status>
///     <packageName>unknown</packageName>
/// </ApexClass>"#;
///
/// let undeclared = undeclared_elements(ApexClass::DESCRIPTOR, ApiVersion::new(68), xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/packageName");
/// assert_eq!(undeclared[0].declared_in(), None);
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
///
/// [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml
pub fn undeclared_elements(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Vec<UndeclaredElement>, XmlError> {
    Ok(undeclared(descriptor, version, xml)?.elements)
}

/// Returns every element of the metadata XML document `xml` whose field, in the type
/// described by `descriptor`, holds a generated enum and whose text is not a value the enum
/// declares at the API version `version`, in document order.
///
/// The document is read, not deserialized: a typed read, such as
/// [`XmlSerializable::from_metadata_xml`], fails at the first text an enum does not declare,
/// and this function reports each element of the document that holds such text, with its
/// path.
///
/// The elements are found as [`undeclared_elements`] finds them, with the same root rule,
/// `xsi:type` rule and local-name comparison, and nothing is checked inside an element that
/// function reports or does not check. An element is checked when its field's
/// [`target`](FieldDescriptor::target) is a type of [`TypeKind::Enum`], whether the field
/// holds [one value](Multiplicity::One) or is a [list](Multiplicity::List), which the document
/// writes as one element per item. Each such element is judged alone:
///
/// | Text of the element | Reported | [`declared_in`](UndeclaredValue::declared_in) |
/// |---|---|---|
/// | one of the enum's [`declared_values`](TypeDescriptor::declared_values), exactly, whose [versions](TypeDescriptor::value_versions) are `None` or contain `version` | no | |
/// | one of the enum's declared values, exactly, whose versions are a range without `version` | yes | the value's versions |
/// | one of the enum's [`former_values`](TypeDescriptor::former_values), exactly | yes | the former value's versions |
/// | empty or only whitespace, including an empty-element tag | no | |
/// | any other text, including a declared value with whitespace around it | yes | `None` |
///
/// As for [`undeclared_elements`], what is declared at `version` is what the enum declares at
/// the last supported version, less the values an org is known not to declare at `version`. A
/// value whose history is not known is accepted at every supported version, and a former
/// value is reported at every version, the versions that declared it included, because the
/// Rust enum cannot hold it.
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
/// Returns [`XmlError::UnsupportedApiVersion`] and [`XmlError::Deserialize`] in the cases
/// [`undeclared_elements`] does.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_values, ApiVersion, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Retired</status>
/// </ApexClass>"#;
///
/// let undeclared = undeclared_values(ApexClass::DESCRIPTOR, ApiVersion::new(68), xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/status");
/// assert_eq!(undeclared[0].enum_type().rust_name(), "ApexCodeUnitStatus");
/// assert_eq!(undeclared[0].declared_in(), None);
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
///
/// [`XmlSerializable::from_metadata_xml`]: crate::traits::XmlSerializable::from_metadata_xml
pub fn undeclared_values(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Vec<UndeclaredValue>, XmlError> {
    Ok(undeclared(descriptor, version, xml)?.values)
}

/// Scans `xml` once and returns both what [`undeclared_elements`] and what
/// [`undeclared_values`] return for `descriptor` at `version`.
///
/// # Errors
///
/// Returns the errors [`undeclared_elements`] does.
pub(crate) fn undeclared(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Undeclared, XmlError> {
    check_supported(version)?;
    let mut checker = Checker {
        descriptor,
        version,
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
    /// The API version the document is checked as.
    version: ApiVersion,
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
        let checked = match self.scopes.last() {
            Some(&parent) => child_scope(parent, name, start, self.version)?,
            None => root_scope(self.descriptor, name, self.version),
        };
        let scope = checked.unwrap_or_else(|declared_in| {
            let mut path = self.path.join("/");
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(name);
            record(
                &mut self.found.elements,
                UndeclaredElement {
                    path,
                    version: self.version,
                    declared_in,
                },
            );
            Scope::Unchecked
        });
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
            if let Err(declared_in) = value_or_blank(enum_type, &self.text, self.version) {
                record(
                    &mut self.found.values,
                    UndeclaredValue {
                        path: self.path.join("/"),
                        enum_type: TypeRef::new(enum_type),
                        text: self.text.clone(),
                        version: self.version,
                        declared_in,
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

/// Checks that a typed read of `text` as `enum_type` gives a variant that the enum is not known
/// to lack at `version`, or gives no value because the text is blank.
///
/// It decides as the reader of a generated enum does: the declared values are compared exactly
/// first, and only then is text that is empty or whitespace taken for no value.
fn value_or_blank(enum_type: &TypeDescriptor, text: &str, version: ApiVersion) -> Checked<()> {
    if enum_type.declared_values().contains(&text) {
        at_version(enum_type.value_versions(text), version)
    } else if let Some(former) = enum_type.former_value(text) {
        Err(Some(former))
    } else if text.trim().is_empty() {
        Ok(())
    } else {
        Err(None)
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

/// Returns the scope of the root element `name` of a document of the type `descriptor`.
fn root_scope(
    descriptor: &'static TypeDescriptor,
    name: &str,
    version: ApiVersion,
) -> Checked<Scope> {
    if descriptor.salesforce_name() != Some(name) {
        return Err(None);
    }
    at_version(descriptor.versions(), version)?;
    Ok(Scope::Fields(descriptor))
}

/// Returns the scope of the child `name` of an element whose scope is `parent`.
fn child_scope(
    parent: Scope,
    name: &str,
    start: &BytesStart<'_>,
    version: ApiVersion,
) -> Result<Checked<Scope>, XmlError> {
    match parent {
        Scope::Unchecked => Ok(Ok(Scope::Unchecked)),
        Scope::Value(_) | Scope::NoChildren => Ok(Err(None)),
        Scope::Fields(owner) => match owner.field(name) {
            None => Ok(Err(owner.former_field(name))),
            Some(field) => field_scope(field, start, version),
        },
    }
}

/// Returns the scope of an element that holds `field`.
fn field_scope(
    field: &FieldDescriptor,
    start: &BytesStart<'_>,
    version: ApiVersion,
) -> Result<Checked<Scope>, XmlError> {
    if let Err(declared_in) = at_version(field.versions(), version) {
        return Ok(Err(declared_in));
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
    Ok(at_version(held.versions(), version).map(|()| scope(held)))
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
