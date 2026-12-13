//! Filters describe files, generates typed sObject records from them, and reports the changes
//! between two describe snapshots. [`SObjectCommand`] documents the commands and options.

use std::process::ExitCode;

use sf_typegen::sobjects::SObjectCommand;

fn main() -> ExitCode {
    match SObjectCommand::parse(std::env::args().skip(1)).and_then(|command| command.run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sobject_records: {error}");
            ExitCode::FAILURE
        }
    }
}
