//! [`DeclarationSource`]: one npm package of TypeScript declarations.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

/// The name of an npm package, such as `@salesforce/types` or `@salesforce/packaging`.
///
/// A valid name follows npm's rules: an optional scope (`@scope/`) and a name, both
/// lower-case and URL-safe. An `import` whose module specifier starts with the name refers to
/// the package.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PackageName(String);

impl PackageName {
    /// Creates a package name, checking it against npm's naming rules.
    ///
    /// # Errors
    ///
    /// Returns [`PackageNameError`] when `name` is not a valid npm package name.
    pub fn new(name: &str) -> Result<Self, PackageNameError> {
        let unscoped = match name.strip_prefix('@') {
            Some(scoped) => match scoped.split_once('/') {
                Some((scope, rest)) if is_name_part(scope) => rest,
                _ => "",
            },
            None => name,
        };
        if is_name_part(unscoped) && name.len() <= 214 {
            Ok(Self(name.to_owned()))
        } else {
            Err(PackageNameError {
                name: name.to_owned(),
            })
        }
    }

    /// Returns the name as written, such as `@salesforce/types`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PackageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for PackageName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for PackageName {
    type Err = PackageNameError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::new(name)
    }
}

impl TryFrom<String> for PackageName {
    type Error = PackageNameError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(&name)
    }
}

impl From<PackageName> for String {
    fn from(name: PackageName) -> Self {
        name.0
    }
}

/// Whether `part` is a valid scope or unscoped name: non-empty, lower-case URL-safe
/// characters, not starting with `.` or `_`.
fn is_name_part(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with(['.', '_'])
        && part.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_' | b'~')
        })
}

/// The error of [`PackageName::new`]: the text is not a valid npm package name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{name}` is not an npm package name")]
pub struct PackageNameError {
    /// The text that was given.
    pub name: String,
}

/// The path of a file or a directory in the generator's repository, relative to its root and
/// written with `/`, such as `sf-typegen/schema/omissions.toml`.
///
/// The generated declaration table names an input that is no package by this path, so the path
/// is one that anyone with the repository can open: relative, of UTF-8 names, and without `..`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RepositoryPath(String);

impl RepositoryPath {
    /// Creates the repository path that `path` is when read from the repository's root.
    ///
    /// The path is written as its names joined by one `/` each: every `.`, every repeated
    /// separator and a trailing separator are dropped, so `./a//b/./c/` is `a/b/c`.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryPathError`] when `path` has no name (it is empty, or `.`), is
    /// absolute, has a `..`, or has a name that is not UTF-8 or that holds a `\`. A `\` is a
    /// separator on one platform and part of a name on another, so a path with one would not
    /// be written the same everywhere.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, RepositoryPathError> {
        let path = path.as_ref();
        let refused = |reason| RepositoryPathError {
            path: path.to_path_buf(),
            reason,
        };
        let mut names = Vec::new();
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::Normal(name) => {
                    let name = name
                        .to_str()
                        .ok_or_else(|| refused(RepositoryPathFault::NotUtf8))?;
                    if name.contains('\\') {
                        return Err(refused(RepositoryPathFault::Backslash));
                    }
                    names.push(name);
                }
                Component::Prefix(_) | Component::RootDir => {
                    return Err(refused(RepositoryPathFault::Absolute));
                }
                Component::ParentDir => {
                    return Err(refused(RepositoryPathFault::ParentDirectory));
                }
            }
        }
        if names.is_empty() {
            return Err(refused(RepositoryPathFault::NoName));
        }
        Ok(Self(names.join("/")))
    }

    /// Returns the path as written with `/`, such as `sf-typegen/declarations`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RepositoryPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for RepositoryPath {
    type Error = RepositoryPathError;

    fn try_from(path: String) -> Result<Self, Self::Error> {
        Self::new(path)
    }
}

impl From<RepositoryPath> for String {
    fn from(path: RepositoryPath) -> Self {
        path.0
    }
}

