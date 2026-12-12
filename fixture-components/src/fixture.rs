//! A component declared once: its member name and the typed value it is built from.

use busbar_sf_types::traits::XmlSerializable;

use crate::component_file::Component;
use crate::error::Error;
use crate::placement;

/// A component of the directory, built from a typed value.
///
/// The files of the directory, the manifest and the round-trip test all come from the list of
/// these in `catalog`.
pub(crate) trait Fixture {
    /// Returns the component, whose document is the value written as XML.
    fn component(&self) -> Result<Component, Error>;

    /// Writes the value as its document, reads the document back as the type of the value, and
    /// returns the difference when the two are not equal.
    #[cfg(test)]
    fn round_trip(&self) -> Result<(), String>;
}

/// How the files of a component are laid out in the directory.
enum Shape {
    /// The document alone.
    Document,
    /// A content file with the document beside it.
    WithContent(String),
    /// A folder, listed as a member of the type it holds.
    Folder,
}

/// A member name, the typed value of the component, and the shape of its files.
pub(crate) struct Declaration<T> {
    member: &'static str,
    value: T,
    shape: Shape,
}

impl<T> Declaration<T> {
    /// Declares the component `member` whose one file is the document of `value`.
    pub(crate) fn document(member: &'static str, value: T) -> Self {
        Self {
            member,
            value,
            shape: Shape::Document,
        }
    }

    /// Declares the component `member` whose files are `content` and the document of `value`.
    pub(crate) fn with_content(member: &'static str, value: T, content: String) -> Self {
        Self {
            member,
            value,
            shape: Shape::WithContent(content),
        }
    }

    /// Declares the folder `member` whose document is `value`.
    pub(crate) fn folder(member: &'static str, value: T) -> Self {
        Self {
            member,
            value,
            shape: Shape::Folder,
        }
    }
}

impl<T> Fixture for Declaration<T>
where
    T: XmlSerializable + PartialEq + std::fmt::Debug,
{
    fn component(&self) -> Result<Component, Error> {
        match &self.shape {
            Shape::Document => placement::document(self.member, &self.value),
            Shape::WithContent(content) => {
                placement::with_content(self.member, &self.value, content)
            }
            Shape::Folder => placement::folder(self.member, &self.value),
        }
    }

    #[cfg(test)]
    fn round_trip(&self) -> Result<(), String> {
        let xml = self
            .value
            .to_metadata_xml()
            .map_err(|error| format!("{}: {error}", self.member))?;
        let read = T::from_metadata_xml(&xml)
            .map_err(|error| format!("{}: {error}\n{xml}", self.member))?;
        if read == self.value {
            Ok(())
        } else {
            Err(format!(
                "{}: read back {read:?}, built {:?}\n{xml}",
                self.member, self.value
            ))
        }
    }
}
