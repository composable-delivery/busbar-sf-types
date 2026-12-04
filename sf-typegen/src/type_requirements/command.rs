//! [`TypeRequirementsCommand`]: the `type_requirements` command.

use super::page::{Page, PageReadError};
use super::requirements::{Source, TypeRequirements};
use std::fmt;
use std::path::PathBuf;

const USAGE: &str = "usage: type_requirements --page <file> <api version> <label> \
                     [--page <file> <api version> <label>]... [--out <file>]";

/// The default `--out`, relative to the current directory.
const DEFAULT_OUT: &str = "sf-typegen/schema/type-requirements.json";

/// How many of the most named features the summary lists.
const LISTED_FEATURES: usize = 10;

/// One run of the `type_requirements` command.
///
/// ```text
/// cargo run -p sf-typegen --bin type_requirements -- \
///     --page <file> <api version> <label> [--page <file> <api version> <label>]... \
///     [--out <file>]
/// ```
///
/// Each `--page` names a saved page of the Metadata Coverage Report, the API version of the
/// page and the label recorded for it. The page of an API version is at
/// `https://developer.salesforce.com/docs/success/metadata-coverage-report/references/metadata-types/v<version>/metadata-types.html`
/// and is saved from a browser as HTML, because the site does not serve it to a program. A saved
/// page with no metadata type heading, or on which no type has a sample definition, is refused.
/// The path, the API version and the label do not start
/// with `--`, and a label is given once.
/// `--out` is the requirements file; it is given at most once, and its value does not start with
/// `--`. Its default is `sf-typegen/schema/type-requirements.json`, relative to the current
/// directory, not to the workspace root.
///
/// [`run`](Self::run) writes the requirements file and returns a
/// [`TypeRequirementsSummary`] for the caller to print.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::type_requirements::TypeRequirementsCommand;
///
/// let command = TypeRequirementsCommand::parse([
///     "--page",
///     "types.html",
///     "67.0",
///     "Metadata Coverage Report",
/// ])?;
/// print!("{}", command.run()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRequirementsCommand {
    /// Each page with its API version and label, in the order given.
    pub pages: Vec<(PathBuf, Source)>,
    /// The requirements file.
    pub out: PathBuf,
}

impl TypeRequirementsCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`TypeRequirementsError::Usage`] with the [`UsageProblem`] found first.
    pub fn parse<I, S>(args: I) -> Result<Self, TypeRequirementsError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut pages: Vec<(PathBuf, Source)> = Vec::new();
        let mut out = None;
        let mut args = args.into_iter().map(Into::into);
        while let Some(option) = args.next() {
            let mut value = || {
                args.next().ok_or_else(|| UsageProblem::MissingValue {
                    option: option.clone(),
                })
            };
            match option.as_str() {
                "--page" => {
                    let path = value()?;
                    let api_version = value()?;
                    let label = value()?;
                    for given in [&path, &api_version] {
                        if given.starts_with("--") {
                            return Err(UsageProblem::ValueIsOption {
                                option,
                                value: given.clone(),
                            }
                            .into());
                        }
                    }
                    let path = PathBuf::from(path);
                    if label.starts_with("--") {
                        return Err(UsageProblem::LabelIsOption { label }.into());
                    }
                    if pages.iter().any(|(_, held)| held.label == label) {
                        return Err(UsageProblem::DuplicateLabel { label }.into());
                    }
                    pages.push((path, Source { api_version, label }));
                }
                "--out" => {
                    if out.is_some() {
                        return Err(UsageProblem::RepeatedOption { option }.into());
                    }
                    let path = value()?;
                    if path.starts_with("--") {
                        return Err(UsageProblem::MissingValue { option }.into());
                    }
                    out = Some(PathBuf::from(path));
                }
                _ => return Err(UsageProblem::UnknownOption { option }.into()),
            }
        }
        if pages.is_empty() {
            return Err(UsageProblem::NoPage.into());
        }
        Ok(Self {
            pages,
            out: out.unwrap_or_else(|| PathBuf::from(DEFAULT_OUT)),
        })
    }

    /// Reads the pages, unites them and writes the requirements file.
    ///
    /// # Errors
    ///
    /// Returns the [`TypeRequirementsError`] of the step that failed.
    pub fn run(&self) -> Result<TypeRequirementsSummary, TypeRequirementsError> {
        let pages = self
            .pages
            .iter()
            .map(|(path, source)| Ok((source.clone(), Page::read(path)?)))
            .collect::<Result<Vec<_>, PageReadError>>()?;
        let requirements = TypeRequirements::union(pages);
        let json = requirements.to_json()?;
        let io = |source| TypeRequirementsError::Io {
            path: self.out.clone(),
            source,
        };
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&self.out, json).map_err(io)?;
        Ok(TypeRequirementsSummary {
            out: self.out.clone(),
            requirements,
        })
    }
}

