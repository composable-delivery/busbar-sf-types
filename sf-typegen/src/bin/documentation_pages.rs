//! Writes the file of the documentation page of each metadata type.
//! [`DocumentationPagesCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::documentation_pages::DocumentationPagesCommand;

fn main() -> ExitCode {
    match DocumentationPagesCommand::parse(std::env::args().skip(1))
        .and_then(|command| command.run())
    {
        Ok(summary) => {
            print!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("documentation_pages: {error}");
            ExitCode::FAILURE
        }
    }
}
