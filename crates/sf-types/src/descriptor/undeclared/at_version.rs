//! What a document is checked as when the `api-versions` feature is on: an API version.
//! [`undeclared_elements_at`] and [`undeclared_values_at`] take the version, and what they and
//! the functions without a version return states it.

use super::{check, Undeclared, UndeclaredElement, UndeclaredValue};
use crate::descriptor::versions::{check_supported, find};
use crate::descriptor::{ApiVersion, FieldDescriptor, TypeDescriptor, VersionRange};
use crate::document::Limits;
use crate::traits::XmlError;
use std::fmt;

/// The API version a document is checked as: a type, a field or a declared value is held
/// unless its range is known and does not contain the version.
#[derive(Clone, Copy)]
pub(crate) struct At(ApiVersion);

/// What is reported of an undeclared element or value beyond where it is: the version checked
/// and the versions that are known to declare it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Reported {
    version: ApiVersion,
    declared_in: Option<VersionRange>,
}

impl At {
    /// The last supported version, whose declarations the types are.
    pub(super) const fn latest() -> Self {
        Self(crate::SUPPORTED_API_VERSIONS.until())
    }

    /// What is reported of what `declared_in` declares.
    fn reported(self, declared_in: Option<VersionRange>) -> Reported {
        Reported {
            version: self.0,
            declared_in,
        }
    }

    /// Accepts what states `versions`: a range that is not known, or one with the version.
    fn holds(self, versions: Option<VersionRange>) -> Result<(), Reported> {
        match versions {
            Some(range) if !range.contains(self.0) => Err(self.reported(versions)),
            Some(_) | None => Ok(()),
        }
    }

    /// Accepts the type unless an org is known not to declare it at the version.
    pub(super) fn holds_type(self, held: &TypeDescriptor) -> Result<(), Reported> {
        self.holds(held.versions())
    }

    /// Accepts the field of `owner` unless an org is known not to declare it at the version.
    pub(super) fn holds_field(
        self,
        owner: &TypeDescriptor,
        field: &FieldDescriptor,
    ) -> Result<(), Reported> {
        self.holds(owner.field_versions(field.wire_name()))
    }

    /// Accepts the declared value of the enum `owner` unless an org is known not to declare
    /// it at the version.
    pub(super) fn holds_value(self, owner: &TypeDescriptor, value: &str) -> Result<(), Reported> {
        self.holds(owner.value_versions(value))
    }

    /// What is reported of an element that no version is known to declare.
    pub(super) fn undeclared(self) -> Reported {
        self.reported(None)
    }

    /// What is reported of a child that is not a field of `owner`: the versions of the former
    /// field of that name, when there is one.
    pub(super) fn unknown_field(self, owner: &TypeDescriptor, name: &str) -> Reported {
        self.reported(find(owner.former_fields(), name))
    }

    /// What is reported of text that is not a declared value of the enum `owner`: the versions
    /// of the former value with that text, when there is one.
    pub(super) fn unknown_value(self, owner: &TypeDescriptor, text: &str) -> Reported {
        self.reported(find(owner.former_values(), text))
    }
}

impl Reported {
    /// Writes ` at 67.0`, the version checked, unless it is the last supported version.
    pub(crate) fn write_version(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.version == crate::SUPPORTED_API_VERSIONS.until() {
            return Ok(());
        }
        write!(f, " at {}", self.version)
    }

    /// Writes ` (declared in ...)`, the versions that are known to declare what is reported,
    /// when any is.
    pub(crate) fn write_declared_in(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.declared_in {
            None => Ok(()),
            Some(versions) if versions.contains(self.version) => write!(
                f,
                " (declared in {versions}, which the types of {} do not hold)",
                crate::API_VERSION
            ),
            Some(versions) => write!(f, " (declared in {versions})"),
        }
    }
}

