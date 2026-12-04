//! [`RegistryCommand`]: the `metadata_registry` command.

use std::path::{Path, PathBuf};

use super::{MetadataRegistry, RegistryError};

const USAGE: &str = "usage: metadata_registry [--source <dir>] [--out <file>]";

/// The default `--source`, relative to the workspace root.
pub(super) const DEFAULT_SOURCE_DIR: &str = "sf-typegen/registry/source-deploy-retrieve";

/// The default `--out`, relative to the workspace root.
pub(super) const DEFAULT_OUT: &str = "crates/sf-types/src/registry/table.rs";

/// One run of the `metadata_registry` command.
///
/// ```text
/// cargo run -p sf-typegen --bin metadata_registry -- [--source <dir>] [--out <file>]
/// ```
///
/// `--source` is the directory holding `metadataRegistry.json` and `SOURCE` (default
/// `sf-typegen/registry/source-deploy-retrieve`); `--out` is the generated file (default
/// `crates/sf-types/src/registry/table.rs`).
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::registry::RegistryCommand;
///
/// RegistryCommand::parse(Vec::<String>::new())?.run()?;
/// # Ok::<(), sf_typegen::registry::RegistryCommandError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryCommand {
    /// The directory of the committed registry file.
    pub source_dir: PathBuf,
    /// The generated file.
    pub out: PathBuf,
}

impl RegistryCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryCommandError::Usage`] for an unknown option or an option without its
    /// value.
    pub fn parse<I, S>(args: I) -> Result<Self, RegistryCommandError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut source_dir = PathBuf::from(DEFAULT_SOURCE_DIR);
        let mut out = PathBuf::from(DEFAULT_OUT);
        let mut args = args.into_iter().map(Into::into);
        while let Some(flag) = args.next() {
            let target = match flag.as_str() {
                "--source" => &mut source_dir,
                "--out" => &mut out,
                _ => return Err(usage("an unknown option")),
            };
            let Some(value) = args.next() else {
                return Err(usage("an option without its value"));
            };
            *target = PathBuf::from(value);
        }
        Ok(Self { source_dir, out })
    }

    /// Reads and checks the registry file and writes the generated file.
    ///
    /// # Errors
    ///
    /// Returns the [`RegistryCommandError`] of the step that failed.
    pub fn run(&self) -> Result<(), RegistryCommandError> {
        let registry = read_registry(&self.source_dir)?;
        let io = |source| RegistryCommandError::Io {
            path: self.out.clone(),
            source,
        };
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&self.out, registry.to_rust()).map_err(io)?;
        println!(
            "{}: {} types at commit {}",
            self.out.display(),
            registry.file.types.len(),
            registry.source.commit
        );
        Ok(())
    }
}

/// Reads `metadataRegistry.json` and `SOURCE` of the directory `source_dir` and checks them.
///
/// # Errors
///
/// Returns [`RegistryCommandError::Io`] for a file that cannot be read and
/// [`RegistryCommandError::Registry`] when the registry is refused.
pub fn read_registry(source_dir: &Path) -> Result<MetadataRegistry, RegistryCommandError> {
    let json = read(&source_dir.join("metadataRegistry.json"))?;
    let source = read(&source_dir.join("SOURCE"))?;
    MetadataRegistry::parse(&json, &source).map_err(|source| RegistryCommandError::Registry {
        path: source_dir.to_path_buf(),
        source,
    })
}

fn usage(what: &str) -> RegistryCommandError {
    RegistryCommandError::Usage {
        message: format!("{what}\n\n{USAGE}"),
    }
}

fn read(path: &Path) -> Result<String, RegistryCommandError> {
    std::fs::read_to_string(path).map_err(|source| RegistryCommandError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Why the `metadata_registry` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RegistryCommandError {
    /// The arguments are not a command.
    #[error("{message}")]
    Usage {
        /// What is wrong, and the usage text.
        message: String,
    },
    /// The registry was refused.
    #[error("{}: {source}", path.display())]
    Registry {
        /// The directory of the registry file.
        path: PathBuf,
        /// Why.
        #[source]
        source: RegistryError,
    },
    /// A file cannot be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_options_parse() {
        let command = RegistryCommand::parse(Vec::<String>::new()).unwrap();
        assert_eq!(command.out, PathBuf::from(DEFAULT_OUT));
        assert_eq!(command.source_dir, PathBuf::from(DEFAULT_SOURCE_DIR));
        let command = RegistryCommand::parse(["--source", "d", "--out", "o.rs"]).unwrap();
        assert_eq!(command.source_dir, PathBuf::from("d"));
        assert_eq!(command.out, PathBuf::from("o.rs"));
    }

    #[test]
    fn unknown_option_and_missing_value_are_refused() {
        assert!(RegistryCommand::parse(["--nope"]).is_err());
        assert!(RegistryCommand::parse(["--out"]).is_err());
    }
}
