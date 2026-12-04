//! [`SchemaAdditionsCommand`]: the `schema_additions` command.

use super::comparison::Comparison;
use super::wsdl::{Wsdl, WsdlReadError, WsdlUnion};
use crate::declarations::{
    DeclarationSource, DeclarationSources, DeclaredSchema, DuplicatePackageError, GenerationError,
    PackageName, PackageNameError,
};
use std::fmt;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: schema_additions --wsdl <file> <label> [--wsdl <file> <label>]... \
                     [--declarations <metadata.d.ts>] [--out <file>]";

/// The default `--declarations`, relative to the current directory.
const DEFAULT_DECLARATIONS: &str = "node_modules/@salesforce/types/lib/metadata.d.ts";

/// The default `--out`, relative to the current directory.
const DEFAULT_OUT: &str = "sf-typegen/schema/wsdl-additions.json";

/// One run of the `schema_additions` command.
///
/// ```text
/// cargo run -p sf-typegen --bin schema_additions -- \
///     --wsdl <file> <label> [--wsdl <file> <label>]... \
///     [--declarations <metadata.d.ts>] [--out <file>]
/// ```
///
/// Each `--wsdl` names a WSDL file and the label recorded for it; the declarations of the files
/// are united, and where two files declare an element differently the first one given is kept.
/// Files are identified by label, so a label is given once, and it does not start with `--`.
/// `--declarations` is the `metadata.d.ts` of `@salesforce/types` and `--out` the additions
/// file; each is given at most once, and its value does not start with `--`. Their defaults are paths relative to the current
/// directory, not to the workspace root: `node_modules/@salesforce/types/lib/metadata.d.ts` and
/// `sf-typegen/schema/wsdl-additions.json`.
///
/// [`run`](Self::run) writes the additions file and returns a [`SchemaAdditionsSummary`] for the
/// caller to print.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::schema_additions::SchemaAdditionsCommand;
///
/// let command = SchemaAdditionsCommand::parse(["--wsdl", "metadata.wsdl", "Scratch org"])?;
/// print!("{}", command.run()?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaAdditionsCommand {
    /// Each WSDL file with its label, in precedence order.
    pub wsdls: Vec<(PathBuf, String)>,
    /// The `metadata.d.ts` the WSDL files are compared with.
    pub declarations: PathBuf,
    /// The additions file.
    pub out: PathBuf,
}

impl SchemaAdditionsCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`SchemaAdditionsError::Usage`] with the [`UsageProblem`] found first.
    pub fn parse<I, S>(args: I) -> Result<Self, SchemaAdditionsError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut wsdls: Vec<(PathBuf, String)> = Vec::new();
        let mut declarations = None;
        let mut out = None;
        let mut args = args.into_iter().map(Into::into);
        while let Some(option) = args.next() {
            let mut value = || {
                args.next().ok_or_else(|| UsageProblem::MissingValue {
                    option: option.clone(),
                })
            };
            match option.as_str() {
                "--wsdl" => {
                    let path = PathBuf::from(value()?);
                    let label = value()?;
                    if label.starts_with("--") {
                        return Err(UsageProblem::LabelIsOption { label }.into());
                    }
                    if wsdls.iter().any(|(_, held)| *held == label) {
                        return Err(UsageProblem::DuplicateLabel { label }.into());
                    }
                    wsdls.push((path, label));
                }
                "--declarations" | "--out" => {
                    let slot = if option == "--out" {
                        &mut out
                    } else {
                        &mut declarations
                    };
                    if slot.is_some() {
                        return Err(UsageProblem::RepeatedOption { option }.into());
                    }
                    let path = value()?;
                    if path.starts_with("--") {
                        return Err(UsageProblem::MissingValue { option }.into());
                    }
                    *slot = Some(PathBuf::from(path));
                }
                _ => return Err(UsageProblem::UnknownOption { option }.into()),
            }
        }
        if wsdls.is_empty() {
            return Err(UsageProblem::NoWsdl.into());
        }
        Ok(Self {
            wsdls,
            declarations: declarations.unwrap_or_else(|| PathBuf::from(DEFAULT_DECLARATIONS)),
            out: out.unwrap_or_else(|| PathBuf::from(DEFAULT_OUT)),
        })
    }

    /// Reads the declarations and the WSDL files, compares them and writes the additions file.
    ///
    /// Sources that disagree do not make this fail; the returned summary lists the
    /// disagreements and [`sources_disagree`](SchemaAdditionsSummary::sources_disagree) tells
    /// whether there are any.
    ///
    /// # Errors
    ///
    /// Returns the [`SchemaAdditionsError`] of the step that failed.
    pub fn run(&self) -> Result<SchemaAdditionsSummary, SchemaAdditionsError> {
        let declared = self.read_declarations()?;
        let wsdls = self
            .wsdls
            .iter()
            .map(|(path, label)| Wsdl::read(path, label))
            .collect::<Result<Vec<_>, _>>()?;
        let comparison = Comparison::of(&declared, WsdlUnion::of(wsdls));
        let json = comparison.additions.to_json()?;
        let io = |source| SchemaAdditionsError::Io {
            path: self.out.clone(),
            source,
        };
        if let Some(parent) = self.out.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&self.out, json).map_err(io)?;
        Ok(SchemaAdditionsSummary {
            out: self.out.clone(),
            comparison,
        })
    }

    fn read_declarations(&self) -> Result<DeclaredSchema, SchemaAdditionsError> {
        let root = self.declarations.parent().unwrap_or(Path::new("."));
        let file = self
            .declarations
            .file_name()
            .map(PathBuf::from)
            .ok_or(UsageProblem::DeclarationsNotAFile)?;
        let source =
            DeclarationSource::listed(PackageName::new("@salesforce/types")?, root, [file.clone()])
                .with_export("metadata", file);
        let sources = DeclarationSources::new([source])?;
        Ok(DeclaredSchema::read(&sources)?)
    }
}

