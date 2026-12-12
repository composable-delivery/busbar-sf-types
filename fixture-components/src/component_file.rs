//! The files of the directory and the components they belong to.

use std::path::{Component as PathPart, Path, PathBuf};

use crate::error::Error;

/// One file of the deployable directory.
///
/// The path is relative and has only normal components: it is not absolute and has no `..`,
/// so writing it under a root stays under that root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentFile {
    path: PathBuf,
    contents: Vec<u8>,
}

impl ComponentFile {
    /// Returns a file at `path`, which is relative to the root of the directory.
    ///
    /// # Errors
    ///
    /// Returns [`Error::PathOutsideDirectory`] when `path` is empty or has a component that is
    /// not a normal name: a root, a prefix, `.` or `..`.
    pub(crate) fn new(path: PathBuf, contents: Vec<u8>) -> Result<Self, Error> {
        let normal = path
            .components()
            .all(|part| matches!(part, PathPart::Normal(_)));
        if path.as_os_str().is_empty() || !normal {
            return Err(Error::PathOutsideDirectory(path));
        }
        Ok(Self { path, contents })
    }

    /// Returns the path of the file relative to the root of the directory.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn contents(&self) -> &[u8] {
        &self.contents
    }
}

/// One component of the manifest and the files that hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    manifest_type: &'static str,
    member: String,
    files: Vec<ComponentFile>,
}

impl Component {
    /// Returns a component that `package.xml` lists as `member` of `manifest_type`.
    pub(crate) fn new(
        manifest_type: &'static str,
        member: String,
        files: Vec<ComponentFile>,
    ) -> Self {
        Self {
            manifest_type,
            member,
            files,
        }
    }

    /// Returns the type name under which the manifest lists the component.
    #[must_use]
    pub fn manifest_type(&self) -> &'static str {
        self.manifest_type
    }

    /// Returns the member name the manifest lists.
    #[must_use]
    pub fn member(&self) -> &str {
        &self.member
    }

    /// Returns the files of the component: for a type with a content file the content first
    /// and the document after it, otherwise the document alone.
    #[must_use]
    pub fn files(&self) -> &[ComponentFile] {
        &self.files
    }

    /// Returns the files of the component, in the order of [`files`](Self::files).
    #[must_use]
    pub fn into_files(self) -> Vec<ComponentFile> {
        self.files
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_path_of_names_is_accepted() {
        let file = ComponentFile::new(PathBuf::from("a/b.txt"), Vec::new());
        assert!(file.is_ok(), "{file:?}");
    }

    #[test]
    fn a_path_that_leaves_the_directory_is_refused() {
        for path in ["/etc/passwd", "../a", "a/../../b", "./a", ""] {
            let file = ComponentFile::new(PathBuf::from(path), Vec::new());
            assert!(
                matches!(file, Err(Error::PathOutsideDirectory(_))),
                "{path:?}: {file:?}"
            );
        }
    }
}
