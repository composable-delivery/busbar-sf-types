//! Traits of Metadata API components: [`MetadataType`] and [`WithContent`].
//!
//! Only a type whose [`TypeKind`](crate::descriptor::TypeKind) is a metadata component (its
//! chain of bases reaches `Metadata`) implements [`MetadataType`]. A nested value type such
//! as `FlowStart` implements none of these traits: it has no name of its own in a deployment,
//! and its [`TypeDescriptor`](crate::descriptor::TypeDescriptor) says what it is.

use crate::descriptor::Described;
use serde::{de::DeserializeOwned, Serialize};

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

    /// Whether the type can hold an `XsiValue` (module `xsi_value`, behind the
    /// `custommetadata` feature), directly or through its fields.
    ///
    /// The generated implementation sets it to `true` for such a type. A written document of
    /// that type declares the `xsi` and `xsd` namespaces on its root element, which the
    /// `xsi:type` and `xsi:nil` attributes of its values need.
    const DECLARES_XSI_NAMESPACES: bool = false;

    /// Whether components of this type are stored in folders.
    const IS_FOLDER_TYPE: bool = false;

    /// Whether a `package.xml` may name every component of this type with `*`.
    const SUPPORTS_WILDCARD: bool = true;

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
