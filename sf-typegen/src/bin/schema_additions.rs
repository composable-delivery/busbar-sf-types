//! Writes the file of what Metadata API WSDL files hold that the declarations lack.
//! [`SchemaAdditionsCommand`] documents the options.

use std::process::ExitCode;

use sf_typegen::schema_additions::SchemaAdditionsCommand;

fn main() -> ExitCode {
    match SchemaAdditionsCommand::parse(std::env::args().skip(1)).and_then(|command| command.run())
    {
        Ok(summary) => {
            print!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("schema_additions: {error}");
            ExitCode::FAILURE
        }
    }
}
