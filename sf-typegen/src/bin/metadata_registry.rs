//! Generates the table of registered metadata types from the committed registry file.
//! [`RegistryCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::registry::RegistryCommand;

fn main() -> ExitCode {
    match RegistryCommand::parse(std::env::args().skip(1)).and_then(|command| command.run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("metadata_registry: {error}");
            ExitCode::FAILURE
        }
    }
}
