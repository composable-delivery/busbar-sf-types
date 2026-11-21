//! [`BaselineTypesCommand`]: the `baseline_types` command.

use super::baseline::{BaselineReadError, BaselineTypes};
use super::requirements::Source;
use std::fmt;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: baseline_types --describe <file> --settings <file> \
                     --api-version <version> --label <label> [--out <file>]";

/// The default `--out`, relative to the current directory.
const DEFAULT_OUT: &str = "sf-typegen/schema/baseline-types.json";

/// One run of the `baseline_types` command, a sibling of
/// [`TypeRequirementsCommand`](super::TypeRequirementsCommand).
///
/// ```text
/// cargo run -p sf-typegen --bin baseline_types -- \
///     --describe <file> --settings <file> --api-version <version> --label <label> \
///     [--out <file>]
/// ```
///
/// `--describe` is the JSON of a describe result and `--settings` the JSON of a list of settings
/// components, each as a Metadata API client prints it; [`BaselineTypes`] describes what is read
/// from them. `--out` is the baseline file, by default
/// `sf-typegen/schema/baseline-types.json` relative to the current directory. Each option is
/// given once, and its value does not start with `--`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineTypesCommand {
    /// The describe result.
    pub describe: PathBuf,
    /// The list of settings components.
    pub settings: PathBuf,
    /// The API version and label recorded in the file.
    pub source: Source,
    /// The baseline file.
    pub out: PathBuf,
}

/// Why the `baseline_types` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BaselineTypesError {
    /// The arguments are not a command.
    #[error("{problem}\n\n{usage}", usage = USAGE)]
    Usage {
        /// What is wrong.
        problem: String,
    },
    /// An input was refused.
    #[error(transparent)]
    Baseline(#[from] BaselineReadError),
    /// A file cannot be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The baseline cannot be serialized.
    #[error("the baseline cannot be serialized: {0}")]
    Serialize(#[from] serde_json::Error),
}

impl BaselineTypesCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`BaselineTypesError::Usage`] for an unknown, repeated or incomplete option.
    pub fn parse<I, S>(args: I) -> Result<Self, BaselineTypesError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let usage = |problem: String| BaselineTypesError::Usage { problem };
        let mut describe = None;
        let mut settings = None;
        let mut api_version = None;
        let mut label = None;
        let mut out = None;
        let mut args = args.into_iter().map(Into::into);
        while let Some(option) = args.next() {
            let slot = match option.as_str() {
                "--describe" => &mut describe,
                "--settings" => &mut settings,
                "--api-version" => &mut api_version,
                "--label" => &mut label,
                "--out" => &mut out,
                _ => return Err(usage(format!("{option} is not an option"))),
            };
            let value = args
                .next()
                .filter(|value| !value.starts_with("--"))
                .ok_or_else(|| usage(format!("{option} is missing its value")))?;
            if slot.replace(value).is_some() {
                return Err(usage(format!("{option} was given more than once")));
            }
        }
        let required = |value: Option<String>, option: &str| {
            value.ok_or_else(|| usage(format!("{option} was not given")))
        };
        Ok(Self {
            describe: PathBuf::from(required(describe, "--describe")?),
            settings: PathBuf::from(required(settings, "--settings")?),
            source: Source {
                api_version: required(api_version, "--api-version")?,
                label: required(label, "--label")?,
            },
            out: PathBuf::from(out.unwrap_or_else(|| DEFAULT_OUT.to_owned())),
        })
    }

    /// Reads the two inputs and writes the baseline file.
    ///
    /// # Errors
    ///
    /// Returns the [`BaselineTypesError`] of the step that failed.
    pub fn run(&self) -> Result<BaselineTypesSummary, BaselineTypesError> {
        let read = |path: &Path| {
            std::fs::read_to_string(path).map_err(|source| BaselineTypesError::Io {
                path: path.to_path_buf(),
                source,
            })
        };
        let baseline = BaselineTypes::from_inputs(
            self.source.clone(),
            &read(&self.describe)?,
            &read(&self.settings)?,
        )?;
        let io = |source| BaselineTypesError::Io {
            path: self.out.clone(),
            source,
        };
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&self.out, baseline.to_json()?).map_err(io)?;
        Ok(BaselineTypesSummary {
            out: self.out.clone(),
            baseline,
        })
    }
}

/// What [`BaselineTypesCommand::run`] wrote.
///
/// Its [`Display`](fmt::Display) is the text the command prints: the path of the file and the
/// number of type names and of settings type names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineTypesSummary {
    /// The baseline file that was written.
    pub out: PathBuf,
    /// The baseline that was written.
    pub baseline: BaselineTypes,
}

impl fmt::Display for BaselineTypesSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "wrote {}", self.out.display())?;
        writeln!(f, "types: {}", self.baseline.types.len())?;
        writeln!(f, "settings: {}", self.baseline.settings.len())
    }
}
