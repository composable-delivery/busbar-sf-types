//! Reads every metadata file of a source-format directory in its canonical form and prints
//! only aggregate counts and schema paths: never a file name, a component name or a value.
//!
//! ```text
//! cargo run -p busbar-sf-types --example canonical_tree --features canonical,all-types,registry -- <directory>
//! ```
//!
//! A file is a metadata file when its name ends in `-meta.xml`; no other file is read. Its
//! type is looked up in the directories that hold it, nearest first: the type of a directory
//! with the file's suffix, such as `workflow` in `Order.workflow-meta.xml`, or the one type of a
//! directory of bundles, such as `aura`. A file that neither finds has the type the registry
//! names for its suffix, which is one of several for a shared suffix. The document of a folder,
//! `<name>-meta.xml`, has no suffix and is the folder type of its directory.
//!
//! Skipped and counted: a file whose type has no descriptor, by the type's name, and a file with
//! no type, whose suffix is not printed, since it may be part of a name.
//!
//! The exit status is a failure when a file is refused, unreadable or not well formed, or when
//! no file is digested.

use busbar_sf_types::canonical::{self, Options};
use busbar_sf_types::document::Document;
use busbar_sf_types::registry::{self, RegisteredType};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Default)]
struct Report {
    files: usize,
    skipped: BTreeMap<&'static str, usize>,
    no_type: usize,
    unreadable: usize,
    digested: BTreeMap<&'static str, usize>,
    refused: BTreeMap<&'static str, usize>,
    problems: BTreeMap<String, usize>,
    with_lists: usize,
    lists: BTreeMap<String, (usize, usize)>,
}

fn files(directory: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_dir() {
            files(&path, out)?;
        } else if path.to_string_lossy().ends_with("-meta.xml") {
            out.push(path);
        }
    }
    Ok(())
}

/// The registry type of the file at `path`, which begins with the name of the directory that was
/// given, so that the directory of one type can be given as well as a project.
fn type_of(path: &Path, suffix: Option<&str>) -> Option<&'static RegisteredType> {
    let mut directories = path
        .ancestors()
        .skip(1)
        .filter_map(|directory| directory.file_name()?.to_str());
    let Some(suffix) = suffix else {
        // The document of a folder, such as `reports/Sales-meta.xml`.
        return directories
            .find_map(|directory| registry::types_in(directory).find_map(|found| found.folder()));
    };
    directories
        .find_map(|directory| {
            registry::types_in(directory)
                .find(|found| found.suffix() == Some(suffix))
                .or_else(|| registry::strict_directory(directory))
        })
        .or_else(|| registry::type_with_suffix(suffix))
}

/// The schema path of a problem's path: its indices removed.
fn schema(path: &str) -> String {
    path.split('/')
        .map(|part| part.split('[').next().unwrap_or(part))
        .collect::<Vec<_>>()
        .join("/")
}

fn main() -> ExitCode {
    let Some(directory) = std::env::args_os().nth(1) else {
        eprintln!("usage: canonical_tree <source-format directory>");
        return ExitCode::FAILURE;
    };
    let directory = Path::new(&directory);
    let above = directory.parent().unwrap_or(Path::new(""));
    let mut paths = Vec::new();
    if let Err(error) = files(directory, &mut paths) {
        eprintln!("the directory cannot be read: {}", error.kind());
        return ExitCode::FAILURE;
    }
    let options = Options::new();
    let mut report = Report {
        files: paths.len(),
        ..Report::default()
    };
    for path in &paths {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        let suffix = name
            .as_deref()
            .and_then(|n| n.strip_suffix("-meta.xml"))
            .and_then(|n| n.rsplit_once('.'))
            .map(|(_, suffix)| suffix.to_owned());
        let relative = path.strip_prefix(above).unwrap_or(path);
        let Some(registered) = type_of(relative, suffix.as_deref()) else {
            report.no_type += 1;
            continue;
        };
        let Some(descriptor) = registered.descriptor() else {
            *report.skipped.entry(registered.name()).or_default() += 1;
            continue;
        };
        let type_name = descriptor
            .salesforce_name()
            .unwrap_or(descriptor.rust_name());
        let Ok(text) = std::fs::read_to_string(path) else {
            report.unreadable += 1;
            continue;
        };
        let Ok(document) = Document::parse(&text) else {
            report.unreadable += 1;
            continue;
        };
        match canonical::digest(&document, descriptor, &options) {
            Ok(digests) => {
                *report.digested.entry(type_name).or_default() += 1;
                if !digests.unclassified().is_empty() {
                    report.with_lists += 1;
                }
                for list in digests.unclassified() {
                    let entry = report.lists.entry(list.path().to_owned()).or_default();
                    entry.0 += 1;
                    entry.1 += list.lists();
                }
            }
            Err(error) => {
                *report.refused.entry(type_name).or_default() += 1;
                for problem in error.problems() {
                    let key = format!("{}: {}", schema(problem.path()), problem.kind());
                    *report.problems.entry(key).or_default() += 1;
                }
            }
        }
    }
    print(&report);
    if report.digested.is_empty() || !report.refused.is_empty() || report.unreadable > 0 {
        eprintln!("\na file was refused or unreadable, or no file was digested");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn print(report: &Report) {
    let digested: usize = report.digested.values().sum();
    let refused: usize = report.refused.values().sum();
    let skipped: usize = report.skipped.values().sum();
    println!("metadata files: {}", report.files);
    println!("digested: {digested}");
    println!("refused (no canonical form): {refused}");
    println!("skipped, the registry type has no descriptor: {skipped}");
    println!("skipped, no registry type: {}", report.no_type);
    println!("unreadable or not well formed: {}", report.unreadable);
    println!(
        "digested with an unclassified list of more than one item: {}",
        report.with_lists
    );
    println!("\nskipped by registry type:");
    for (type_name, count) in &report.skipped {
        println!("  {count:>6}  {type_name}");
    }
    println!("\nby type (digested, refused):");
    let mut types: Vec<&str> = report
        .digested
        .keys()
        .chain(report.refused.keys())
        .copied()
        .collect();
    types.sort_unstable();
    types.dedup();
    for type_name in types {
        println!(
            "  {:>6} {:>6}  {type_name}",
            report.digested.get(type_name).copied().unwrap_or(0),
            report.refused.get(type_name).copied().unwrap_or(0)
        );
    }
    println!("\nproblems by schema path and kind (count):");
    let mut problems: Vec<(&String, &usize)> = report.problems.iter().collect();
    problems.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (problem, count) in problems {
        println!("  {count:>6}  {problem}");
    }
    println!(
        "\nunclassified lists of more than one item: {} schema paths; the top 40 by documents (documents, lists):",
        report.lists.len()
    );
    let mut lists: Vec<(&String, &(usize, usize))> = report.lists.iter().collect();
    lists.sort_by(|a, b| {
        b.1 .0
            .cmp(&a.1 .0)
            .then(b.1 .1.cmp(&a.1 .1))
            .then(a.0.cmp(b.0))
    });
    for (path, (documents, occurrences)) in lists.iter().take(40) {
        println!("  {documents:>6} {occurrences:>6}  {path}");
    }
}
