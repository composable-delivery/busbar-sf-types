//! A copy of the committed `busbar-sf-types` in a temporary directory, records generated into
//! it, and `cargo` run on it.
//!
//! The copy's manifest is the committed one with the workspace's inherited keys written out,
//! its binaries, examples, tests and development dependencies removed, and
//! `static_assertions` added for the checks a consumer module states. The workspace's
//! `Cargo.lock` is copied, so every build is `--offline`. Every build shares one target
//! directory under `CARGO_TARGET_TMPDIR`.

use crate::declarations::generation::generated_crate::copy;
use sf_typegen::sobjects::{
    DescribeSObject, GeneratedObject, SObjectApi, SObjectGeneration, SObjectOutput, SObjectTarget,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use toml_edit::{DocumentMut, Item, Table};

use super::describes::write_describe_dir;

/// The workspace root.
pub(crate) fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace root")
        .to_path_buf()
}

/// The committed manifest of `busbar-sf-types`, made buildable outside the workspace.
pub(crate) fn standalone_manifest() -> String {
    let root: DocumentMut = fs::read_to_string(workspace().join("Cargo.toml"))
        .expect("the workspace manifest")
        .parse()
        .expect("a valid manifest");
    let mut manifest: DocumentMut =
        fs::read_to_string(workspace().join("crates/sf-types/Cargo.toml"))
            .expect("the committed manifest")
            .parse()
            .expect("a valid manifest");
    let package = manifest["package"].as_table_mut().expect("[package]");
    let keys: Vec<String> = package.iter().map(|(k, _)| k.to_owned()).collect();
    for key in keys {
        let inherited = package[key.as_str()]
            .as_table_like()
            .and_then(|t| t.get("workspace"))
            .and_then(Item::as_bool)
            == Some(true);
        if inherited {
            package[key.as_str()] = root["workspace"]["package"][key.as_str()].clone();
        }
    }
    let dependencies = manifest["dependencies"]
        .as_table_like_mut()
        .expect("[dependencies]");
    let names: Vec<String> = dependencies.iter().map(|(k, _)| k.to_owned()).collect();
    for name in names {
        let Some(spec) = dependencies.get_mut(&name) else {
            continue;
        };
        let inherited = spec
            .as_table_like()
            .and_then(|t| t.get("workspace"))
            .and_then(Item::as_bool)
            == Some(true);
        if !inherited {
            continue;
        }
        let mut resolved = Table::new();
        match &root["workspace"]["dependencies"][name.as_str()] {
            Item::Value(toml_edit::Value::String(version)) => {
                resolved.insert("version", toml_edit::value(version.value().clone()));
            }
            other => {
                if let Some(table) = other.as_table_like() {
                    for (k, v) in table.iter() {
                        resolved.insert(k, v.clone());
                    }
                }
            }
        }
        if let Some(local) = spec.as_table_like() {
            for (k, v) in local.iter().filter(|(k, _)| *k != "workspace") {
                resolved.insert(k, v.clone());
            }
        }
        *spec = Item::Value(toml_edit::Value::InlineTable(resolved.into_inline_table()));
    }
    dependencies.insert("static_assertions", toml_edit::value("1.1.0"));
    for target in [
        "bin",
        "example",
        "test",
        "bench",
        "dev-dependencies",
        "lints",
    ] {
        manifest.remove(target);
    }
    manifest.insert("workspace", Item::Table(Table::new()));
    manifest.to_string()
}

/// A copy of `busbar-sf-types` with records generated into it.
pub(crate) struct RecordCrate {
    /// The crate's directory, held so that it is removed on drop.
    _dir: tempfile::TempDir,
    /// Its `src`.
    pub src: PathBuf,
    /// Its `Cargo.toml`.
    pub manifest: PathBuf,
    /// What the generation wrote.
    pub written: Vec<GeneratedObject>,
}