/// What [`SchemaAdditionsCommand::run`] wrote and found.
///
/// Its [`Display`](fmt::Display) is the text the command prints: the path of the file written,
/// the count of each section and each disagreement that was not written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaAdditionsSummary {
    /// The additions file that was written.
    pub out: PathBuf,
    /// The additions and the disagreements between the sources.
    pub comparison: Comparison,
}

impl SchemaAdditionsSummary {
    /// Returns whether the sources disagree, that is, whether any [`Disagreement`] was found
    /// and not written.
    ///
    /// [`Disagreement`]: super::Disagreement
    #[must_use]
    pub fn sources_disagree(&self) -> bool {
        !self.comparison.disagreements.is_empty()
    }
}

impl fmt::Display for SchemaAdditionsSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "wrote {}", self.out.display())?;
        write!(f, "{}", self.comparison)
    }
}

/// What is wrong with the arguments of the command.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UsageProblem {
    /// No `--wsdl` was given.
    #[error("no --wsdl was given")]
    NoWsdl,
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
    /// The label of a `--wsdl` starts with `--`, which is how an option starts.
    #[error("--wsdl was given the label {label}, which starts with --")]
    LabelIsOption {
        /// The label.
        label: String,
    },
    /// Two `--wsdl` options have the same label.
    #[error("--wsdl was given the label {label} more than once")]
    DuplicateLabel {
        /// The label.
        label: String,
    },
    /// `--declarations` or `--out` was given more than once.
    #[error("{option} was given more than once")]
    RepeatedOption {
        /// The option.
        option: String,
    },
    /// The value of `--declarations` has no file name.
    #[error("--declarations does not name a file")]
    DeclarationsNotAFile,
}

