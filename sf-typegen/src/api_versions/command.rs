//! [`ApiVersionsCommand`]: the `api_versions` command.

use super::described::{DescribeReadError, DescribedVersion};
use super::history::{ApiVersionHistory, DistillError};
use super::{ApiVersion, VersionRange};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

const USAGE: &str = "usage: api_versions --describe <dir> [--label <label>] [--out <file>]";

/// The default `--out`, relative to the current directory.
const DEFAULT_OUT: &str = "sf-typegen/schema/api-versions.json";

/// The default `--label`.
const DEFAULT_LABEL: &str = "describeMetadata and describeValueType replies of one org";

/// One run of the `api_versions` command.
///
/// ```text
/// cargo run -p sf-typegen --bin api_versions -- \
///     --describe <dir> [--label <label>] [--out <file>]
/// ```
///
/// `--describe` is a directory with one directory per API version, named for the version:
///
/// | Path | Holds |
/// |---|---|
/// | `<dir>/<version>/describe-metadata.xml` | the SOAP reply of `describeMetadata` at that version |
/// | `<dir>/<version>/types/<TypeName>.xml` | the SOAP reply of `describeValueType` for that type at that version |
///
/// Every directory of `<dir>` is read, and one that is not named for a version, such as
/// `68.0`, is refused; a file of `<dir>` is ignored. `--label` is recorded as the source of
/// the history and `--out` is the file written; each option is given at most once, and its
/// value does not start with `--`. The default of `--out` is relative to the current
/// directory, not to the workspace root: `sf-typegen/schema/api-versions.json`.
///
/// [`run`](Self::run) writes the file and returns an [`ApiVersionsSummary`] for the caller to
/// print.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::api_versions::ApiVersionsCommand;
///
/// let command = ApiVersionsCommand::parse(["--describe", "describe/raw"])?;
/// print!("{}", command.run()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiVersionsCommand {
    /// The directory of version directories.
    pub describe: PathBuf,
    /// The label recorded as the source.
    pub label: String,
    /// The history file.
    pub out: PathBuf,
}

impl ApiVersionsCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`ApiVersionsError::Usage`] with the [`UsageProblem`] found first.
    pub fn parse<I, S>(args: I) -> Result<Self, ApiVersionsError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut describe = None;
        let mut label = None;
        let mut out = None;
        let mut args = args.into_iter().map(Into::into);
        while let Some(option) = args.next() {
            let slot = match option.as_str() {
                "--describe" => &mut describe,
                "--label" => &mut label,
                "--out" => &mut out,
                _ => return Err(UsageProblem::UnknownOption { option }.into()),
            };
            if slot.is_some() {
                return Err(UsageProblem::RepeatedOption { option }.into());
            }
            match args.next() {
                Some(value) if !value.starts_with("--") => *slot = Some(value),
                _ => return Err(UsageProblem::MissingValue { option }.into()),
            }
        }
        Ok(Self {
            describe: describe
                .map(PathBuf::from)
                .ok_or(UsageProblem::NoDescribe)?,
            label: label.unwrap_or_else(|| DEFAULT_LABEL.to_owned()),
            out: PathBuf::from(out.unwrap_or_else(|| DEFAULT_OUT.to_owned())),
        })
    }

    /// Reads every version directory, distills the replies and writes the history file.
    ///
    /// # Errors
    ///
    /// Returns the [`ApiVersionsError`] of the step that failed.
    pub fn run(&self) -> Result<ApiVersionsSummary, ApiVersionsError> {
        let io = |path: &PathBuf| {
            let path = path.clone();
            move |source| ApiVersionsError::Io { path, source }
        };
        let mut directories: Vec<(ApiVersion, PathBuf)> = Vec::new();
        for entry in std::fs::read_dir(&self.describe).map_err(io(&self.describe))? {
            let path = entry.map_err(io(&self.describe))?.path();
            if !path.is_dir() {
                continue;
            }
            let version = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.parse().ok())
                .ok_or_else(|| ApiVersionsError::NotAVersion { path: path.clone() })?;
            directories.push((version, path));
        }
        directories.sort();
        let described = directories
            .iter()
            .map(|(version, path)| DescribedVersion::read_dir(path, *version))
            .collect::<Result<Vec<_>, _>>()?;
        let history = ApiVersionHistory::distill(&self.label, &described)?;
        let json = history.to_json()?;
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io(&self.out))?;
        }
        std::fs::write(&self.out, json).map_err(io(&self.out))?;
        Ok(ApiVersionsSummary {
            out: self.out.clone(),
            history,
        })
    }
}