impl RecordCrate {
    /// Copies the committed crate, writes `objects` as a describe directory, and generates
    /// their records for `busbar-sf-types`.
    pub(crate) fn generate(objects: &[(SObjectApi, &DescribeSObject)]) -> Self {
        let dir = tempfile::tempdir().expect("a temporary crate");
        let src = dir.path().join("src");
        let manifest = dir.path().join("Cargo.toml");
        copy(&workspace().join("crates/sf-types/src"), &src);
        let readme = workspace().join("crates/sf-types/README.md");
        if readme.is_file() {
            copy(&readme, &dir.path().join("README.md"));
        }
        fs::write(&manifest, standalone_manifest()).expect("the manifest");
        copy(
            &workspace().join("Cargo.lock"),
            &dir.path().join("Cargo.lock"),
        );
        let describe_dir = dir.path().join("describe");
        write_describe_dir(&describe_dir, objects);
        let names: Vec<(SObjectApi, sf_typegen::sobjects::SObjectName)> = objects
            .iter()
            .map(|(api, describe)| (*api, describe.name.parse().expect("an sObject API name")))
            .collect();
        let generation =
            SObjectGeneration::read(&describe_dir, names, SObjectTarget::BusbarSfTypes)
                .unwrap_or_else(|e| panic!("reading the describes: {e}"));
        let written = generation
            .write(&SObjectOutput {
                module_dir: src.join("sobjects"),
                manifest: Some(manifest.clone()),
            })
            .unwrap_or_else(|e| panic!("writing the records: {e}"));
        Self {
            _dir: dir,
            src,
            manifest,
            written,
        }
    }

    /// The generated module file of `object`, from its reported module path.
    pub(crate) fn module_file(&self, object: &GeneratedObject) -> PathBuf {
        let relative = object.module.replace("::", "/");
        let file = self.src.join(format!("{relative}.rs"));
        if file.is_file() {
            file
        } else {
            self.src.join(relative).join("mod.rs")
        }
    }

    /// The object written for `api_name`.
    pub(crate) fn object(&self, api_name: &str) -> &GeneratedObject {
        self.written
            .iter()
            .find(|o| o.api_name == api_name)
            .unwrap_or_else(|| panic!("{api_name} was not written: {:?}", self.written))
    }

    /// Appends `text` to `lib.rs`.
    pub(crate) fn append_to_lib(&self, text: &str) {
        let lib = self.src.join("lib.rs");
        let mut lib_text = fs::read_to_string(&lib).expect("lib.rs");
        lib_text.push('\n');
        lib_text.push_str(text);
        fs::write(&lib, lib_text).expect("extending lib.rs");
    }

