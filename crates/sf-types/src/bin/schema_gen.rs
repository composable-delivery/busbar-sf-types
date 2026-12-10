//! JSON Schema generator for Salesforce metadata types using schemars.
//!
//! The manifest builds it only with the `schemars` feature; built without it, as a copy of
//! the sources with no `[[bin]]` table is, it states that and exits with a failure.

#[cfg(feature = "schemars")]
use busbar_sf_types::descriptor::catalog;
#[cfg(feature = "schemars")]
use busbar_sf_types::schema_registry::schema_for_type;
#[cfg(feature = "schemars")]
use std::env;
#[cfg(feature = "schemars")]
use std::fs;
#[cfg(feature = "schemars")]
use std::path::PathBuf;

#[cfg(not(feature = "schemars"))]
fn main() -> std::process::ExitCode {
    eprintln!("schema-gen: build it with the `schemars` feature");
    std::process::ExitCode::FAILURE
}

#[cfg(feature = "schemars")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let output_dir = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        // Assume running from workspace root
        PathBuf::from("site/public/schemas")
    };

    fs::create_dir_all(&output_dir)?;

    let mut generated = Vec::new();

    for type_name in catalog().types().iter().map(|t| t.rust_name()) {
        if let Some(json) = schema_for_type(type_name) {
            let path = output_dir.join(format!("{}.json", type_name));
            fs::write(&path, serde_json::to_string_pretty(&json)?)?;
            generated.push(type_name.to_string());
        }
    }

    let index_path = output_dir.join("index.json");
    fs::write(&index_path, serde_json::to_string_pretty(&generated)?)?;

    println!(
        "schema-gen: wrote {} schemas to {}",
        generated.len(),
        output_dir.display()
    );

    Ok(())
}