/// The error of [`RepositoryPath::new`]: the path is not one relative to a repository's root.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{}` is not a path under the root of the repository: {reason}", path.display())]
pub struct RepositoryPathError {
    /// The path that was given.
    pub path: PathBuf,
    /// What is wrong with it.
    pub reason: RepositoryPathFault,
}

/// What is wrong with a path that is no [`RepositoryPath`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RepositoryPathFault {
    /// The path has no name: it is empty, or only `.`.
    #[error("it names nothing")]
    NoName,
    /// The path starts at a root or a drive.
    #[error("it is absolute")]
    Absolute,
    /// The path has a `..`.
    #[error("it has a `..`")]
    ParentDirectory,
    /// A name of the path is not UTF-8.
    #[error("a name of it is not UTF-8")]
    NotUtf8,
    /// A name of the path holds a `\`.
    #[error("a name of it holds a `\\`")]
    Backslash,
}

/// What a [`DeclarationSource`] is stated to be, which the generated declaration table names
/// it by.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Identity {
    /// An npm package whose version nothing states.
    #[default]
    Package,
    /// An npm package whose version the `package.json` at this path states.
    PackageWithManifest(PathBuf),
    /// A directory of declarations in the generator's repository, at this path.
    RepositoryDirectory(RepositoryPath),
}

/// Which files of a [`DeclarationSource`] the generator reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceFiles {
    /// Every `.d.ts` and `.ts` file under the source's root directory, recursively.
    AllUnderRoot,
    /// Exactly these files, each a path relative to the source's root directory.
    Listed(Vec<PathBuf>),
}

/// One npm package of TypeScript declarations: its name, its root directory, the files the
/// generator reads, and the subpaths it exports.
///
/// The root is the package's directory (for an installed package, `node_modules/<name>`).
/// An `import` from `<name>/<subpath>` in another source resolves to the file the source
/// [exports](Self::with_export) under that subpath, or else to `<root>/<subpath>` by
/// TypeScript's file lookup (`.ts`, then `.d.ts`, then `<subpath>/index.ts`, then
/// `<subpath>/index.d.ts`). The exports are those of the package's `package.json`
/// `exports` field, which the caller reads and passes in.
///
/// The generated declaration table names each source as an input. A source is named as the
/// package it is, with the version of the `package.json` given to
/// [`with_manifest`](Self::with_manifest) when one is given. A source that is no npm package
/// but a directory of declarations kept in the generator's repository is made with
/// [`declaration_directory`](Self::declaration_directory) and is named by its path there;
/// its package name then serves only to resolve imports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationSource {
    package: PackageName,
    root: PathBuf,
    files: SourceFiles,
    exports: BTreeMap<String, PathBuf>,
    #[serde(default)]
    identity: Identity,
}

impl DeclarationSource {
    /// Creates a source that provides every declaration file under `root`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use sf_typegen::declarations::{DeclarationSource, PackageName};
    ///
    /// let types = DeclarationSource::all_under_root(
    ///     PackageName::new("@salesforce/types")?,
    ///     "node_modules/@salesforce/types",
    /// )
    /// .with_export("metadata", "lib/metadata.d.ts");
    /// # Ok::<(), sf_typegen::declarations::PackageNameError>(())
    /// ```
    #[must_use]
    pub fn all_under_root(package: PackageName, root: impl Into<PathBuf>) -> Self {
        Self {
            package,
            root: root.into(),
            files: SourceFiles::AllUnderRoot,
            exports: BTreeMap::new(),
            identity: Identity::Package,
        }
    }

    /// Creates a source that provides exactly `files`, each relative to `root`.
    #[must_use]
    pub fn listed(
        package: PackageName,
        root: impl Into<PathBuf>,
        files: impl IntoIterator<Item = PathBuf>,
    ) -> Self {
        Self {
            package,
            root: root.into(),
            files: SourceFiles::Listed(files.into_iter().collect()),
            exports: BTreeMap::new(),
            identity: Identity::Package,
        }
    }

