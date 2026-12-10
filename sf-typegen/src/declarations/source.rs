//! [`DeclarationSource`]: one npm package of TypeScript declarations.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationSource {
    package: PackageName,
    root: PathBuf,
    files: SourceFiles,
    exports: BTreeMap<String, PathBuf>,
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
