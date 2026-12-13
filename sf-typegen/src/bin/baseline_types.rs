//! Writes the file of the metadata types and settings that an org with no added feature
//! supports. [`BaselineTypesCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::type_requirements::BaselineTypesCommand;

fn main() -> ExitCode {
    match BaselineTypesCommand::parse(std::env::args().skip(1)).and_then(|command| command.run()) {
        Ok(summary) => {
            print!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("baseline_types: {:#}", anyhow::Error::from(error));
            ExitCode::FAILURE
        }
    }
}
