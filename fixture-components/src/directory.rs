//! Writing the files to a directory on disk.

use std::fs;
use std::path::Path;

use crate::component_file::ComponentFile;
use crate::error::Error;

/// Writes `files` under `root`, creating `root` and every directory the paths need.
///
/// The files are written one after another, so a write that fails can leave the files before
/// it written.
///
/// # Errors
///
/// Returns [`Error::NotEmpty`] when `root` exists and holds an entry, and [`Error::Io`] when a
/// directory is not read, created or a file is not written.
pub fn write_directory(root: &Path, files: &[ComponentFile]) -> Result<(), Error> {
    ensure_empty(root)?;
    for file in files {
        let target = root.join(file.path());
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|source| Error::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(&target, file.contents()).map_err(|source| Error::Io {
            path: target.clone(),
            source,
        })?;
    }
    Ok(())
}

/// Returns an error when `root` exists and holds an entry.
fn ensure_empty(root: &Path) -> Result<(), Error> {
    if !root.exists() {
        return Ok(());
    }
    let mut entries = fs::read_dir(root).map_err(|source| Error::Io {
        path: root.to_path_buf(),
        source,
    })?;
    match entries.next() {
        None => Ok(()),
        Some(_) => Err(Error::NotEmpty(root.to_path_buf())),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn writes_files_and_refuses_a_non_empty_directory() {
        let temporary = tempfile::tempdir().expect("a temporary directory is created");
        let root = temporary.path().join("out");
        let files = vec![
            ComponentFile::new(PathBuf::from("a/b.txt"), b"text".to_vec())
                .expect("a relative path"),
        ];
        write_directory(&root, &files).expect("a new directory is written");
        assert_eq!(
            fs::read(root.join("a/b.txt")).expect("the file exists"),
            b"text"
        );
        let second = write_directory(&root, &files);
        assert!(matches!(second, Err(Error::NotEmpty(_))), "{second:?}");
    }
}
