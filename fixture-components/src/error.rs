//! The error of building and writing the components.

use std::io;
use std::path::PathBuf;

use busbar_sf_types::traits::XmlError;
use thiserror::Error;

/// The error returned by [`component_files`](crate::component_files) and
/// [`write_directory`](crate::write_directory).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A typed value did not serialize to a document.
    #[error("the {type_name} document of {member} was not written")]
    Xml {
        /// The Metadata API type name of the value.
        type_name: &'static str,
        /// The member name the component has in the manifest.
        member: String,
        /// The error of the writer.
        #[source]
        source: XmlError,
    },
    /// The manifest did not serialize to a document.
    #[error("the manifest was not written")]
    ManifestXml(#[source] XmlError),
    /// The registry has no entry for the type.
    #[error("the registry has no entry for {type_name}")]
    Unregistered {
        /// The Metadata API type name.
        type_name: &'static str,
    },
    /// The registry entry of the type gives no file suffix.
    #[error("the registry gives {type_name} no file suffix")]
    NoSuffix {
        /// The Metadata API type name.
        type_name: &'static str,
    },
    /// The registry entry of the type names no type that its folder holds.
    #[error("the registry gives {type_name} no folder content")]
    NoFolderContent {
        /// The Metadata API type name.
        type_name: &'static str,
    },
    /// A file path is absolute or leaves the directory.
    #[error("the path {} is not relative to the directory", .0.display())]
    PathOutsideDirectory(PathBuf),
    /// [`API_VERSION`](busbar_sf_types::API_VERSION) is not a decimal number.
    #[error("the API version {value} is not a decimal number")]
    ApiVersion {
        /// The text of the constant.
        value: &'static str,
        /// The error of the parser.
        #[source]
        source: rust_decimal::Error,
    },
    /// The output directory exists and holds entries.
    #[error("the output directory {} is not empty", .0.display())]
    NotEmpty(PathBuf),
    /// A directory was not read or created, or a file was not written.
    #[error("could not access {}", path.display())]
    Io {
        /// The path of the directory or file.
        path: PathBuf,
        /// The error of the file system.
        #[source]
        source: io::Error,
    },
}