/// Why the `schema_additions` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SchemaAdditionsError {
    /// The arguments are not a command.
    #[error("{0}\n\n{usage}", usage = USAGE)]
    Usage(#[from] UsageProblem),
    /// A WSDL file was refused.
    #[error(transparent)]
    Wsdl(#[from] WsdlReadError),
    /// The declarations cannot be read.
    #[error("the declarations cannot be read: {0}")]
    Declarations(#[from] GenerationError),
    /// The package name of the declarations source is not valid.
    #[error(transparent)]
    PackageName(#[from] PackageNameError),
    /// The declarations source is already present.
    #[error(transparent)]
    DuplicatePackage(#[from] DuplicatePackageError),
    /// The additions cannot be serialized.
    #[error("the additions cannot be serialized: {0}")]
    Json(#[from] serde_json::Error),
    /// The additions file cannot be written.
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

    fn usage_problem(args: &[&str]) -> (UsageProblem, String) {
        match SchemaAdditionsCommand::parse(args.iter().copied()) {
            Err(error @ SchemaAdditionsError::Usage(_)) => {
                let message = error.to_string();
                let SchemaAdditionsError::Usage(problem) = error else {
                    unreachable!("matched above")
                };
                (problem, message)
            }
            other => panic!("{args:?} is not a usage error: {other:?}"),
        }
    }

    #[test]
    fn options_parse_with_defaults() {
        let command =
            SchemaAdditionsCommand::parse(["--wsdl", "a.wsdl", "A", "--wsdl", "b.wsdl", "B"])
                .unwrap();
        assert_eq!(
            command.wsdls,
            [
                (PathBuf::from("a.wsdl"), "A".to_owned()),
                (PathBuf::from("b.wsdl"), "B".to_owned())
            ]
        );
        assert_eq!(command.out, PathBuf::from(DEFAULT_OUT));
        assert_eq!(command.declarations, PathBuf::from(DEFAULT_DECLARATIONS));
    }

    #[test]
    fn options_given_once_replace_the_defaults() {
        let command = SchemaAdditionsCommand::parse([
            "--wsdl",
            "a.wsdl",
            "A",
            "--out",
            "out.json",
            "--declarations",
            "m.d.ts",
        ])
        .unwrap();
        assert_eq!(command.out, PathBuf::from("out.json"));
        assert_eq!(command.declarations, PathBuf::from("m.d.ts"));
    }

    #[test]
    fn no_wsdl_is_refused() {
        let (problem, message) = usage_problem(&[]);
        assert_eq!(problem, UsageProblem::NoWsdl);
        assert!(message.contains("--wsdl"), "{message}");
    }

    #[test]
    fn an_unknown_option_is_refused_by_name() {
        let (problem, message) = usage_problem(&["--nope"]);
        assert_eq!(
            problem,
            UsageProblem::UnknownOption {
                option: "--nope".to_owned()
            }
        );
        assert!(message.contains("--nope"), "{message}");
    }

    #[test]
    fn an_option_without_its_value_is_refused_by_name() {
        for (args, option) in [
            (&["--wsdl", "a.wsdl"][..], "--wsdl"),
            (&["--wsdl"][..], "--wsdl"),
            (&["--wsdl", "a.wsdl", "A", "--out"][..], "--out"),
            (
                &["--wsdl", "a.wsdl", "A", "--declarations"][..],
                "--declarations",
            ),
        ] {
            let (problem, message) = usage_problem(args);
            assert_eq!(
                problem,
                UsageProblem::MissingValue {
                    option: option.to_owned()
                },
                "{args:?}"
            );
            assert!(message.contains(option), "{message}");
        }
    }

    #[test]
    fn a_value_that_starts_with_two_dashes_is_refused_as_a_missing_value() {
        for option in ["--declarations", "--out"] {
            let other = if option == "--out" {
                "--declarations"
            } else {
                "--out"
            };
            let (problem, message) = usage_problem(&["--wsdl", "a.wsdl", "L", option, other, "x"]);
            assert_eq!(
                problem,
                UsageProblem::MissingValue {
                    option: option.to_owned()
                },
                "{option}"
            );
            assert!(message.contains(option), "{message}");
        }
    }

    #[test]
    fn a_label_that_starts_with_two_dashes_is_refused() {
        let (problem, message) = usage_problem(&["--wsdl", "a.wsdl", "--out"]);
        assert_eq!(
            problem,
            UsageProblem::LabelIsOption {
                label: "--out".to_owned()
            }
        );
        assert!(
            message.contains("--wsdl") && message.contains("--out"),
            "{message}"
        );
    }

    #[test]
    fn a_label_given_twice_is_refused() {
        let (problem, message) = usage_problem(&["--wsdl", "a.wsdl", "L", "--wsdl", "b.wsdl", "L"]);
        assert_eq!(
            problem,
            UsageProblem::DuplicateLabel {
                label: "L".to_owned()
            }
        );
        assert!(message.contains("--wsdl"), "{message}");
    }

    #[test]
    fn a_single_value_option_given_twice_is_refused_by_name() {
        for option in ["--declarations", "--out"] {
            let (problem, message) =
                usage_problem(&["--wsdl", "a.wsdl", "L", option, "x", option, "y"]);
            assert_eq!(
                problem,
                UsageProblem::RepeatedOption {
                    option: option.to_owned()
                }
            );
            assert!(message.contains(option), "{message}");
        }
    }
}
