//! Writes the file of the API versions each Metadata API type, field and enum value is
//! declared in. [`ApiVersionsCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::api_versions::ApiVersionsCommand;

fn main() -> ExitCode {
    match ApiVersionsCommand::parse(std::env::args().skip(1)).and_then(|command| command.run()) {
        Ok(summary) => {
            print!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("api_versions: {error}");
            ExitCode::FAILURE
        }
    }
}
