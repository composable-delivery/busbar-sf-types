//! Traits of Metadata API components: [`MetadataType`] and [`WithContent`].
//!
//! [`MetadataType`] is implemented by every type whose
//! [`TypeKind`](crate::descriptor::TypeKind) is
//! [`MetadataComponent`](crate::descriptor::TypeKind::MetadataComponent) or
//! [`Settings`](crate::descriptor::TypeKind::Settings) (its chain of bases reaches
//! `Metadata`), and by the nested value types that are the document of a child type of
//! [the registry](crate#terms) in source format, such as `CustomFieldTranslation`; those have
//! a [`registry_type_name`](crate::descriptor::TypeDescriptor::registry_type_name). Any other
//! nested value type, such as `FlowStart`, implements none of these traits: it has no name of
//! its own in a deployment, and its
//! [`TypeDescriptor`](crate::descriptor::TypeDescriptor) says what it is.

use crate::descriptor::Described;
use serde::{de::DeserializeOwned, Serialize};

/// When the written document of a [`MetadataType`] declares the `xsi` and `xsd` namespaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum XsiNamespaces {
    /// The document never declares them.
    Never,
    /// The document declares both when it holds an attribute in the `xsi` namespace
    /// (`xsi:nil`, `xsi:type`), and neither when it holds none. Salesforce writes a custom
    /// metadata record with values with both declarations and one without values with
    /// neither.
    BothWhenUsed,
    /// The document declares `xmlns:xsi` when it holds an attribute in the `xsi` namespace
    /// (`xsi:nil`, `xsi:type`), and `xmlns:xsd` when the value of an `xsi:type` uses the `xsd`
    /// prefix.
    WhenUsed,
}

/// A Metadata API component type, such as `CustomObject`, `Flow` or `ApexClass`.
///
/// A component is deployed and retrieved on its own and is named in a `package.xml` by its
/// `fullName`, which [`api_name`](Self::api_name) returns.
pub trait MetadataType:
    Described + Serialize + DeserializeOwned + Send + Sync + Clone + 'static
{
    /// The Metadata API type name, such as `CustomObject`.
    const METADATA_TYPE_NAME: &'static str;

    /// The name of the root element of the component's XML document.
    const XML_ROOT_ELEMENT: &'static str = Self::METADATA_TYPE_NAME;

    /// When a written document of the type declares the `xsi` and `xsd` namespaces on its root
    /// element, which the `xsi:type` and `xsi:nil` attributes of an `XsiValue` (module
    /// `xsi_value`) need.
    ///
    /// The generated implementation sets it for a type that holds an `XsiValue`, directly or
    /// through its fields; every other type takes [`XsiNamespaces::Never`].
    const XSI_NAMESPACES: XsiNamespaces = XsiNamespaces::Never;

    /// Returns the component's `fullName`, as the document holds it.
    ///
    /// The name of a component in a folder includes the folder (`MyFolder/MyReport`), and the
    /// name of a child component includes its parent (`Account.Industry`). A document in
    /// source format usually omits `fullName`, because the file name carries it; the result is
    /// then `None`.
    fn api_name(&self) -> Option<&str>;
}

/// A Metadata API component whose body is a file content, such as `ApexClass` or
/// `StaticResource`: a type whose chain of bases reaches `MetadataWithContent`.
pub trait WithContent: MetadataType {
    /// Returns the component's `content` (base64 text in Metadata API XML), or `None` when the
    /// document omits it.
    fn content(&self) -> Option<&str>;
}
