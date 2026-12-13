//! [`generate_records`]: the `build.rs` entry for records of one's own org's objects.

use std::path::{Path, PathBuf};

use super::generation::api_folder;
use super::{
    SObjectApi, SObjectGeneration, SObjectGenerationError, SObjectName, SObjectOutput,
    SObjectTarget,
};

/// Generates records of `objects` from the committed describes in `describe_dir` into one
/// file, `$OUT_DIR/sobjects.rs`, for a `build.rs`, and returns its path.
///
/// The records are generated for [`SObjectTarget::DependentCrate`](super::SObjectTarget):
/// they name `::busbar_sf_types::` items, and the org's custom fields are kept. Each object is
/// an inline module of the file, so the crate includes them all at once. The function prints
/// `cargo::rerun-if-changed` for `describe_dir` and every describe file it reads.
///
/// # Examples
///
/// ```no_run
/// // build.rs
/// use sf_typegen::sobjects::{generate_records, SObjectApi, SObjectName};
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     generate_records(
///         "describe".as_ref(),
///         &[
///             (SObjectApi::Rest, SObjectName::from_static("Account")),
///             (SObjectApi::Rest, SObjectName::from_static("Contact")),
///         ],
///     )?;
///     Ok(())
/// }
/// ```
///
/// and in the crate:
///
/// ```text
/// pub mod sobjects {
///     include!(concat!(env!("OUT_DIR"), "/sobjects.rs"));
/// }
/// ```
///
/// # Errors
///
/// Returns the [`SObjectGenerationError`] of [`SObjectGeneration::read`](super::SObjectGeneration::read)
/// or of the write, and [`SObjectGenerationError::Io`] when `OUT_DIR` is not set.
pub fn generate_records(
    describe_dir: &Path,
    objects: &[(SObjectApi, SObjectName)],
) -> Result<PathBuf, SObjectGenerationError> {
    let Some(out_dir) = std::env::var_os("OUT_DIR").map(PathBuf::from) else {
        return Err(SObjectGenerationError::Io {
            path: PathBuf::from("$OUT_DIR"),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "OUT_DIR is not set"),
        });
    };
    println!("cargo::rerun-if-changed={}", describe_dir.display());
    println!(
        "cargo::rerun-if-changed={}",
        describe_dir.join("api-version.txt").display()
    );
    for (api, name) in objects {
        println!(
            "cargo::rerun-if-changed={}",
            describe_dir
                .join(api_folder(*api))
                .join(format!("{}.json", name.as_str()))
                .display()
        );
    }
    let generation = SObjectGeneration::read(
        describe_dir,
        objects.iter().cloned(),
        SObjectTarget::DependentCrate,
    )?;
    let module_dir = out_dir.join("sobjects-records");
    let written = generation.write(&SObjectOutput {
        module_dir: module_dir.clone(),
        manifest: None,
    })?;
    let mut text = String::new();
    for object in &written {
        let leaf = object.module.rsplit("::").next().unwrap_or(&object.module);
        let path = module_dir.join(format!("{leaf}.rs"));
        let module = std::fs::read_to_string(&path)
            .map_err(|source| SObjectGenerationError::Io { path, source })?;
        text.push_str(&format!("pub mod {leaf} {{\n{module}}}\n\n"));
    }
    let path = out_dir.join("sobjects.rs");
    std::fs::write(&path, text).map_err(|source| SObjectGenerationError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}
