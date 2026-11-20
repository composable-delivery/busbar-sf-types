//! [`SchemaAdditionsCommand`]: the `schema_additions` command.

use super::comparison::Comparison;
use super::wsdl::{Wsdl, WsdlReadError, WsdlUnion};
use crate::declarations::{
    DeclarationSource, DeclarationSources, DeclaredSchema, DuplicatePackageError, GenerationError,
    PackageName, PackageNameError,
};
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: schema_additions --wsdl <file> <label> [--wsdl <file> <label>]... \
                     [--declarations <metadata.d.ts>] [--out <file>]";

/// The default `--declarations`, relative to the workspace root.
const DEFAULT_DECLARATIONS: &str = "node_modules/@salesforce/types/lib/metadata.d.ts";

/// The default `--out`, relative to the workspace root.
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
/// are united, and where two files declare an element differently the first one given is kept. `--declarations` is the `metadata.d.ts` of
/// `@salesforce/types` (default `node_modules/@salesforce/types/lib/metadata.d.ts`) and `--out`
/// the additions file (default `sf-typegen/schema/wsdl-additions.json`). The command writes the
/// file and prints the count of each section and each disagreement it did not write.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::schema_additions::SchemaAdditionsCommand;
///
/// let command = SchemaAdditionsCommand::parse(["--wsdl", "metadata.wsdl", "Scratch org"])?;
/// command.run()?;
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
    /// Returns [`SchemaAdditionsError::Usage`] for an unknown option, an option without its
    /// value, or no `--wsdl`.
    pub fn parse<I, S>(args: I) -> Result<Self, SchemaAdditionsError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut wsdls = Vec::new();
        let mut declarations = PathBuf::from(DEFAULT_DECLARATIONS);
        let mut out = PathBuf::from(DEFAULT_OUT);
        let mut args = args.into_iter().map(Into::into);
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| usage("an option without its value"))
            };
            match flag.as_str() {
                "--wsdl" => {
                    let path = PathBuf::from(value()?);
                    wsdls.push((path, value()?));
                }
                "--declarations" => declarations = PathBuf::from(value()?),
                "--out" => out = PathBuf::from(value()?),
                _ => return Err(usage("an unknown option")),
            }
        }
        if wsdls.is_empty() {
            return Err(usage("no --wsdl"));
        }
        Ok(Self {
            wsdls,
            declarations,
            out,
        })
    }

    /// Reads the declarations and the WSDL files, compares them, writes the additions file and
    /// prints the summary.
    ///
    /// # Errors
    ///
    /// Returns the [`SchemaAdditionsError`] of the step that failed.
    pub fn run(&self) -> Result<Comparison, SchemaAdditionsError> {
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
        println!("wrote {}", self.out.display());
        print!("{comparison}");
        Ok(comparison)
    }

    fn read_declarations(&self) -> Result<DeclaredSchema, SchemaAdditionsError> {
        let root = self.declarations.parent().unwrap_or(Path::new("."));
        let file = self
            .declarations
            .file_name()
            .map(PathBuf::from)
            .ok_or_else(|| usage("--declarations does not name a file"))?;
        let source =
            DeclarationSource::listed(PackageName::new("@salesforce/types")?, root, [file.clone()])
                .with_export("metadata", file);
        let sources = DeclarationSources::new([source])?;
        Ok(DeclaredSchema::read(&sources)?)
    }
}

fn usage(what: &str) -> SchemaAdditionsError {
    SchemaAdditionsError::Usage {
        message: format!("{what}\n\n{USAGE}"),
    }
}

/// Why the `schema_additions` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SchemaAdditionsError {
    /// The arguments are not a command.
    #[error("{message}")]
    Usage {
        /// What is wrong, and the usage text.
        message: String,
    },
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
    fn missing_wsdl_unknown_option_and_missing_value_are_refused() {
        assert!(SchemaAdditionsCommand::parse(Vec::<String>::new()).is_err());
        assert!(SchemaAdditionsCommand::parse(["--nope"]).is_err());
        assert!(SchemaAdditionsCommand::parse(["--wsdl", "a.wsdl"]).is_err());
    }
}