/// What [`ApiVersionsCommand::run`] wrote.
///
/// Its [`Display`](fmt::Display) is the text the command prints: the path of the file written,
/// the covered versions, the count of each section, and how many fields and enum values have a
/// range that ends before the last covered version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiVersionsSummary {
    /// The history file that was written.
    pub out: PathBuf,
    /// The history.
    pub history: ApiVersionHistory,
}

impl fmt::Display for ApiVersionsSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let history = &self.history;
        let covered = history.covered();
        let members = |owners: &BTreeMap<String, BTreeMap<String, VersionRange>>| -> usize {
            owners.values().map(BTreeMap::len).sum()
        };
        let former_fields: usize = history
            .fields
            .keys()
            .map(|owner| history.former_fields(owner).count())
            .sum();
        let former_values: usize = history
            .enum_values
            .keys()
            .map(|owner| history.former_values(owner).count())
            .sum();
        writeln!(f, "wrote {}", self.out.display())?;
        writeln!(f, "versions: {} to {}", covered.since, covered.until)?;
        writeln!(f, "types absent at a version: {}", history.types.len())?;
        writeln!(
            f,
            "fields absent at a version: {}",
            members(&history.fields)
        )?;
        writeln!(
            f,
            "enum values absent at a version: {}",
            members(&history.enum_values)
        )?;
        writeln!(f, "fields absent at the last version: {former_fields}")?;
        writeln!(f, "enum values absent at the last version: {former_values}")
    }
}

/// What is wrong with the arguments of the command.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UsageProblem {
    /// No `--describe` was given.
    #[error("no --describe was given")]
    NoDescribe,
    /// The argument is not an option of the command.
    #[error("{option} is not an option")]
    UnknownOption {
        /// The argument.
        option: String,
    },
    /// The arguments ended before the option's value, or the value starts with `--`.
    #[error("{option} is missing its value")]
    MissingValue {
        /// The option.
        option: String,
    },
    /// An option was given more than once.
    #[error("{option} was given more than once")]
    RepeatedOption {
        /// The option.
        option: String,
    },
}

