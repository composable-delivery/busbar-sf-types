//! [`RegistryCommand`]: the `metadata_registry` command.

use std::path::{Path, PathBuf};

use super::{MetadataRegistry, RegistryError, RegistryPreset};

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

/// Reads every `*.json` file of the directory `presets` of `source_dir` as a registry file,
/// sorted by file name. A file of another extension is ignored.
///
/// # Errors
///
/// Returns [`RegistryCommandError::Io`] for a directory or a file that cannot be read and
/// [`RegistryCommandError::NotARegistryFile`] for a `.json` file that is not a registry file.
/// A `presets` directory that does not exist gives no presets.
pub fn read_registry_presets(
    source_dir: &Path,
) -> Result<Vec<RegistryPreset>, RegistryCommandError> {
    let directory = source_dir.join("presets");
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let io = |source| RegistryCommandError::Io {
        path: directory.clone(),
        source,
    };
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&directory).map_err(io)? {
        let name = entry.map_err(io)?.file_name();
        if Path::new(&name)
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            names.push(name);
        }
    }
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let path = directory.join(&name);
            let file = serde_json::from_str(&read(&path)?)
                .map_err(|source| RegistryCommandError::NotARegistryFile { path, source })?;
            Ok(RegistryPreset::new(name.to_string_lossy(), file))
        })
        .collect()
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
    /// A preset file is not a registry file.
    #[error("{}: not a registry file: {source}", path.display())]
    NotARegistryFile {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: serde_json::Error,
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

    /// A registry file of one top-level type named `name`.
    fn registry_named(name: &str) -> String {
        format!(
            r#"{{
  "types": {{"{id}": {{"id": "{id}", "name": "{name}", "directoryName": "{id}s"}}}},
  "suffixes": {{}}, "strictDirectoryNames": {{}}, "childTypes": {{}}
}}"#,
            id = name.to_lowercase()
        )
    }

    fn write(directory: &Path, file: &str, text: &str) {
        std::fs::create_dir_all(directory).unwrap();
        std::fs::write(directory.join(file), text).unwrap();
    }

    #[test]
    fn presets_are_every_json_file_sorted_by_name_and_other_files_are_ignored() {
        let source = tempfile::tempdir().unwrap();
        let presets = source.path().join("presets");
        write(&presets, "b.json", &registry_named("Second"));
        write(&presets, "a.json", &registry_named("First"));
        write(&presets, "SOURCE", "not json\n");
        let found = read_registry_presets(source.path()).unwrap();
        let names: Vec<&str> = found.iter().map(RegistryPreset::name).collect();
        assert_eq!(names, ["a.json", "b.json"]);
        assert!(found[0].file().types.contains_key("first"));
        assert!(found[1].file().types.contains_key("second"));
    }

    #[test]
    fn a_missing_presets_directory_gives_no_presets() {
        let source = tempfile::tempdir().unwrap();
        assert!(read_registry_presets(source.path()).unwrap().is_empty());
    }

    #[test]
    fn a_json_file_that_is_not_a_registry_file_is_an_error_naming_the_path() {
        let source = tempfile::tempdir().unwrap();
        let presets = source.path().join("presets");
        write(&presets, "a.json", &registry_named("First"));
        write(&presets, "broken.json", r#"{"types": 1}"#);
        let error = read_registry_presets(source.path()).unwrap_err();
        let RegistryCommandError::NotARegistryFile { path, .. } = &error else {
            panic!("expected a file that is not a registry file, got {error}");
        };
        assert_eq!(path, &presets.join("broken.json"));
        assert!(error.to_string().contains("broken.json"), "{error}");
    }
}
