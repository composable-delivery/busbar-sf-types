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
    /// A leading `./` is dropped.
    ///
    /// # Errors
    ///
    /// Returns [`RepositoryPathError`] when `path` is empty or absolute, has a `..`, or has a
    /// name that is not UTF-8.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, RepositoryPathError> {
        let path = path.as_ref();
        let refused = || RepositoryPathError {
            path: path.to_path_buf(),
        };
        let mut names = Vec::new();
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::Normal(name) => names.push(name.to_str().ok_or_else(refused)?),
                Component::Prefix(_) | Component::RootDir | Component::ParentDir => {
                    return Err(refused());
                }
            }
        }
        if names.is_empty() {
            return Err(refused());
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
#[error("`{}` is not a path under the root of the repository: it is empty, absolute, has a `..` or is not UTF-8", path.display())]
pub struct RepositoryPathError {
    /// The path that was given.
    pub path: PathBuf,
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
/// but a directory of declarations kept in the generator's repository is stated with
/// [`in_repository_at`](Self::in_repository_at) and is named by that path; its package name
/// then serves only to resolve imports.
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

    /// States that `manifest` is the `package.json` of the package.
    ///
    /// The generation reads exactly that file for the package's version. It replaces what
    /// [`in_repository_at`](Self::in_repository_at) stated.
    ///
    /// # Errors
    ///
    /// [`generate`](super::DeclarationSources::generate) returns
    /// [`DeclarationFactsError::PackageManifest`](super::DeclarationFactsError::PackageManifest)
    /// when the file cannot be read, is not a JSON object, names another package or states no
    /// version as a string.
    #[must_use]
    pub fn with_manifest(mut self, manifest: impl Into<PathBuf>) -> Self {
        self.identity = Identity::PackageWithManifest(manifest.into());
        self
    }

    /// States that the source is no npm package but the directory `path` of the generator's
    /// repository, which the generated declaration table names it by.
    ///
    /// It replaces what [`with_manifest`](Self::with_manifest) stated.
    #[must_use]
    pub fn in_repository_at(mut self, path: RepositoryPath) -> Self {
        self.identity = Identity::RepositoryDirectory(path);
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
