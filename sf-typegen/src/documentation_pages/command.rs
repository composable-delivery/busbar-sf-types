//! [`DocumentationPagesCommand`]: the `documentation_pages` command.

use super::pages::{DocumentationPages, DocumentationPagesError};
use std::fmt;
use std::path::PathBuf;

const USAGE: &str = "usage: documentation_pages --guide <file> [--out <file>]";

/// The default `--out`, relative to the current directory.
const DEFAULT_OUT: &str = "sf-typegen/schema/documentation-pages.json";

/// One run of the `documentation_pages` command.
///
/// ```text
/// cargo run -p sf-typegen --bin documentation_pages -- --guide <file> [--out <file>]
/// ```
///
/// `--guide` is a file that holds what the documentation site returns for the Metadata API
/// Developer Guide, which [`DocumentationPages::from_guide`] reads:
///
/// ```text
/// curl --fail --silent --show-error --output <file> \
///     https://developer.salesforce.com/docs/get_document/atlas.en-us.api_meta.meta
/// ```
///
/// `--out` is the file written, by default `sf-typegen/schema/documentation-pages.json`
/// relative to the current directory. Each option is given at most once, and its value does
/// not start with `--`.
///
/// [`run`](Self::run) writes the file and returns a [`DocumentationPagesSummary`] for the
/// caller to print.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::documentation_pages::DocumentationPagesCommand;
///
/// let command = DocumentationPagesCommand::parse(["--guide", "api_meta.json"])?;
/// print!("{}", command.run()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentationPagesCommand {
    /// The file of the guide.
    pub guide: PathBuf,
    /// The documentation pages file.
    pub out: PathBuf,
}

impl DocumentationPagesCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentationPagesCommandError::Usage`] with the [`UsageProblem`] found
    /// first.
    pub fn parse<I, S>(args: I) -> Result<Self, DocumentationPagesCommandError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut guide = None;
        let mut out = None;
        let mut args = args.into_iter().map(Into::into);
        while let Some(option) = args.next() {
            let slot = match option.as_str() {
                "--guide" => &mut guide,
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
            guide: guide.map(PathBuf::from).ok_or(UsageProblem::NoGuide)?,
            out: PathBuf::from(out.unwrap_or_else(|| DEFAULT_OUT.to_owned())),
        })
    }

    /// Reads the guide and writes the documentation pages file.
    ///
    /// # Errors
    ///
    /// Returns [`DocumentationPagesCommandError::Io`] for a file that cannot be read or
    /// written and [`DocumentationPagesCommandError::Guide`] for a guide that
    /// [`DocumentationPages::from_guide`] refuses.
    pub fn run(&self) -> Result<DocumentationPagesSummary, DocumentationPagesCommandError> {
        let io = |path: &PathBuf| {
            let path = path.clone();
            move |source| DocumentationPagesCommandError::Io { path, source }
        };
        let guide = std::fs::read_to_string(&self.guide).map_err(io(&self.guide))?;
        let pages = DocumentationPages::from_guide(&guide).map_err(|source| {
            DocumentationPagesCommandError::Guide {
                path: self.guide.clone(),
                source,
            }
        })?;
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io(&self.out))?;
        }
        std::fs::write(&self.out, pages.to_json()).map_err(io(&self.out))?;
        Ok(DocumentationPagesSummary {
            out: self.out.clone(),
            pages,
        })
    }
}

/// What [`DocumentationPagesCommand::run`] wrote.
///
/// Its `Display` is one line that names the file, the guide, the API version and the number
/// of pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentationPagesSummary {
    /// The file written.
    pub out: PathBuf,
    /// The pages it holds.
    pub pages: DocumentationPages,
}

impl fmt::Display for DocumentationPagesSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "wrote {}: {} pages of the {} for API version {}",
            self.out.display(),
            self.pages.len(),
            self.pages.guide(),
            self.pages.api_version()
        )
    }
}

/// What is wrong with the arguments of the `documentation_pages` command.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UsageProblem {
    /// An argument is not an option of the command.
    #[error("unknown option `{option}`")]
    UnknownOption {
        /// The argument.
        option: String,
    },
    /// An option is given twice.
    #[error("`{option}` is given more than once")]
    RepeatedOption {
        /// The option.
        option: String,
    },
    /// An option is the last argument, or the argument after it starts with `--`.
    #[error("`{option}` needs a value")]
    MissingValue {
        /// The option.
        option: String,
    },
    /// `--guide` is not given.
    #[error("`--guide` is required")]
    NoGuide,
}

/// The error of the `documentation_pages` command.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DocumentationPagesCommandError {
    /// The arguments are not those of the command.
    #[error("{0}\n{USAGE}")]
    Usage(#[from] UsageProblem),
    /// A file could not be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The error of the operating system.
        source: std::io::Error,
    },
    /// The guide file does not hold a guide with the pages of the metadata types.
    #[error("{}: {source}", path.display())]
    Guide {
        /// The guide file.
        path: PathBuf,
        /// Why it was refused.
        source: DocumentationPagesError,
    },
}