    /// Creates a source that is no npm package but a directory of declarations in the
    /// generator's repository: every declaration file under `root`, which is the directory
    /// `path` of the repository. The generated declaration table names the source by `path`.
    ///
    /// The source's package name, which only resolves imports, is `path` with a `-` for each
    /// `/`: `sf-typegen-declarations` for `sf-typegen/declarations`.
    ///
    /// # Errors
    ///
    /// Returns [`PackageNameError`] when that name is not a valid npm package name, as for a
    /// path with an upper-case letter.
    pub fn declaration_directory(
        root: impl Into<PathBuf>,
        path: RepositoryPath,
    ) -> Result<Self, PackageNameError> {
        let package = PackageName::new(&path.as_str().replace('/', "-"))?;
        Ok(Self {
            package,
            root: root.into(),
            files: SourceFiles::AllUnderRoot,
            exports: BTreeMap::new(),
            identity: Identity::RepositoryDirectory(path),
        })
    }

    /// States that `manifest` is the `package.json` of the package, whose directory holds the
    /// source's root.
    ///
    /// The generation reads exactly that file for the package's version. A source made with
    /// [`declaration_directory`](Self::declaration_directory) is no package and keeps its
    /// path: for it this states nothing.
    ///
    /// # Errors
    ///
    /// [`generate`](super::DeclarationSources::generate) returns
    /// [`DeclarationFactsError::PackageManifest`](super::DeclarationFactsError::PackageManifest)
    /// when the file cannot be read, is not a JSON object, names another package, states no
    /// version as a string, or is in a directory that does not hold the source's root.
    #[must_use]
    pub fn with_manifest(mut self, manifest: impl Into<PathBuf>) -> Self {
        match self.identity {
            Identity::Package | Identity::PackageWithManifest(_) => {
                self.identity = Identity::PackageWithManifest(manifest.into());
            }
            Identity::RepositoryDirectory(_) => {}
        }
        self
    }

    /// Returns the `package.json` stated for the package, if one was.
    #[must_use]
    pub fn manifest(&self) -> Option<&Path> {
        match &self.identity {
            Identity::PackageWithManifest(manifest) => Some(manifest),
            Identity::Package | Identity::RepositoryDirectory(_) => None,
        }
    }

    /// Returns the path of the source in the generator's repository, for a source stated to
    /// be a directory of it.
    #[must_use]
    pub fn repository_directory(&self) -> Option<&RepositoryPath> {
        match &self.identity {
            Identity::RepositoryDirectory(path) => Some(path),
            Identity::Package | Identity::PackageWithManifest(_) => None,
        }
    }

    /// Declares that an import of `<package>/<subpath>` resolves to `file`, relative to the
    /// root, as the `exports` field of the package's `package.json` maps it.
    ///
    /// `subpath` is written without a leading `./` (`metadata`, not `./metadata`); the empty
    /// subpath is the package's main entry, imported as `<package>` alone.
    #[must_use]
    pub fn with_export(mut self, subpath: impl Into<String>, file: impl Into<PathBuf>) -> Self {
        self.exports.insert(subpath.into(), file.into());
        self
    }

    /// Returns the package's name.
    #[must_use]
    pub fn package(&self) -> &PackageName {
        &self.package
    }

    /// Returns the package's root directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns which files the generator reads.
    #[must_use]
    pub fn files(&self) -> &SourceFiles {
        &self.files
    }