/// The API version an element was checked as, and the versions that declare it. Only the
/// `api-versions` feature has these methods.
impl UndeclaredElement {
    /// Returns the API version the document was checked as: the one given to
    /// [`undeclared_elements_at`], or the last of the
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) for
    /// [`undeclared_elements`](crate::descriptor::undeclared_elements).
    #[must_use]
    pub fn version(&self) -> ApiVersion {
        self.reported.version
    }

    /// Returns the API versions that are known to declare the element; `None` when no version
    /// is known to.
    ///
    /// | Element | Versions |
    /// |---|---|
    /// | a child that is a field of its parent's type, whose range does not contain the version checked | the field's [versions](TypeDescriptor::field_versions) |
    /// | a child that is a field of its parent's type, and that holds a type whose range does not contain the version checked | that type's [`versions`](TypeDescriptor::versions) |
    /// | the root, named for the type, whose range does not contain the version checked | the type's [`versions`](TypeDescriptor::versions) |
    /// | a child named for one of the [`former_fields`](TypeDescriptor::former_fields) of its parent's type | the former field's versions, which can contain the version checked |
    /// | any other element | `None` |
    #[must_use]
    pub fn declared_in(&self) -> Option<VersionRange> {
        self.reported.declared_in
    }
}

/// The API version a value was checked as, and the versions that declare it. Only the
/// `api-versions` feature has these methods.
impl UndeclaredValue {
    /// Returns the API version the document was checked as: the one given to
    /// [`undeclared_values_at`], or the last of the
    /// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS) for
    /// [`undeclared_values`](crate::descriptor::undeclared_values).
    #[must_use]
    pub fn version(&self) -> ApiVersion {
        self.reported.version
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
        self.reported.declared_in
    }
}

impl fmt::Debug for UndeclaredElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UndeclaredElement")
            .field("path", &self.path)
            .field("version", &self.reported.version)
            .field("declared_in", &self.reported.declared_in)
            .finish()
    }
}

impl fmt::Debug for UndeclaredValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UndeclaredValue")
            .field("path", &self.path)
            .field("enum_type", &self.enum_type().rust_name())
            .field("version", &self.reported.version)
            .field("declared_in", &self.reported.declared_in)
            .finish_non_exhaustive()
    }
}

