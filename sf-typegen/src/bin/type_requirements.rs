//! Writes the file of the scratch-org features and settings each metadata type needs.
//! [`TypeRequirementsCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::type_requirements::TypeRequirementsCommand;

fn main() -> ExitCode {
    match TypeRequirementsCommand::parse(std::env::args().skip(1)).and_then(|command| command.run())
    {
        Ok(summary) => {
            print!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("type_requirements: {:#}", anyhow::Error::from(error));
            ExitCode::FAILURE
        }
    }
}
