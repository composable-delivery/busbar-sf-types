//! Where a component's files go, from the registry of `busbar-sf-types`.
//!
//! The registry entry of a type gives its directory, its file suffix and, for a folder type,
//! the type the folder holds; none is written here. Three shapes of component are built from
//! that entry: a document alone ([`document`]), a content file with its document beside it
//! ([`with_content`]) and a folder ([`folder`]).

use std::path::PathBuf;

use busbar_sf_types::component::MetadataType;
use busbar_sf_types::registry::{self, RegisteredType};
use busbar_sf_types::traits::XmlSerializable;

use crate::component_file::{Component, ComponentFile};
use crate::error::Error;

/// The suffix the Metadata API directory format appends to the path of a component's content
/// file, or to the path of a folder, to name its document file.
const META_XML: &str = "-meta.xml";

/// The registry entry of a type, with its directory and file suffix.
struct Placement {
    type_name: &'static str,
    entry: &'static RegisteredType,
    directory: PathBuf,
    suffix: Option<&'static str>,
}

impl Placement {
    /// Returns the placement of the document type `T`.
    fn of<T: MetadataType>() -> Result<Self, Error> {
        let type_name = T::METADATA_TYPE_NAME;
        let entry = registry::type_of(T::DESCRIPTOR).ok_or(Error::Unregistered { type_name })?;
        Ok(Self {
            type_name,
            entry,
            directory: PathBuf::from(entry.directory_name()),
            suffix: entry.suffix(),
        })
    }

    /// Returns the file suffix, which a component of a type without one cannot be placed by.
    fn required_suffix(&self) -> Result<&'static str, Error> {
        self.suffix.ok_or(Error::NoSuffix {
            type_name: self.type_name,
        })
    }

    /// Returns the type the folder of this type holds.
    fn folder_content(&self) -> Result<&'static RegisteredType, Error> {
        self.entry.folder_content().ok_or(Error::NoFolderContent {
            type_name: self.type_name,
        })
    }
}

/// Writes `value` as the document of the component `member`.
fn document_bytes<T: XmlSerializable>(member: &str, value: &T) -> Result<Vec<u8>, Error> {
    value
        .to_metadata_xml()
        .map(String::into_bytes)
        .map_err(|source| Error::Xml {
            type_name: T::METADATA_TYPE_NAME,
            member: member.to_owned(),
            source,
        })
}

/// Returns the component `member` whose one file is the document of `value`, at
/// `<directory>/<member>.<suffix>`.
///
/// # Errors
///
/// Returns [`Error::Unregistered`] or [`Error::NoSuffix`] when the registry does not place the
/// type, [`Error::Xml`] when the value does not serialize, and [`Error::PathOutsideDirectory`]
/// when `member` makes the path leave the directory.
pub(crate) fn document<T: XmlSerializable>(member: &str, value: &T) -> Result<Component, Error> {
    let placement = Placement::of::<T>()?;
    let suffix = placement.required_suffix()?;
    let path = placement.directory.join(format!("{member}.{suffix}"));
    let file = ComponentFile::new(path, document_bytes(member, value)?)?;
    Ok(Component::new(
        placement.entry.name(),
        member.to_owned(),
        vec![file],
    ))
}

/// Returns the component `member` of a type whose body is a content file: `content` at
/// `<directory>/<member>.<suffix>` and the document of `value` beside it as
/// `<member>.<suffix>-meta.xml`.
///
/// # Errors
///
/// As [`document`].
pub(crate) fn with_content<T: XmlSerializable>(
    member: &str,
    value: &T,
    content: &str,
) -> Result<Component, Error> {
    let placement = Placement::of::<T>()?;
    let suffix = placement.required_suffix()?;
    let content_path = placement.directory.join(format!("{member}.{suffix}"));
    let document_path = placement
        .directory
        .join(format!("{member}.{suffix}{META_XML}"));
    let content_file = ComponentFile::new(content_path, content.as_bytes().to_vec())?;
    let document_file = ComponentFile::new(document_path, document_bytes(member, value)?)?;
    Ok(Component::new(
        placement.entry.name(),
        member.to_owned(),
        vec![content_file, document_file],
    ))
}

/// Returns the component `member` of a folder type, whose document is at
/// `<directory>/<member>-meta.xml` and which the manifest lists as a member of the type the
/// folder holds.
///
/// # Errors
///
/// Returns [`Error::Unregistered`] when the registry has no entry for the folder type,
/// [`Error::NoFolderContent`] when the entry names no type the folder holds, and otherwise the
/// errors of [`document`].
pub(crate) fn folder<T: XmlSerializable>(member: &str, value: &T) -> Result<Component, Error> {
    let placement = Placement::of::<T>()?;
    let content_type = placement.folder_content()?;
    let path = placement.directory.join(format!("{member}{META_XML}"));
    let file = ComponentFile::new(path, document_bytes(member, value)?)?;
    Ok(Component::new(
        content_type.name(),
        member.to_owned(),
        vec![file],
    ))
}

#[cfg(test)]
mod tests {
    use busbar_sf_types::metadata::reports::{Report, ReportFolder};

    use super::*;

    #[test]
    fn a_type_that_holds_no_folder_content_is_not_a_folder() {
        let placed = folder("Built_Summary", &Report::default());
        assert!(
            matches!(
                placed,
                Err(Error::NoFolderContent {
                    type_name: "Report"
                })
            ),
            "{placed:?}"
        );
    }

    #[test]
    fn a_folder_is_listed_as_the_type_it_holds() {
        let placed = folder("Built_Reports", &ReportFolder::default()).expect("the folder places");
        assert_eq!(placed.manifest_type(), "Report");
        let paths: Vec<_> = placed.files().iter().map(ComponentFile::path).collect();
        assert_eq!(paths, [PathBuf::from("reports/Built_Reports-meta.xml")]);
    }

    #[test]
    fn a_member_that_leaves_the_directory_is_refused() {
        let placed = document("../escape", &Report::default());
        assert!(
            matches!(placed, Err(Error::PathOutsideDirectory(_))),
            "{placed:?}"
        );
    }
}
