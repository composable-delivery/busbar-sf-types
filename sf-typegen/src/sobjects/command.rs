//! [`SObjectCommand`]: the `sobject_records` command.

use std::path::PathBuf;

use super::generation::api_folder;
use super::{
    filter, FilterError, SObjectApi, SObjectChanges, SObjectGeneration, SObjectGenerationError,
    SObjectName, SObjectOutput, SObjectTarget,
};
use crate::categories::SOBJECTS;

/// One run of the `sobject_records` command.
///
/// ```text
/// cargo run -p sf-typegen --bin sobject_records -- <command> [options]
///
/// filter    --raw <dir> --api rest|tooling --objects <A,B,..> [--out <dir>] [--dependent]
///           filters the raw describes <dir>/<Name>.json into <out>/rest|tooling/<Name>.json
///           (default out sf-typegen/describe)
/// generate  [--describe <dir>] [--objects <rest:A,tooling:B,..>] [--module-dir <dir>]
///           [--manifest <file>] [--dependent]
///           generates records (defaults: sf-typegen/describe, every listed object,
///           crates/sf-types/src/sobjects, crates/sf-types/Cargo.toml)
/// changes   --old <dir> --new <dir> [--out <file>]
///           writes the changes report between two describe directories
///           (default out CHANGES-sobjects-<old version>-<new version>.md)
/// ```
///
/// `--dependent` selects [`SObjectTarget::DependentCrate`]: records of any object of one's
/// own org, custom fields included, generated into one's own crate. That is how a user gets
/// records of an object `busbar-sf-types` does not list:
///
/// ```text
/// sobject_records filter --raw describes --api rest --objects Account,Contact --out describe --dependent
/// sobject_records generate --describe describe --objects rest:Account,rest:Contact \
///     --module-dir src/sobjects --dependent
/// ```
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::sobjects::SObjectCommand;
///
/// let command = SObjectCommand::parse(["generate", "--dependent", "--module-dir", "src/sobjects"])?;
/// command.run()?;
/// # Ok::<(), sf_typegen::sobjects::CommandError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SObjectCommand {
    /// Filters raw describes into committed ones, with [`filter`](super::filter).
    Filter {
        /// The directory of raw describe files, `<Name>.json`.
        raw_dir: PathBuf,
        /// The API the raw describes are of.
        api: SObjectApi,
        /// The objects to filter.
        objects: Vec<SObjectName>,
        /// The directory that receives `rest/` or `tooling/`.
        out_dir: PathBuf,
        /// The crate the records are for.
        target: SObjectTarget,
    },
    /// Generates records, with [`SObjectGeneration`](super::SObjectGeneration).
    Generate {
        /// The directory of committed describes.
        describe_dir: PathBuf,
        /// The objects to generate.
        objects: Vec<(SObjectApi, SObjectName)>,
        /// Where to write.
        output: SObjectOutput,
        /// The crate the records are for.
        target: SObjectTarget,
    },
    /// Writes the changes report, with [`SObjectChanges`](super::SObjectChanges).
    Changes {
        /// The older describe directory.
        old_dir: PathBuf,
        /// The newer describe directory.
        new_dir: PathBuf,
        /// The report file, or `None` for the default name.
        out: Option<PathBuf>,
    },
}

