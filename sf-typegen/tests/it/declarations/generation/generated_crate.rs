//! The generated crate compiles with each of its features alone.
//!
//! The fixture `buildable_crate` is a tiny crate: a manifest whose dependencies are those of
//! `busbar-sf-types`, and declarations with a cross-module cycle (`apex` and `flows`), a
//! cross-module base, a `Date`, an inline object and an enum. The test copies the hand-written
//! modules of `busbar-sf-types` beside the generated ones, copies the workspace's
//! `Cargo.lock` so every dependency resolves to a version already downloaded, and runs
//! `cargo check --offline --no-default-features --features <f>` for every feature the
//! generation lists, sharing one target directory.

use crate::generated::{fixture, named, package, sources};
use sf_typegen::declarations::{
    DeclarationSource, DeclarationSources, Generation, OutputCrate, CRATE_DOC, HAND_WRITTEN_MODULES,
};
use sf_typegen::schema_additions::Omissions;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The file `<name>.rs` or the directory `<name>/` of each name of [`HAND_WRITTEN_MODULES`]
/// under `src`, relative to it: the hand-written modules of `busbar-sf-types`.
pub(crate) fn hand_written_paths(src: &Path) -> Vec<PathBuf> {
    HAND_WRITTEN_MODULES
        .iter()
        .map(|name| {
            let file = PathBuf::from(format!("{name}.rs"));
            let dir = PathBuf::from(name);
            match (src.join(&file).is_file(), src.join(&dir).is_dir()) {
                (true, false) => file,
                (false, true) => dir,
                (both, _) => panic!(
                    "{name}: a hand-written module is one of {file:?} and {dir:?} under {src:?} \
                     (both: {both})"
                ),
            }
        })
        .collect()
}

/// Copies the file or directory `from` to `to`.
pub(crate) fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap_or_else(|e| panic!("creating {to:?}: {e}"));
        for entry in fs::read_dir(from).unwrap_or_else(|e| panic!("reading {from:?}: {e}")) {
            let entry = entry.expect("a directory entry");
            copy(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("creating {parent:?}: {e}"));
        }
        fs::copy(from, to).unwrap_or_else(|e| panic!("copying {from:?} to {to:?}: {e}"));
    }
}

/// The types the consumer names at the crate root and at their module paths.
const CONSUMED: &[&str] = &["CustomObjectUser", "ApexStatus"];

/// Adds `src/consumer.rs`, a module of `lib.rs`, that names each type of [`CONSUMED`] both by
/// its crate-root path and by its module path, each under the type's feature: with every
/// feature alone, the root path then compiles wherever the module path does.
fn write_consumer(src: &Path, generation: &Generation) {
    let mut text = String::from("//! Names generated types by their crate-root paths.\n");
    for name in CONSUMED {
        let t = named(generation, name);
        text.push_str(&format!(
            "#[cfg(feature = \"{feature}\")]\npub type Root{rust} = crate::{rust};\n\
             #[cfg(feature = \"{feature}\")]\npub type Module{rust} = crate::{module}::{rust};\n\
             #[cfg(feature = \"{feature}\")]\npub fn same_{snake}(value: Root{rust}) -> Module{rust} {{ value }}\n",
            feature = t.feature,
            rust = t.rust_name,
            module = t.module,
            snake = t.rust_name.to_lowercase(),
        ));
    }
    fs::write(src.join("consumer.rs"), text).expect("writing the consumer");
    let lib = src.join("lib.rs");
    let mut lib_text = fs::read_to_string(&lib).expect("the generated lib.rs");
    lib_text.push_str("\npub mod consumer;\n");
    fs::write(&lib, lib_text).expect("extending lib.rs");
}

/// A crate generated into a temporary directory from a fixture's declarations, with the
/// manifest of `buildable_crate`, the workspace's `Cargo.lock` and the hand-written modules.
pub(super) struct FixtureCrate {
    /// The crate's directory, removed on drop.
    pub dir: tempfile::TempDir,
    /// Its `src` directory.
    pub src: std::path::PathBuf,
    /// Its `Cargo.toml`.
    pub manifest: std::path::PathBuf,
    /// What the generator reported.
    pub generation: Generation,
}

/// Generates a crate from the declarations under `fixture(declarations)`.
pub(super) fn fixture_crate(declarations: &str) -> FixtureCrate {
    fixture_crate_with(declarations, |sources| sources)
}

/// Generates a crate from the declarations under `fixture(declarations)` and `omissions`.
pub(super) fn fixture_crate_with_omissions(
    declarations: &str,
    omissions: Omissions,
) -> FixtureCrate {
    fixture_crate_with(declarations, |sources| sources.with_omissions(omissions))
}

/// Runs `cargo check` on `krate` with `feature` alone, and panics with cargo's output when it
/// fails.
pub(super) fn cargo_check(krate: &FixtureCrate, feature: &str) {
    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "--quiet", "--no-default-features"])
        .args(["--features", feature])
        .arg("--manifest-path")
        .arg(&krate.manifest)
        .env("CARGO_TARGET_DIR", krate.dir.path().join("target"))
        .env_remove("RUSTFLAGS")
        .output()
        .expect("running cargo");
    assert!(
        output.status.success(),
        "cargo check --features {feature} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn fixture_crate_with(
    declarations: &str,
    configure: impl FnOnce(DeclarationSources) -> DeclarationSources,
) -> FixtureCrate {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace root");
    let dir = tempfile::tempdir().expect("a temporary crate");
    let src = dir.path().join("src");
    let manifest = dir.path().join("Cargo.toml");
    copy(&fixture("buildable_crate").join("Cargo.toml"), &manifest);
    copy(
        &workspace.join("Cargo.lock"),
        &dir.path().join("Cargo.lock"),
    );
    let hand_written = workspace.join("crates/sf-types/src");
    for module in hand_written_paths(&hand_written) {
        copy(&hand_written.join(&module), &src.join(&module));
    }
    // The generated `lib.rs` includes the hand-written crate documentation.
    copy(&hand_written.join(CRATE_DOC), &src.join(CRATE_DOC));
    let generation = configure(sources([DeclarationSource::all_under_root(
        package("fixture"),
        fixture(declarations),
    )]))
    .generate(&OutputCrate::new(&src).with_manifest(&manifest))
    .unwrap_or_else(|e| panic!("generating failed: {e}"));
    FixtureCrate {
        dir,
        src,
        manifest,
        generation,
    }
}

#[test]
fn generated_crate_checks_with_each_feature_alone() {
    let FixtureCrate {
        dir,
        src,
        manifest,
        generation,
    } = fixture_crate("buildable_crate/declarations");
    assert!(
        generation.features.contains_key("apex+flows"),
        "{:?}",
        generation.features
    );
    write_consumer(&src, &generation);
    let target = dir.path().join("target");
    for feature in generation.features.keys() {
        let output = Command::new(env!("CARGO"))
            .args(["check", "--offline", "--quiet", "--no-default-features"])
            .args(["--features", feature])
            .arg("--manifest-path")
            .arg(&manifest)
            .env("CARGO_TARGET_DIR", &target)
            .env_remove("RUSTFLAGS")
            .output()
            .expect("running cargo");
        assert!(
            output.status.success(),
            "cargo check --features {feature} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
