//! [`MetadataObjectsCommand`]: the `metadata_objects` command.

use std::path::{Path, PathBuf};

use super::{MetadataDescribe, MetadataDescribeError};

const USAGE: &str = "usage: metadata_objects [--describe <dir>] [--out <file>]";

/// One run of the `metadata_objects` command.
///
/// ```text
/// cargo run -p sf-typegen --bin metadata_objects -- [--describe <dir>] [--out <file>]
/// ```
///
/// `--describe` is the directory holding `describe-metadata.xml` and `api-version.txt`
/// (default `sf-typegen/describe/metadata`); `--out` is the generated file (default
/// `crates/sf-types/src/described_objects/table.rs`).
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::metadata_objects::MetadataObjectsCommand;
///
/// MetadataObjectsCommand::parse(Vec::<String>::new())?.run()?;
/// # Ok::<(), sf_typegen::metadata_objects::MetadataObjectsCommandError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataObjectsCommand {
    /// The directory of the committed describe.
    pub describe_dir: PathBuf,
    /// The generated file.
    pub out: PathBuf,
}

impl MetadataObjectsCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`MetadataObjectsCommandError::Usage`] for an unknown option or an option
    /// without its value.
    pub fn parse<I, S>(args: I) -> Result<Self, MetadataObjectsCommandError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut describe_dir = PathBuf::from("sf-typegen/describe/metadata");
        let mut out = PathBuf::from("crates/sf-types/src/described_objects/table.rs");
        let mut args = args.into_iter().map(Into::into);
        while let Some(flag) = args.next() {
            let target = match flag.as_str() {
                "--describe" => &mut describe_dir,
                "--out" => &mut out,
                _ => return Err(usage("an unknown option")),
            };
            let Some(value) = args.next() else {
                return Err(usage("an option without its value"));
            };
            *target = PathBuf::from(value);
        }
        Ok(Self { describe_dir, out })
    }

    /// Reads the describe and writes the generated file.
    ///
    /// # Errors
    ///
    /// Returns the [`MetadataObjectsCommandError`] of the step that failed.
    pub fn run(&self) -> Result<(), MetadataObjectsCommandError> {
        let xml = read(&self.describe_dir.join("describe-metadata.xml"))?;
        let version = read(&self.describe_dir.join("api-version.txt"))?;
        let describe = MetadataDescribe::parse(&xml, version.trim()).map_err(|source| {
            MetadataObjectsCommandError::Describe {
                path: self.describe_dir.join("describe-metadata.xml"),
                source,
            }
        })?;
        let io = |source| MetadataObjectsCommandError::Io {
            path: self.out.clone(),
            source,
        };
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&self.out, describe.to_rust()).map_err(io)?;
        println!(
            "{}: {} entries at API version {}",
            self.out.display(),
            describe.objects.len(),
            describe.api_version
        );
        Ok(())
    }
}

fn usage(what: &str) -> MetadataObjectsCommandError {
    MetadataObjectsCommandError::Usage {
        message: format!("{what}\n\n{USAGE}"),
    }
}

fn read(path: &Path) -> Result<String, MetadataObjectsCommandError> {
    std::fs::read_to_string(path).map_err(|source| MetadataObjectsCommandError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Why the `metadata_objects` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MetadataObjectsCommandError {
    /// The arguments are not a command.
    #[error("{message}")]
    Usage {
        /// What is wrong, and the usage text.
        message: String,
    },
    /// The describe was refused.
    #[error("{}: {source}", path.display())]
    Describe {
        /// The describe file.
        path: PathBuf,
        /// Why.
        #[source]
        source: MetadataDescribeError,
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
        let command = MetadataObjectsCommand::parse(Vec::<String>::new()).unwrap();
        assert_eq!(
            command.out,
            PathBuf::from("crates/sf-types/src/described_objects/table.rs")
        );
        let command = MetadataObjectsCommand::parse(["--describe", "d", "--out", "o.rs"]).unwrap();
        assert_eq!(command.describe_dir, PathBuf::from("d"));
        assert_eq!(command.out, PathBuf::from("o.rs"));
    }

    #[test]
    fn unknown_option_and_missing_value_are_refused() {
        assert!(MetadataObjectsCommand::parse(["--nope"]).is_err());
        assert!(MetadataObjectsCommand::parse(["--out"]).is_err());
    }
}