/// Returns every element of the metadata XML document `xml` that the type described by
/// `descriptor` does not declare at the API version `version`, in document order.
///
/// `version` is the version the document's package states, as its `package.xml` does; the org
/// reads the document as that version. The document is read as
/// [`undeclared_elements`](crate::descriptor::undeclared_elements) reads it, under the same
/// limits and with the same comparison of names, and that function's result is this one's for
/// the last of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS).
///
/// The types are those of the last supported version, and the history of most of them is not
/// known. What is declared at `version` is therefore what the types declare, less what an org
/// is known not to declare at `version`: a type or a field whose range is known and does not
/// contain `version`. A type or a field whose history is not known is checked as at the last
/// version. This is not the declarations of `version`: a field that the org declared at
/// `version` and that the types do not hold is reported at every version, because the Rust
/// type cannot hold it.
///
/// | Element | Reported when | [`declared_in`](UndeclaredElement::declared_in) |
/// |---|---|---|
/// | the root | it is not named [`descriptor.salesforce_name()`](TypeDescriptor::salesforce_name) | `None` |
/// | the root, named for the type | the type's [`versions`](TypeDescriptor::versions) are a range without `version` | the type's versions |
/// | a child of an element typed by a struct, named for a [`field`](TypeDescriptor::field) of the struct, the fields merged in from the bases included | the field's [versions](TypeDescriptor::field_versions) are a range without `version` | the field's versions |
/// | such a child, whose field is not a [map](crate::descriptor::Multiplicity::Map) and holds a generated type: the type its `xsi:type` names when that is a type of the [`catalog`](crate::descriptor::catalog) that [`extends`](TypeDescriptor::extends) the field's type, and the field's type otherwise | that type's [`versions`](TypeDescriptor::versions) are a range without `version` | that type's versions |
/// | a child of an element typed by a struct, named for one of the struct's [`former_fields`](TypeDescriptor::former_fields) | always | the former field's versions |
/// | a child of an element typed by a struct, of any other name | always | `None` |
/// | a child of an element that holds an enum or a scalar | always | `None` |
///
/// An element is judged whether it has content or is an empty-element tag. An undeclared
/// element is reported once and its content is not read; when the root is reported, the result
/// is the root alone.
///
/// # Errors
///
/// Returns [`XmlError::UnsupportedApiVersion`] when `version` is not one of the
/// [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS), before the document is read, and
/// [`XmlError::Deserialize`] in the cases
/// [`undeclared_elements`](crate::descriptor::undeclared_elements) does.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_elements_at, ApiVersion, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Active</status>
///     <packageName>unknown</packageName>
/// </ApexClass>"#;
///
/// let version = ApiVersion::new(68);
/// let undeclared = undeclared_elements_at(ApexClass::DESCRIPTOR, version, xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/packageName");
/// assert_eq!(undeclared[0].version(), version);
/// assert_eq!(undeclared[0].declared_in(), None);
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
pub fn undeclared_elements_at(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Vec<UndeclaredElement>, XmlError> {
    Ok(undeclared_at(descriptor, version, xml)?.elements)
}

/// Returns every element of the metadata XML document `xml` whose field, in the type
/// described by `descriptor`, holds a generated enum and whose text is not a value the enum
/// declares at the API version `version`, in document order.
///
/// The elements are found, and their text is read, as
/// [`undeclared_values`](crate::descriptor::undeclared_values) does, inside the elements that
/// [`undeclared_elements_at`] accepts at `version`; that function's result is this one's for
/// the last of the [`SUPPORTED_API_VERSIONS`](crate::SUPPORTED_API_VERSIONS). Each element is
/// judged alone:
///
/// | Text of the element | Reported | [`declared_in`](UndeclaredValue::declared_in) |
/// |---|---|---|
/// | one of the enum's [`declared_values`](TypeDescriptor::declared_values), exactly, whose [versions](TypeDescriptor::value_versions) are `None` or contain `version` | no | |
/// | one of the enum's declared values, exactly, whose versions are a range without `version` | yes | the value's versions |
/// | empty or only whitespace, including an empty-element tag | no | |
/// | one of the enum's [`former_values`](TypeDescriptor::former_values), exactly | yes | the former value's versions |
/// | any other text, including a declared value with whitespace around it | yes | `None` |
///
/// As for [`undeclared_elements_at`], what is declared at `version` is what the enum declares
/// at the last supported version, less the values an org is known not to declare at `version`.
/// A value whose history is not known is accepted at every supported version, and a former
/// value is reported at every version, the versions that declared it included, because the
/// Rust enum cannot hold it.
///
/// # Errors
///
/// Returns [`XmlError::UnsupportedApiVersion`] and [`XmlError::Deserialize`] in the cases
/// [`undeclared_elements_at`] does.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "apex")] {
/// use busbar_sf_types::descriptor::{undeclared_values_at, ApiVersion, Described};
/// use busbar_sf_types::metadata::apex::ApexClass;
///
/// let xml = r#"<ApexClass xmlns="http://soap.sforce.com/2006/04/metadata">
///     <apiVersion>66.0</apiVersion>
///     <status>Retired</status>
/// </ApexClass>"#;
///
/// let undeclared = undeclared_values_at(ApexClass::DESCRIPTOR, ApiVersion::new(67), xml)?;
/// assert_eq!(undeclared.len(), 1);
/// assert_eq!(undeclared[0].path(), "ApexClass/status");
/// assert_eq!(undeclared[0].declared_in(), None);
/// # }
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
pub fn undeclared_values_at(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Vec<UndeclaredValue>, XmlError> {
    Ok(undeclared_at(descriptor, version, xml)?.values)
}

/// Scans `xml` once and returns both what [`undeclared_elements_at`] and what
/// [`undeclared_values_at`] return for `descriptor` at `version`.
///
/// # Errors
///
/// Returns the errors [`undeclared_elements_at`] does.
pub(crate) fn undeclared_at(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Result<Undeclared, XmlError> {
    check_supported(version)?;
    check(descriptor, At(version), xml, &Limits::DEFAULT)
}