impl SObjectCommand {
    /// Parses the command's arguments, without the program name.
    ///
    /// # Errors
    ///
    /// Returns [`CommandError::Usage`] for an unknown command or option, a missing value, an
    /// `--api` that is neither `rest` nor `tooling`, or an `--objects` entry that is not an
    /// [`SObjectName`] (for `generate`, after its `rest:` or `tooling:` prefix). The message
    /// names the entry by its position, one-based, and the broken rule, not by its text.
    pub fn parse<I, S>(args: I) -> Result<Self, CommandError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut args = args.into_iter().map(Into::into);
        let Some(command) = args.next() else {
            return Err(usage("no command"));
        };
        let mut options: Vec<(String, Option<String>)> = Vec::new();
        while let Some(flag) = args.next() {
            if flag == "--dependent" {
                options.push((flag, None));
                continue;
            }
            let known = matches!(
                flag.as_str(),
                "--raw"
                    | "--api"
                    | "--objects"
                    | "--out"
                    | "--describe"
                    | "--module-dir"
                    | "--manifest"
                    | "--old"
                    | "--new"
            );
            if !known {
                return Err(usage("an unknown option"));
            }
            let Some(value) = args.next() else {
                return Err(usage("an option without its value"));
            };
            options.push((flag, Some(value)));
        }
        let allowed: &[&str] = match command.as_str() {
            "filter" => &["--raw", "--api", "--objects", "--out", "--dependent"],
            "generate" => &[
                "--describe",
                "--objects",
                "--module-dir",
                "--manifest",
                "--dependent",
            ],
            "changes" => &["--old", "--new", "--out"],
            _ => return Err(usage("an unknown command")),
        };
        if options
            .iter()
            .any(|(flag, _)| !allowed.contains(&flag.as_str()))
        {
            return Err(usage("an option the command does not take"));
        }
        let value = |name: &str| -> Option<String> {
            options
                .iter()
                .rev()
                .find(|(flag, _)| flag == name)
                .and_then(|(_, value)| value.clone())
        };
        let target = if options.iter().any(|(flag, _)| flag == "--dependent") {
            SObjectTarget::DependentCrate
        } else {
            SObjectTarget::BusbarSfTypes
        };
        let required =
            |name: &str| value(name).ok_or_else(|| usage("a required option is missing"));
        match command.as_str() {
            "filter" => {
                let api = parse_api(&required("--api")?)?;
                let objects = required("--objects")?
                    .split(',')
                    .enumerate()
                    .map(|(index, name)| parse_name(index, name))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Self::Filter {
                    raw_dir: PathBuf::from(required("--raw")?),
                    api,
                    objects,
                    out_dir: PathBuf::from(
                        value("--out").unwrap_or_else(|| "sf-typegen/describe".to_owned()),
                    ),
                    target,
                })
            }
            "generate" => {
                let objects = match value("--objects") {
                    None => SOBJECTS
                        .iter()
                        .map(|listed| (listed.api, SObjectName::from_static(listed.api_name)))
                        .collect(),
                    Some(list) => list
                        .split(',')
                        .enumerate()
                        .map(|(index, entry)| {
                            let (api, name) = entry.split_once(':').ok_or_else(|| {
                                usage(&format!(
                                    "--objects entry {} has no rest: or tooling: prefix",
                                    index + 1
                                ))
                            })?;
                            Ok((parse_api(api)?, parse_name(index, name)?))
                        })
                        .collect::<Result<Vec<_>, CommandError>>()?,
                };
                let manifest = match (value("--manifest"), target) {
                    (Some(manifest), _) => Some(PathBuf::from(manifest)),
                    (None, SObjectTarget::BusbarSfTypes) => {
                        Some(PathBuf::from("crates/sf-types/Cargo.toml"))
                    }
                    (None, SObjectTarget::DependentCrate) => None,
                };
                Ok(Self::Generate {
                    describe_dir: PathBuf::from(
                        value("--describe").unwrap_or_else(|| "sf-typegen/describe".to_owned()),
                    ),
                    objects,
                    output: SObjectOutput {
                        module_dir: PathBuf::from(
                            value("--module-dir")
                                .unwrap_or_else(|| "crates/sf-types/src/sobjects".to_owned()),
                        ),
                        manifest,
                    },
                    target,
                })
            }
            _ => Ok(Self::Changes {
                old_dir: PathBuf::from(required("--old")?),
                new_dir: PathBuf::from(required("--new")?),
                out: value("--out").map(PathBuf::from),
            }),
        }
    }

    /// Runs the command.
    ///
    /// # Errors
    ///
    /// Returns the [`CommandError`] of the step that failed.
    pub fn run(&self) -> Result<(), CommandError> {
        match self {
            Self::Filter {
                raw_dir,
                api,
                objects,
                out_dir,
                target,
            } => {
                let folder = out_dir.join(api_folder(*api));
                for name in objects {
                    let path = raw_dir.join(format!("{}.json", name.as_str()));
                    let raw = read(&path)?;
                    let kept =
                        filter(&raw, *api, *target).map_err(|source| CommandError::Filter {
                            path: path.clone(),
                            source,
                        })?;
                    let out = folder.join(format!("{}.json", name.as_str()));
                    let mut text =
                        serde_json::to_string_pretty(&kept.describe).map_err(|error| {
                            CommandError::Io {
                                path: out.clone(),
                                source: std::io::Error::other(error),
                            }
                        })?;
                    text.push('\n');
                    write(&out, &text)?;
                }
                Ok(())
            }
            Self::Generate {
                describe_dir,
                objects,
                output,
                target,
            } => {
                let generation =
                    SObjectGeneration::read(describe_dir, objects.iter().cloned(), *target)?;
                for object in generation.write(output)? {
                    println!(
                        "{} {}: {} fields, {} picklist enums, {} secret fields",
                        api_folder(object.api),
                        object.api_name,
                        object.fields,
                        object.picklist_enums,
                        object.secret_fields
                    );
                }
                Ok(())
            }
            Self::Changes {
                old_dir,
                new_dir,
                out,
            } => {
                let (old_version, old) = snapshot(old_dir)?;
                let (new_version, new) = snapshot(new_dir)?;
                let report = SObjectChanges::compare(&old, &new);
                let path = out.clone().unwrap_or_else(|| {
                    PathBuf::from(format!("CHANGES-sobjects-{old_version}-{new_version}.md"))
                });
                let mut text = report.to_markdown(&old_version, &new_version);
                text.push('\n');
                write(&path, &text)
            }
        }
    }
}