    /// Runs `cargo <command> --offline --no-default-features --features <features>` on the
    /// crate and panics with its errors when it fails.
    pub(crate) fn cargo(&self, command: &[&str], features: &[&str]) {
        let output = self.cargo_output(command, features);
        assert!(
            output.status.success(),
            "cargo {command:?} --features {features:?} failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Runs `cargo <command>` as [`cargo`](Self::cargo) does and returns its output, for a
    /// build that is meant to fail.
    pub(crate) fn cargo_output(&self, command: &[&str], features: &[&str]) -> std::process::Output {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sobject-records");
        let mut cargo = Command::new(env!("CARGO"));
        cargo
            .args(command)
            .args(["--offline", "--quiet", "--no-default-features"])
            .arg("--manifest-path")
            .arg(&self.manifest)
            .env("CARGO_TARGET_DIR", &target)
            // The caller reads the diagnostics as text, so they carry no colour codes.
            .env("CARGO_TERM_COLOR", "never")
            .env_remove("RUSTFLAGS");
        if !features.is_empty() {
            cargo.args(["--features", &features.join(",")]);
        }
        cargo.output().expect("running cargo")
    }

    /// Checks the crate with each generated feature alone, with none, and with all of them
    /// and `schemars`.
    pub(crate) fn check_each_feature_alone(&self) {
        self.cargo(&["check"], &[]);
        let features: Vec<&str> = self.written.iter().map(|o| o.feature.as_str()).collect();
        for feature in &features {
            self.cargo(&["check"], &[feature]);
        }
        let mut all = features.clone();
        all.push("schemars");
        self.cargo(&["check"], &all);
    }
}

/// The module that declares `object`'s struct and `WithoutSecrets` twin: the declared type's
/// module for an object of `ListedSObject::declared_type`, else the record module.
pub(crate) fn struct_module(object: &GeneratedObject) -> String {
    sf_typegen::categories::SOBJECTS
        .iter()
        .find(|l| l.api == object.api && l.api_name == object.api_name)
        .and_then(|l| l.declared_type)
        .and_then(|(path, _)| path.rsplit_once("::").map(|(module, _)| module.to_owned()))
        .unwrap_or_else(|| object.module.clone())
}

/// A consumer module, for `lib.rs`, that states the secret rule of `object` by type and
/// checks a secret value never reaches `Debug` or the `WithoutSecrets` value; with `has_new`
/// (the describe says the object is createable), also the rule of `New<Object>`.
pub(crate) fn secret_rule_module(object: &GeneratedObject, has_new: bool) -> String {
    let name = &object.api_name;
    let module = &object.module;
    let declared = struct_module(object);
    let leaf = module.rsplit("::").next().unwrap_or(module);
    let new_rule = if has_new {
        new_rule(name, module)
    } else {
        String::new()
    };
    format!(
        r#"
#[cfg(test)]
mod secret_rule_{leaf} {{
    use crate::{module}::{name};
    use crate::{declared}::{name}WithoutSecrets;
    use crate::sobjects::{{Record, RecordField}};

    static_assertions::assert_not_impl_any!({name}: serde::Serialize);
    #[cfg(feature = "schemars")]
    static_assertions::assert_not_impl_any!({name}: schemars::JsonSchema);
    static_assertions::assert_impl_all!({name}: serde::de::DeserializeOwned, std::fmt::Debug);
    static_assertions::assert_impl_all!(
        {name}WithoutSecrets: serde::Serialize, serde::de::DeserializeOwned, std::fmt::Debug, Clone
    );
    #[cfg(feature = "schemars")]
    static_assertions::assert_impl_all!({name}WithoutSecrets: schemars::JsonSchema);

    #[test]
    fn a_secret_reaches_neither_debug_nor_the_value_without_secrets() {{
        let secrets: Vec<&str> = <{name} as Record>::FIELDS
            .iter()
            .filter(|field| field.descriptor().secret)
            .map(|field| field.api_name())
            .collect();
        assert!(!secrets.is_empty());
        let mut reply = serde_json::Map::new();
        for secret in &secrets {{
            reply.insert((*secret).to_owned(), "SYNTHETIC-SECRET-VALUE".into());
        }}
        let record: {name} = serde_json::from_value(reply.clone().into()).expect("reads");
        assert!(!format!("{{record:?}}").contains("SYNTHETIC-SECRET-VALUE"));
        let without: {name}WithoutSecrets = serde_json::from_value(reply.into()).expect("reads");
        let written = serde_json::to_value(&without).expect("writes");
        assert!(!written.to_string().contains("SYNTHETIC-SECRET-VALUE"));
        assert!(<{name}WithoutSecrets as Record>::FIELDS
            .iter()
            .all(|field| !field.descriptor().secret));
        assert!(std::ptr::eq(
            <{name}WithoutSecrets as Record>::DESCRIPTOR,
            <{name} as Record>::DESCRIPTOR
        ));
        assert_eq!(
            <{name}WithoutSecrets as Record>::FIELDS.len() + secrets.len(),
            <{name} as Record>::FIELDS.len()
        );
    }}
{new_rule}}}
"#
    )
}

/// The part of [`secret_rule_module`] for `New<Object>`.
fn new_rule(name: &str, module: &str) -> String {
    format!(
        r#"
    use crate::{module}::New{name};

    static_assertions::assert_impl_all!(
        New{name}: serde::Serialize, serde::de::DeserializeOwned, std::fmt::Debug
    );
    #[cfg(feature = "schemars")]
    static_assertions::assert_impl_all!(New{name}: schemars::JsonSchema);

    #[test]
    fn a_createable_secret_is_supplied_at_send_and_never_held_by_the_new_type() {{
        use crate::sobjects::NewRecord;
        let supplied: Vec<&str> = <New{name} as NewRecord>::SUPPLIED_AT_SEND
            .iter()
            .map(|field| field.api_name())
            .collect();
        let expected: Vec<&str> = <{name} as Record>::FIELDS
            .iter()
            .filter(|field| field.descriptor().supplied_at_send)
            .map(|field| field.api_name())
            .collect();
        assert_eq!(supplied, expected);
        for field in <{name} as Record>::FIELDS {{
            let facts = field.descriptor();
            assert_eq!(facts.supplied_at_send, facts.secret && facts.createable, "{{}}", facts.api_name);
        }}
        // A value under a supplied field's name is not read into the `New…` type.
        let mut body = serde_json::Map::new();
        for name in &supplied {{
            body.insert((*name).to_owned(), "SYNTHETIC-SECRET-VALUE".into());
        }}
        if let Ok(new) = serde_json::from_value::<New{name}>(body.into()) {{
            let written = serde_json::to_string(&new).expect("writes");
            assert!(!written.contains("SYNTHETIC-SECRET-VALUE"));
            assert!(!format!("{{new:?}}").contains("SYNTHETIC-SECRET-VALUE"));
        }}
    }}
"#
    )
}

/// Every file under `dir`, relative to it, with its bytes, in path order.
pub(crate) fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).unwrap_or_else(|e| panic!("reading {next:?}: {e}")) {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = fs::read(&path).expect("a file");
                files.push((
                    path.strip_prefix(dir).expect("under dir").to_path_buf(),
                    bytes,
                ));
            }
        }
    }
    files.sort();
    files
}
