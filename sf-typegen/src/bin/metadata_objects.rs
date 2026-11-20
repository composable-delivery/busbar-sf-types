//! Generates the table of described metadata objects from the committed `describeMetadata`
//! result. [`MetadataObjectsCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::metadata_objects::MetadataObjectsCommand;

fn main() -> ExitCode {
    match MetadataObjectsCommand::parse(std::env::args().skip(1)).and_then(|command| command.run())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("metadata_objects: {error}");
            ExitCode::FAILURE
        }
    }
}