/// A usage error naming what is wrong, with the usage text.
fn usage(what: &str) -> CommandError {
    CommandError::Usage {
        message: format!(
            "{what}\n\nusage: sobject_records filter --raw <dir> --api rest|tooling --objects \
             <A,B,..> [--out <dir>] [--dependent]\n       sobject_records generate [--describe \
             <dir>] [--objects <rest:A,tooling:B,..>] [--module-dir <dir>] [--manifest <file>] \
             [--dependent]\n       sobject_records changes --old <dir> --new <dir> [--out \
             <file>]"
        ),
    }
}

fn parse_api(text: &str) -> Result<SObjectApi, CommandError> {
    match text {
        "rest" => Ok(SObjectApi::Rest),
        "tooling" => Ok(SObjectApi::Tooling),
        _ => Err(usage("--api is neither rest nor tooling")),
    }
}

/// The `--objects` entry at `index`, zero-based, as an [`SObjectName`]; a refusal names the
/// entry by its one-based position and the broken rule.
fn parse_name(index: usize, text: &str) -> Result<SObjectName, CommandError> {
    text.parse().map_err(|error: super::ParseSObjectNameError| {
        usage(&format!("--objects entry {}: {error}", index + 1))
    })
}

fn read(path: &std::path::Path) -> Result<String, CommandError> {
    std::fs::read_to_string(path).map_err(|source| CommandError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn write(path: &std::path::Path, text: &str) -> Result<(), CommandError> {
    let io = |source| CommandError::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    std::fs::write(path, text).map_err(io)
}

/// The API version and every describe of the describe directory `dir`.
fn snapshot(
    dir: &std::path::Path,
) -> Result<(String, Vec<(SObjectApi, super::DescribeSObject)>), CommandError> {
    let version = read(&dir.join("api-version.txt"))?.trim().to_owned();
    let mut objects = Vec::new();
    for api in [SObjectApi::Rest, SObjectApi::Tooling] {
        let folder = dir.join(api_folder(api));
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .collect();
        paths.sort();
        for path in paths {
            let text = read(&path)?;
            let describe = serde_json::from_str(&text).map_err(|error| CommandError::Filter {
                path: path.clone(),
                source: FilterError::Parse {
                    line: error.line(),
                    column: error.column(),
                    category: error.classify().into(),
                },
            })?;
            objects.push((api, describe));
        }
    }
    Ok((version, objects))
}

/// Why the `sobject_records` command stopped.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CommandError {
    /// The arguments are not a command.
    #[error("{message}")]
    Usage {
        /// What is wrong, and the usage text.
        message: String,
    },
    /// A raw describe was refused.
    #[error("{}: {source}", path.display())]
    Filter {
        /// The raw describe file.
        path: PathBuf,
        /// Why.
        #[source]
        source: FilterError,
    },
    /// The generation stopped.
    #[error(transparent)]
    Generation(#[from] SObjectGenerationError),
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
