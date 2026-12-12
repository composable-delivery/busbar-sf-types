//! Writes the fixture components as a Metadata API format directory.
//!
//! Usage: `write-fixture-components <output-dir>`. The directory must not exist or must be
//! empty. One line is printed for each file written.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use fixture_components::{component_files, write_directory};

fn main() -> ExitCode {
    let mut arguments = env::args_os().skip(1);
    let (Some(output), None) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: write-fixture-components <output-dir>");
        return ExitCode::from(2);
    };
    let root = PathBuf::from(output);
    let files = match component_files() {
        Ok(files) => files,
        Err(error) => return fail(&error),
    };
    if let Err(error) = write_directory(&root, &files) {
        return fail(&error);
    }
    for file in &files {
        println!("{}", root.join(file.path()).display());
    }
    ExitCode::SUCCESS
}

/// Prints `error` and its causes to standard error and returns the failing exit code.
fn fail(error: &dyn std::error::Error) -> ExitCode {
    eprintln!("error: {error}");
    let mut source = error.source();
    while let Some(cause) = source {
        eprintln!("  caused by: {cause}");
        source = cause.source();
    }
    ExitCode::FAILURE
}