/// Why the `api_versions` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ApiVersionsError {
    /// The arguments are not a command.
    #[error("{0}\n\n{usage}", usage = USAGE)]
    Usage(#[from] UsageProblem),
    /// A directory of `--describe` is not named for an API version.
    #[error("{} is not named for an API version such as 68.0", path.display())]
    NotAVersion {
        /// The directory.
        path: PathBuf,
    },
    /// The replies of a version were refused.
    #[error(transparent)]
    Describe(#[from] DescribeReadError),
    /// The replies do not distill into a history.
    #[error(transparent)]
    Distill(#[from] DistillError),
    /// The history cannot be serialized.
    #[error("the history cannot be serialized: {0}")]
    Json(#[from] serde_json::Error),
    /// A directory cannot be read, or the history file cannot be written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file or directory.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage_problem(args: &[&str]) -> UsageProblem {
        match ApiVersionsCommand::parse(args.iter().copied()) {
            Err(ApiVersionsError::Usage(problem)) => problem,
            other => panic!("{args:?} is not a usage error: {other:?}"),
        }
    }

    fn option(option: &str) -> String {
        option.to_owned()
    }

    #[test]
    fn options_parse_with_defaults() {
        let command = ApiVersionsCommand::parse(["--describe", "raw"]).expect("parses");
        assert_eq!(command.describe, PathBuf::from("raw"));
        assert_eq!(command.label, DEFAULT_LABEL);
        assert_eq!(command.out, PathBuf::from(DEFAULT_OUT));
    }

    #[test]
    fn options_given_once_replace_the_defaults() {
        let command = ApiVersionsCommand::parse([
            "--out",
            "out.json",
            "--describe",
            "raw",
            "--label",
            "An org",
        ])
        .expect("parses");
        assert_eq!(command.out, PathBuf::from("out.json"));
        assert_eq!(command.label, "An org");
    }

    #[test]
    fn arguments_that_are_not_a_command_are_refused() {
        assert_eq!(usage_problem(&[]), UsageProblem::NoDescribe);
        assert_eq!(usage_problem(&["--out", "x"]), UsageProblem::NoDescribe);
        assert_eq!(
            usage_problem(&["--nope"]),
            UsageProblem::UnknownOption {
                option: option("--nope")
            }
        );
        assert_eq!(
            usage_problem(&["--describe"]),
            UsageProblem::MissingValue {
                option: option("--describe")
            }
        );
        assert_eq!(
            usage_problem(&["--describe", "--out", "x"]),
            UsageProblem::MissingValue {
                option: option("--describe")
            }
        );
        assert_eq!(
            usage_problem(&["--describe", "a", "--describe", "b"]),
            UsageProblem::RepeatedOption {
                option: option("--describe")
            }
        );
    }

    #[test]
    fn the_usage_error_names_the_problem_and_the_usage() {
        let error = ApiVersionsCommand::parse(["--nope"]).expect_err("not an option");
        let message = error.to_string();
        assert!(
            message.contains("--nope") && message.contains(USAGE),
            "{message}"
        );
    }

    fn write_version(root: &std::path::Path, version: &str, fields: &[&str]) {
        let types = root.join(version).join("types");
        std::fs::create_dir_all(&types).expect("types");
        std::fs::write(
            root.join(version).join("describe-metadata.xml"),
            "<result><metadataObjects><xmlName>Widget</xmlName></metadataObjects></result>",
        )
        .expect("listed");
        let fields: String = fields
            .iter()
            .map(|name| {
                format!(
                    "<valueTypeFields><name>{name}</name><soapType>string</soapType></valueTypeFields>"
                )
            })
            .collect();
        std::fs::write(
            types.join("Widget.xml"),
            format!("<result>{fields}</result>"),
        )
        .expect("a reply");
    }

    #[test]
    fn every_version_directory_is_distilled_into_the_file() {
        let dir = tempfile::tempdir().expect("a directory");
        let raw = dir.path().join("raw");
        write_version(&raw, "67.0", &["fullName", "label"]);
        write_version(&raw, "68.0", &["fullName", "label", "size"]);
        std::fs::write(raw.join("notes.txt"), "ignored").expect("a file");
        let out = dir.path().join("schema").join("api-versions.json");
        let command = ApiVersionsCommand {
            describe: raw,
            label: "An org".to_owned(),
            out: out.clone(),
        };

        let summary = command.run().expect("runs");
        let written = std::fs::read_to_string(&out).expect("the file");
        let history = ApiVersionHistory::from_json(&written).expect("a history");
        assert_eq!(history, summary.history);
        assert_eq!(history.source, "An org");
        assert_eq!(history.versions, [ApiVersion::new(67), ApiVersion::new(68)]);
        assert_eq!(
            history.field_versions("Widget", "size"),
            Some(VersionRange::only(ApiVersion::new(68)))
        );
        let printed = summary.to_string();
        assert!(printed.contains("versions: 67.0 to 68.0"), "{printed}");
        assert!(
            printed.contains("fields absent at a version: 1"),
            "{printed}"
        );
        assert!(
            printed.contains("fields absent at the last version: 0"),
            "{printed}"
        );
    }

    #[test]
    fn a_directory_that_is_not_named_for_a_version_is_refused() {
        let dir = tempfile::tempdir().expect("a directory");
        write_version(dir.path(), "68.0", &["fullName", "label"]);
        std::fs::create_dir(dir.path().join("latest")).expect("a directory");
        let command = ApiVersionsCommand {
            describe: dir.path().to_owned(),
            label: "An org".to_owned(),
            out: dir.path().join("out.json"),
        };
        assert!(matches!(
            command.run(),
            Err(ApiVersionsError::NotAVersion { path }) if path.ends_with("latest")
        ));
    }
}