    /// Returns the exported subpaths, each mapped to its file relative to the root.
    #[must_use]
    pub fn exports(&self) -> &BTreeMap<String, PathBuf> {
        &self.exports
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Why `path` is no repository path.
    fn fault(path: impl AsRef<Path>) -> RepositoryPathFault {
        let path = path.as_ref();
        let error = RepositoryPath::new(path).expect_err("a refused path");
        assert_eq!(error.path, path);
        error.reason
    }

    #[test]
    fn a_repository_path_is_its_names_joined_by_one_slash_each() {
        for (given, written) in [
            ("a", "a"),
            ("a/b/c", "a/b/c"),
            ("./a//b/./c/", "a/b/c"),
            ("././a", "a"),
            ("a/.", "a"),
            (
                "sf-typegen/schema/omissions.toml",
                "sf-typegen/schema/omissions.toml",
            ),
            ("a b/ç.d.ts", "a b/ç.d.ts"),
        ] {
            let path = RepositoryPath::new(given).expect(given);
            assert_eq!(path.as_str(), written, "{given}");
            assert_eq!(path.to_string(), written, "{given}");
            assert_eq!(String::from(path), written, "{given}");
        }
    }

    #[test]
    fn a_path_that_names_nothing_is_refused() {
        for path in ["", ".", "./", "./."] {
            assert_eq!(fault(path), RepositoryPathFault::NoName, "{path:?}");
        }
    }

    #[test]
    fn an_absolute_path_is_refused() {
        for path in ["/", "/a", "/a/b"] {
            assert_eq!(fault(path), RepositoryPathFault::Absolute, "{path}");
        }
    }

    #[test]
    fn a_path_with_a_parent_directory_is_refused_wherever_it_is() {
        for path in ["..", "../a", "a/..", "a/../b", "./../a"] {
            assert_eq!(fault(path), RepositoryPathFault::ParentDirectory, "{path}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_a_name_that_is_not_utf8_is_refused() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let name = OsStr::from_bytes(b"a/\xff.d.ts");
        assert_eq!(fault(name), RepositoryPathFault::NotUtf8);
    }

    /// On Unix a `\` is part of a name. On Windows it separates names, and a path that has
    /// one is the same path written with `/`.
    #[cfg(unix)]
    #[test]
    fn a_path_with_a_backslash_in_a_name_is_refused() {
        for path in ["a\\b", "a/b\\c.d.ts", "\\a"] {
            assert_eq!(fault(path), RepositoryPathFault::Backslash, "{path}");
        }
    }

    #[test]
    fn the_error_names_the_path_and_what_is_wrong_with_it() {
        let texts: Vec<String> = ["", "/a", "a/../b"]
            .into_iter()
            .map(|path| RepositoryPath::new(path).expect_err(path).to_string())
            .collect();
        assert_eq!(
            texts,
            [
                "`` is not a path under the root of the repository: it names nothing",
                "`/a` is not a path under the root of the repository: it is absolute",
                "`a/../b` is not a path under the root of the repository: it has a `..`",
            ]
        );
        assert_eq!(
            RepositoryPathFault::NotUtf8.to_string(),
            "a name of it is not UTF-8"
        );
        assert_eq!(
            RepositoryPathFault::Backslash.to_string(),
            "a name of it holds a `\\`"
        );
    }

    #[test]
    fn a_repository_path_is_read_from_a_string_by_the_same_rule_and_written_as_one() {
        let path: RepositoryPath =
            serde_json::from_str(r#""./tools//declarations/""#).expect("a repository path");
        assert_eq!(path.as_str(), "tools/declarations");
        assert_eq!(
            serde_json::to_string(&path).expect("a string"),
            r#""tools/declarations""#
        );
        for refused in [r#""""#, r#""/a""#, r#""../a""#, r#""a/../b""#] {
            let error = serde_json::from_str::<RepositoryPath>(refused).expect_err(refused);
            assert!(
                error
                    .to_string()
                    .contains("is not a path under the root of the repository"),
                "{refused}: {error}"
            );
        }
        let error = RepositoryPath::try_from("..".to_owned()).expect_err("a parent directory");
        assert_eq!(error.reason, RepositoryPathFault::ParentDirectory);
    }
}