/// What [`TypeRequirementsCommand::run`] wrote.
///
/// Its [`Display`](fmt::Display) is the text the command prints: the path of the file written,
/// the number of types on the pages, with a sample definition, naming a feature and naming a
/// setting, the number of distinct features, and the features named by the most types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRequirementsSummary {
    /// The requirements file that was written.
    pub out: PathBuf,
    /// The requirements that were written.
    pub requirements: TypeRequirements,
}

impl fmt::Display for TypeRequirementsSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let requirements = &self.requirements;
        let naming = |named: fn(&super::TypeRequirement) -> bool| {
            requirements.types.values().filter(|r| named(r)).count()
        };
        let counts = requirements.feature_counts();
        writeln!(f, "wrote {}", self.out.display())?;
        writeln!(f, "types on the pages: {}", requirements.type_count())?;
        writeln!(f, "with a sample definition: {}", requirements.types.len())?;
        writeln!(
            f,
            "naming a feature: {}",
            naming(|r| !r.features.is_empty())
        )?;
        writeln!(
            f,
            "naming a setting: {}",
            naming(|r| !r.settings.is_empty())
        )?;
        writeln!(f, "distinct features: {}", counts.len())?;
        writeln!(f, "the {LISTED_FEATURES} features named by the most types:")?;
        for (feature, count) in counts.into_iter().take(LISTED_FEATURES) {
            writeln!(f, "{count:5}  {feature}")?;
        }
        Ok(())
    }
}

/// What is wrong with the arguments of the `type_requirements` command, and of the
/// `baseline_types` command that [`BaselineTypesError::Usage`](super::BaselineTypesError::Usage)
/// reports with the same type.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UsageProblem {
    /// No `--page` was given.
    #[error("no --page was given")]
    NoPage,
    /// The argument is not an option of the command.
    #[error("{option} is not an option")]
    UnknownOption {
        /// The argument.
        option: String,
    },
    /// The arguments ended before the option's value.
    #[error("{option} is missing its value")]
    MissingValue {
        /// The option.
        option: String,
    },
    /// A value of an option, other than a label, starts with `--`, which is how an option
    /// starts.
    #[error("{option} was given the value {value}, which starts with --")]
    ValueIsOption {
        /// The option.
        option: String,
        /// The value.
        value: String,
    },
    /// An option that the command requires was not given.
    #[error("{option} was not given")]
    OptionNotGiven {
        /// The option.
        option: String,
    },
    /// The label of a `--page` starts with `--`, which is how an option starts.
    #[error("--page was given the label {label}, which starts with --")]
    LabelIsOption {
        /// The label.
        label: String,
    },
    /// Two `--page` options have the same label.
    #[error("--page was given the label {label} more than once")]
    DuplicateLabel {
        /// The label.
        label: String,
    },
    /// `--out` was given more than once.
    #[error("{option} was given more than once")]
    RepeatedOption {
        /// The option.
        option: String,
    },
}

/// Why the `type_requirements` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TypeRequirementsError {
    /// The arguments are not a command.
    #[error("{0}\n\n{usage}", usage = USAGE)]
    Usage(UsageProblem),
    /// A page was refused.
    #[error(transparent)]
    Page(#[from] PageReadError),
    /// The requirements cannot be serialized.
    #[error("the requirements cannot be serialized")]
    Json(#[from] serde_json::Error),
    /// The requirements file cannot be written.
    #[error("cannot write {}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
}

impl From<UsageProblem> for TypeRequirementsError {
    fn from(problem: UsageProblem) -> Self {
        Self::Usage(problem)
    }
}
