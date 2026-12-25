//! Generates the `busbar-sf-types` sources from the TypeScript declarations of
//! `@salesforce/types` and `@salesforce/packaging`.
//!
//! ```text
//! cargo run -p sf-typegen --bin generate_from_typescript -- [options]
//!
//!   --input-file <file>      metadata.d.ts or metadata.ts of @salesforce/types
//!                            (default node_modules/@salesforce/types/lib/metadata.d.ts)
//!   --types-manifest <file>  the package.json of @salesforce/types, read for its version
//!                            (default node_modules/@salesforce/types/package.json)
//!   --packaging-root <dir>   the @salesforce/packaging package, whose package.json is read
//!                            for its version (default node_modules/@salesforce/packaging)
//!   --repository-root <dir>  the root of the repository, which holds its `.git` (default `.`)
//!   --declarations <dir>     the repository's own declarations (default sf-typegen/declarations)
//!   --overlays <file>        documentation overlays (default sf-typegen/overlays.toml)
//!   --documentation-pages <file>  the documentation page of each metadata type (default sf-typegen/schema/documentation-pages.json)
//!   --registry <dir>         the source-deploy-retrieve registry, whose child types make
//!                            document types and state which lists are sets identified by a
//!                            key; every `*.json` file of its `presets` directory, in the order
//!                            of the file names, states sets too (default
//!                            sf-typegen/registry/source-deploy-retrieve)
//!   --additions <file>       the types, elements and enumeration values that the declarations
//!                            lack, merged into them (default sf-typegen/schema/wsdl-additions.json;
//!                            used when the file exists)
//!   --omissions <file>       the hand-maintained types, elements and enumeration values that
//!                            no source declares, merged after the additions (default
//!                            sf-typegen/schema/omissions.toml; used when the file exists)
//!   --text-kinds <file>      the string fields a reference page states are the name of an
//!                            object, the path of a field or a formula (default
//!                            sf-typegen/schema/text-kinds.toml; used when the file exists)
//!   --api-versions <file>    the API versions each type, field and enum value is declared in,
//!                            which the descriptors state (default
//!                            sf-typegen/schema/api-versions.json; used when the file exists)
//!   --api-version-evidence <file>  what retrieves hold at a version although the history
//!                            shows it absent there (default
//!                            sf-typegen/schema/api-version-evidence.toml; used when the file
//!                            exists)
//!   --requirements <file>    the scratch org features each metadata type needs, which place a
//!                            component in a category before any name pattern (default
//!                            sf-typegen/schema/type-requirements.json; used when the file
//!                            exists)
//!   --requirement-categories <file>
//!                            the features that place no component in a category, each with a
//!                            reason (default sf-typegen/schema/requirement-categories.toml;
//!                            used when the file exists)
//!   --baseline <file>        the types and settings that an org with no added feature
//!                            supports; a component it lists is never assigned by requirement
//!                            (default sf-typegen/schema/baseline-types.json; used when the
//!                            file exists, and without it no component is assigned by
//!                            requirement)
//!   --output-dir <dir>       generated sources (default crates/sf-types/src)
//!   --manifest <file>        the manifest whose [features] table is rewritten
//!                            (default crates/sf-types/Cargo.toml)
//!   --graph <file>           the type graph as JSON, with a .dot beside it (default assets/type-graph.json)
//!   --report <file>          every field left serde_json::Value, as JSON
//!   --modular                accepted for older scripts: the modules are the only output
//! ```
//!
//! `--declarations`, `--overlays`, `--documentation-pages`, `--registry`, `--additions`,
//! `--omissions`, `--text-kinds`, `--api-versions` and `--api-version-evidence` each name an
//! input the generation can do without. An input that is given names a file or a directory
//! that exists, or the command fails. One that is left to its default is read when the default
//! exists; when it does not, the generation has no such input and the command says so on
//! standard error. The evidence corrects the history, so it is read and has no effect when
//! there is no history.
//!
//! The generated declaration table names `--declarations`, `--additions`, `--omissions` and
//! `--text-kinds` by their paths in the repository: each with its symbolic links resolved,
//! relative to `--repository-root` resolved likewise. The command fails when one of the four
//! is read and the root has no `.git`, or the input is not under the root.
//! `@salesforce/types` and `@salesforce/packaging` are named with the versions of
//! `--types-manifest` and of the `package.json` of `--packaging-root`, and each of the two
//! files is in the directory, or above the directory, that the package's declarations are
//! read from.
//!
//! Beside the sources it writes `missing_categories.json` (types no category matches) and
//! `missing_overlays.json` (structs without an overlay) in the working directory, which
//! `scripts/generate.sh` collects for CI. Every Rust file is formatted with
//! `rustfmt --edition 2021` before it is compared with the file on disk, so a run whose result
//! is already on disk writes nothing and reports `0 files written`.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sf_typegen::api_versions::{ApiVersionEvidence, ApiVersionHistory};
use sf_typegen::categorizer::Categorizer;
use sf_typegen::declarations::{
    DeclarationSource, DeclarationSources, FieldTarget, FormatterError, Generation, OutputCrate,
    PackageName, RepositoryPath, TextKindsFile, TypeKind, BASELINE_FILE, REQUIREMENTS_FILE,
    REQUIREMENT_CATEGORIES_FILE,
};
use sf_typegen::documentation_pages::DocumentationPages;
use sf_typegen::graph::{RelationshipType, TypeGraph};
use sf_typegen::registry::{read_registry, read_registry_presets};
use sf_typegen::schema_additions::{Omissions, SchemaAdditions};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Whether an input is a file or a directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputForm {
    File,
    Directory,
}

/// The path of an input the generation can do without, and who chose it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum OptionalInput {
    /// The option's default, which is read when it exists.
    Default(PathBuf),
    /// The path given on the command line, which exists or the command fails.
    Stated(PathBuf),
}

impl OptionalInput {
    /// The path, whoever chose it.
    fn path(&self) -> &Path {
        match self {
            Self::Default(path) | Self::Stated(path) => path,
        }
    }

    /// The path to read as the input of `option`, or `None` for a default that does not
    /// exist, which is said on standard error.
    ///
    /// # Errors
    ///
    /// Fails for a stated path that does not exist, for a path that exists and is not of
    /// `form`, and for a path whose existence cannot be told.
    fn present(&self, option: &str, form: InputForm) -> Result<Option<&Path>> {
        let path = self.path();
        let exists = path
            .try_exists()
            .with_context(|| format!("{option}: looking for {}", path.display()))?;
        if !exists {
            return match self {
                Self::Default(_) => {
                    eprintln!(
                        "{option}: the default {} does not exist, so the generation has no such input",
                        path.display()
                    );
                    Ok(None)
                }
                Self::Stated(_) => bail!("{option}: {} does not exist", path.display()),
            };
        }
        match form {
            InputForm::File if !path.is_file() => {
                bail!("{option}: {} is not a file", path.display())
            }
            InputForm::Directory if !path.is_dir() => {
                bail!("{option}: {} is not a directory", path.display())
            }
            InputForm::File | InputForm::Directory => Ok(Some(path)),
        }
    }
}

/// The repository that the generated declaration table names its inputs in.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Repository {
    /// The directory given as the root.
    root: PathBuf,
}

impl Repository {
    /// The path in the repository of `path`, the input of `option` that was read: `path`
    /// with its symbolic links resolved, relative to the root resolved likewise.
    ///
    /// # Errors
    ///
    /// Fails when the root or `path` cannot be resolved, the root has no `.git`, or `path` is
    /// not under the root.
    fn path_of(&self, option: &str, path: &Path) -> Result<RepositoryPath> {
        let root = self.root.canonicalize().with_context(|| {
            format!(
                "--repository-root: resolving {} to name the input of {option}",
                self.root.display()
            )
        })?;
        let marker = root.join(".git");
        let marked = marker
            .try_exists()
            .with_context(|| format!("--repository-root: looking for {}", marker.display()))?;
        if !marked {
            bail!(
                "--repository-root: {} has no `.git`, so it is not the root of the repository that the declaration table names the input of {option} in",
                root.display()
            );
        }
        let resolved = path
            .canonicalize()
            .with_context(|| format!("{option}: resolving {}", path.display()))?;
        let Ok(relative) = resolved.strip_prefix(&root) else {
            bail!(
                "{option}: {} is not under the root {} of the repository, and the declaration table names the input by its path there",
                resolved.display(),
                root.display()
            );
        };
        RepositoryPath::new(relative).with_context(|| {
            format!("{option}: the declaration table names the input by its path in the repository")
        })
    }
}

/// The command line, with each option's default.
struct Options {
    input_file: PathBuf,
    types_manifest: PathBuf,
    packaging_root: PathBuf,
    repository_root: PathBuf,
    declarations: OptionalInput,
    overlays: OptionalInput,
    documentation_pages: OptionalInput,
    registry: OptionalInput,
    additions: OptionalInput,
    omissions: OptionalInput,
    text_kinds: OptionalInput,
    api_versions: OptionalInput,
    api_version_evidence: OptionalInput,
    requirements: PathBuf,
    requirement_categories: PathBuf,
    baseline: PathBuf,
    output_dir: PathBuf,
    manifest: PathBuf,
    graph: PathBuf,
    report: Option<PathBuf>,
}

impl Options {
    fn parse() -> Result<Self> {
        let default = |path: &str| OptionalInput::Default(PathBuf::from(path));
        let mut options = Self {
            input_file: PathBuf::from("node_modules/@salesforce/types/lib/metadata.d.ts"),
            types_manifest: PathBuf::from("node_modules/@salesforce/types/package.json"),
            packaging_root: PathBuf::from("node_modules/@salesforce/packaging"),
            repository_root: PathBuf::from("."),
            declarations: default("sf-typegen/declarations"),
            overlays: default("sf-typegen/overlays.toml"),
            documentation_pages: default("sf-typegen/schema/documentation-pages.json"),
            registry: default("sf-typegen/registry/source-deploy-retrieve"),
            additions: default("sf-typegen/schema/wsdl-additions.json"),
            omissions: default("sf-typegen/schema/omissions.toml"),
            text_kinds: default("sf-typegen/schema/text-kinds.toml"),
            api_versions: default("sf-typegen/schema/api-versions.json"),
            api_version_evidence: default("sf-typegen/schema/api-version-evidence.toml"),
            requirements: PathBuf::from(REQUIREMENTS_FILE),
            requirement_categories: PathBuf::from(REQUIREMENT_CATEGORIES_FILE),
            baseline: PathBuf::from(BASELINE_FILE),
            output_dir: PathBuf::from("crates/sf-types/src"),
            manifest: PathBuf::from("crates/sf-types/Cargo.toml"),
            graph: PathBuf::from("assets/type-graph.json"),
            report: None,
        };
        let mut args = std::env::args().skip(1);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--modular" => continue,
                "--monolithic" | "--all" => {
                    bail!("{flag}: the monolithic file is no longer generated; the modules are the only output")
                }
                _ => {}
            }
            let value = args
                .next()
                .map(PathBuf::from)
                .with_context(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--input-file" => options.input_file = value,
                "--types-manifest" => options.types_manifest = value,
                "--packaging-root" => options.packaging_root = value,
                "--repository-root" => options.repository_root = value,
                "--declarations" => options.declarations = OptionalInput::Stated(value),
                "--overlays" => options.overlays = OptionalInput::Stated(value),
                "--documentation-pages" => {
                    options.documentation_pages = OptionalInput::Stated(value);
                }
                "--registry" => options.registry = OptionalInput::Stated(value),
                "--additions" => options.additions = OptionalInput::Stated(value),
                "--omissions" => options.omissions = OptionalInput::Stated(value),
                "--text-kinds" => options.text_kinds = OptionalInput::Stated(value),
                "--api-versions" => options.api_versions = OptionalInput::Stated(value),
                "--api-version-evidence" => {
                    options.api_version_evidence = OptionalInput::Stated(value);
                }
                "--requirements" => options.requirements = value,
                "--requirement-categories" => options.requirement_categories = value,
                "--baseline" => options.baseline = value,
                "--output-dir" => options.output_dir = value,
                "--manifest" => options.manifest = value,
                "--graph" => options.graph = value,
                "--report" => options.report = Some(value),
                other => bail!("unknown option {other}"),
            }
        }
        Ok(options)
    }
}

fn main() -> Result<()> {
    let options = Options::parse()?;
    let input_file = options.input_file.clone();
    let types_root = input_file.parent().unwrap_or(Path::new("."));
    let types_file = PathBuf::from(
        input_file
            .file_name()
            .context("--input-file names a file")?,
    );
    let mut sources = vec![
        DeclarationSource::listed(
            PackageName::new("@salesforce/types")?,
            types_root,
            [types_file.clone()],
        )
        .with_export("metadata", types_file)
        .with_manifest(&options.types_manifest),
        DeclarationSource::all_under_root(
            PackageName::new("@salesforce/packaging")?,
            options.packaging_root.join("lib/interfaces"),
        )
        .with_manifest(options.packaging_root.join("package.json")),
    ];
    let repository = Repository {
        root: options.repository_root.clone(),
    };
    let declarations = options
        .declarations
        .present("--declarations", InputForm::Directory)?;
    if let Some(declarations) = declarations {
        sources.push(DeclarationSource::declaration_directory(
            declarations,
            repository.path_of("--declarations", declarations)?,
        )?);
    }
    let mut sources = DeclarationSources::new(sources)?;
    if let Some(overlays) = options.overlays.present("--overlays", InputForm::File)? {
        sources = sources.with_overlays(overlays);
    }
    let pages = options
        .documentation_pages
        .present("--documentation-pages", InputForm::File)?;
    if let Some(pages) = pages {
        let text = read(pages)?;
        let pages = DocumentationPages::from_json(&text)
            .with_context(|| format!("parsing {}", pages.display()))?;
        sources = sources.with_documentation_pages(pages);
    }
    if let Some(registry) = options
        .registry
        .present("--registry", InputForm::Directory)?
    {
        sources = sources.with_registry(read_registry(registry)?.file);
        for preset in read_registry_presets(registry)? {
            sources = sources.with_registry_preset(preset);
        }
    }
    if let Some(file) = options.additions.present("--additions", InputForm::File)? {
        let additions = SchemaAdditions::from_json(&read(file)?)
            .with_context(|| format!("parsing {}", file.display()))?;
        sources = sources
            .with_additions(additions)
            .with_additions_path(repository.path_of("--additions", file)?);
    }
    if let Some(file) = options.omissions.present("--omissions", InputForm::File)? {
        let omissions = Omissions::from_toml(&read(file)?)
            .with_context(|| format!("parsing {}", file.display()))?;
        sources = sources
            .with_omissions(omissions)
            .with_omissions_path(repository.path_of("--omissions", file)?);
    }
    if let Some(file) = options
        .text_kinds
        .present("--text-kinds", InputForm::File)?
    {
        let kinds = TextKindsFile::from_toml(&read(file)?)
            .with_context(|| format!("parsing {}", file.display()))?;
        sources = sources
            .with_text_kinds(kinds)
            .with_text_kinds_path(repository.path_of("--text-kinds", file)?);
    }
    let evidence = options
        .api_version_evidence
        .present("--api-version-evidence", InputForm::File)?;
    if let Some(file) = options
        .api_versions
        .present("--api-versions", InputForm::File)?
    {
        let mut history = ApiVersionHistory::from_json(&read(file)?)
            .with_context(|| format!("parsing {}", file.display()))?;
        if let Some(file) = evidence {
            let evidence = ApiVersionEvidence::from_toml(&read(file)?)
                .with_context(|| format!("parsing {}", file.display()))?;
            history = history
                .with_evidence(&evidence)
                .with_context(|| format!("applying {}", file.display()))?;
        }
        sources = sources.with_api_versions(history);
    }
    sources = sources.with_requirement_files(
        &options.requirements,
        &options.requirement_categories,
        &options.baseline,
    )?;
    let sources = sources.with_checked_categories().with_checked_overlays();
    let output = OutputCrate::new(&options.output_dir).with_manifest(&options.manifest);
    let generation =
        sources.generate_formatted(&output, rustfmt(&existing_ancestor(&options.output_dir)))?;
    let dropped: BTreeSet<String> = generation
        .requirements
        .cycle_exclusions
        .iter()
        .map(|exclusion| exclusion.component.clone())
        .collect();
    let categorizer = sources.categorizer()?.without(&dropped);
    summarize(&generation);
    if let Some(path) = &options.report {
        write_text(path, &json(&serde_json::to_value(&generation.unresolved)?)?)?;
    }
    write_reports(&generation, options.overlays.path(), &categorizer)?;
    let graph = graph(&generation, &categorizer)?;
    write_text(&options.graph, &json(&serde_json::to_value(&graph)?)?)?;
    write_text(&options.graph.with_extension("dot"), &graph.to_dot())?;
    Ok(())
}

/// The text of the file `path`.
fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

/// Returns the formatter of Rust text: `rustfmt --edition 2021`, given the text on standard
/// input, whose standard output is the formatted text.
///
/// `rustfmt` runs in `directory` (the output directory, or its nearest existing ancestor), so
/// it finds the same `rustfmt.toml` that `rustfmt <file>` finds for a file there.
fn rustfmt(directory: &Path) -> impl Fn(&str) -> Result<String, FormatterError> {
    let directory = directory.to_path_buf();
    move |text| run_rustfmt(&directory, text).map_err(Into::into)
}

/// Formats `text` with `rustfmt --edition 2021` run in `directory`.
fn run_rustfmt(directory: &Path, text: &str) -> Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021"])
        .current_dir(directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running rustfmt")?;
    let mut stdin = child.stdin.take().context("rustfmt's standard input")?;
    // The text goes in from another thread, so a full pipe to rustfmt's output cannot block
    // both sides.
    let output = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(text.as_bytes()));
        let output = child.wait_with_output().context("waiting for rustfmt");
        let written = writer
            .join()
            .map_err(|_| anyhow::anyhow!("writing to rustfmt panicked"))?;
        // A refused text closes the pipe early; rustfmt's own error says why.
        output.and_then(|output| match written {
            Err(error) if output.status.success() => Err(error).context("writing to rustfmt"),
            _ => Ok(output),
        })
    })?;
    if !output.status.success() {
        bail!(
            "rustfmt failed: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    String::from_utf8(output.stdout).context("rustfmt's output")
}

/// The directory `rustfmt` runs in for the output at `path`: the nearest ancestor of `path`,
/// or `path` itself, that exists.
fn existing_ancestor(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    absolute
        .ancestors()
        .find(|ancestor| ancestor.is_dir())
        .unwrap_or(Path::new("."))
        .to_path_buf()
}

/// Prints what was generated and what stays untyped.
fn summarize(generation: &Generation) {
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for field in &generation.unresolved {
        *reasons.entry(format!("{:?}", field.reason)).or_default() += 1;
    }
    println!(
        "generated {} types in {} modules; {} files written",
        generation.types.len(),
        generation.modules.len(),
        generation.files_written.len()
    );
    println!(
        "{} fields stay serde_json::Value",
        generation.unresolved.len()
    );
    for (reason, count) in reasons {
        println!("  {reason}: {count}");
    }
    println!(
        "{} uncategorized components; {} Rust names shared by two or more types",
        generation.uncategorized_components.len(),
        generation.shared_rust_names.len()
    );
    for name in &generation.uncategorized_components {
        println!("  uncategorized: {name}");
    }
    println!(
        "{} document types; {} registry child types left out",
        generation.document_types.len(),
        generation.unparsed_children.len()
    );
    for document in &generation.document_types {
        println!(
            "  {} -> {} ({})",
            document.name, document.rust_type, document.parent
        );
    }
    for child in &generation.unparsed_children {
        println!(
            "  left out {} ({}): {:?}",
            child.name, child.parent, child.reason
        );
    }
    println!(
        "{} entries of the API version history name nothing generated and are not in the version table",
        generation.unlisted_api_versions.len()
    );
    for entry in &generation.unlisted_api_versions {
        println!("  not in the version table: {entry}");
    }
    println!(
        "{} names of the requirements and baseline files name no generated component or settings type and are not in the requirement table",
        generation.unlisted_requirements.len()
    );
    for name in &generation.unlisted_requirements {
        println!("  not in the requirement table: {name}");
    }
    println!(
        "{} entries of the schema additions and the omissions name nothing generated and are not in the declaration table",
        generation.unlisted_declarations.len()
    );
    for entry in &generation.unlisted_declarations {
        println!("  not in the declaration table: {entry}");
    }
    println!(
        "{} documentation pages name no generated type of the Metadata API; the documentation table holds them for a lookup by name",
        generation.documentation_pages_of_no_type.len()
    );
    for name in &generation.documentation_pages_of_no_type {
        println!("  the page of no generated type: {name}");
    }
    let requirements = &generation.requirements;
    if requirements.requirements_given && !requirements.baseline_given {
        println!("no baseline file was given: no component is assigned by requirement");
    }
    println!(
        "{} components are in a requirement category; the baseline returned {} to their name patterns",
        requirements.gated_components,
        requirements.baseline_listed.len()
    );
    println!(
        "{} assignments dropped because two Cargo features would depend on each other",
        requirements.cycle_exclusions.len()
    );
    for exclusion in &requirements.cycle_exclusions {
        println!(
            "  {}: {} and {}",
            exclusion.component, exclusion.feature, exclusion.other_feature
        );
    }
    println!(
        "{} requirement categories merged with a category of the same Cargo feature",
        requirements.merges.len()
    );
    for merge in &requirements.merges {
        println!(
            "  {} -> {} ({} types)",
            merge.scratch_feature, merge.category, merge.types
        );
    }
    println!(
        "{} stale generated files removed",
        generation.files_removed.len()
    );
    for file in &generation.files_removed {
        println!("  removed {}", file.display());
    }
    let merged: Vec<&String> = generation
        .features
        .keys()
        .filter(|name| name.contains('+'))
        .collect();
    println!("merged features: {merged:?}");
}

/// Writes `missing_categories.json` and `missing_overlays.json` in the working directory,
/// each a sorted JSON array of type names, when it has any.
fn write_reports(
    generation: &Generation,
    overlays: &Path,
    categorizer: &Categorizer,
) -> Result<()> {
    let overlaid: BTreeSet<String> = if overlays.is_file() {
        let document: toml_edit::DocumentMut = std::fs::read_to_string(overlays)?.parse()?;
        document.iter().map(|(name, _)| name.to_owned()).collect()
    } else {
        BTreeSet::new()
    };
    let named = generation
        .types
        .iter()
        .filter_map(|t| Some((t, t.salesforce_name.as_deref()?)));
    let missing_categories: BTreeSet<&str> = named
        .clone()
        .filter(|(_, name)| categorizer.find(name).is_none())
        .map(|(_, name)| name)
        .collect();
    let missing_overlays: BTreeSet<&str> = named
        .filter(|(t, name)| t.kind != TypeKind::Enum && !overlaid.contains(*name))
        .map(|(_, name)| name)
        .collect();
    for (path, names) in [
        ("missing_categories.json", missing_categories),
        ("missing_overlays.json", missing_overlays),
    ] {
        if !names.is_empty() {
            write_text(Path::new(path), &json(&serde_json::to_value(names)?)?)?;
        }
    }
    Ok(())
}

/// The reference relationships of `metadata_relationships.json`: owner, field, relationship.
#[derive(Debug, Deserialize, Default)]
struct ReferenceDataset {
    relationships: BTreeMap<String, BTreeMap<String, RelationshipSpec>>,
}

#[derive(Debug, Deserialize)]
struct RelationshipSpec {
    relationship: Option<RelationshipType>,
    targets: Vec<String>,
}

/// The type graph of the generation: containment and base edges from the descriptors,
/// reference edges from `sf-typegen/metadata_relationships.json`, each node's category.
fn graph(
    generation: &Generation,
    categorizer: &Categorizer,
) -> Result<sf_typegen::graph::GraphExport> {
    let name = |module: &str, rust_name: &str| {
        generation
            .types
            .iter()
            .find(|t| t.module == module && t.rust_name == rust_name)
            .map(|t| {
                t.salesforce_name
                    .clone()
                    .unwrap_or_else(|| t.rust_name.clone())
            })
    };
    let mut graph = TypeGraph::new();
    for t in &generation.types {
        graph.add_node(t.salesforce_name.as_deref().unwrap_or(&t.rust_name));
    }
    for t in &generation.types {
        let owner = t.salesforce_name.as_deref().unwrap_or(&t.rust_name);
        for base in &t.bases {
            if let Some(target) = name(&base.module, &base.rust_name) {
                graph.add_dependency(owner, &target, RelationshipType::Extends);
            }
        }
        for field in &t.fields {
            if let FieldTarget::Type(path) = &field.target {
                if let Some(target) = name(&path.module, &path.rust_name) {
                    graph.add_dependency(owner, &target, RelationshipType::Contains);
                }
            }
        }
    }
    let dataset_path = Path::new("sf-typegen/metadata_relationships.json");
    let dataset: ReferenceDataset = if dataset_path.exists() {
        serde_json::from_str(&std::fs::read_to_string(dataset_path)?)?
    } else {
        ReferenceDataset::default()
    };
    for (owner, fields) in &dataset.relationships {
        for spec in fields.values() {
            for target in &spec.targets {
                let relationship = spec.relationship.unwrap_or(RelationshipType::References);
                graph.add_dependency(owner, target, relationship);
            }
        }
    }
    let mut export = graph.export();
    for node in &export.nodes {
        let category = categorizer
            .find(node)
            .map_or_else(|| "uncategorized".to_owned(), |c| c.name);
        export.categories.insert(node.clone(), category);
    }
    Ok(export)
}

/// `value` as pretty JSON, its maps in key order.
fn json(value: &serde_json::Value) -> Result<String> {
    Ok(serde_json::to_string_pretty(value)? + "\n")
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    if let Some(directory) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(directory)?;
    }
    std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory with a `.git` file, as a worktree has, the directory `tools/declarations`
    /// and the file `tools/omissions.toml`.
    fn repository() -> tempfile::TempDir {
        let directory = tempfile::tempdir().expect("a temporary directory");
        let root = directory.path();
        std::fs::write(root.join(".git"), "gitdir: elsewhere\n").expect("writes");
        std::fs::create_dir_all(root.join("tools/declarations")).expect("a directory");
        std::fs::write(root.join("tools/omissions.toml"), "").expect("writes");
        directory
    }

    fn at(root: &Path) -> Repository {
        Repository {
            root: root.to_path_buf(),
        }
    }

    /// The whole chain of `error`, as the command prints it.
    fn chain(error: &anyhow::Error) -> String {
        format!("{error:#}")
    }

    #[test]
    fn an_input_under_the_root_is_named_by_its_path_from_the_root() {
        let directory = repository();
        let root = directory.path();
        let repository = at(root);
        for (given, named) in [
            (root.join("tools/declarations"), "tools/declarations"),
            (root.join("tools/omissions.toml"), "tools/omissions.toml"),
            (
                root.join("tools/declarations/../omissions.toml"),
                "tools/omissions.toml",
            ),
            (root.join("./tools//declarations/"), "tools/declarations"),
        ] {
            let path = repository
                .path_of("--omissions", &given)
                .unwrap_or_else(|error| panic!("{}: {error:#}", given.display()));
            assert_eq!(path.as_str(), named, "{}", given.display());
        }
        // A root given through a directory of its own is the same root.
        let through = at(&root.join("tools/.."));
        let path = through
            .path_of("--declarations", &root.join("tools/declarations"))
            .expect("the same root");
        assert_eq!(path.as_str(), "tools/declarations");
    }

    #[cfg(unix)]
    #[test]
    fn an_input_reached_through_a_link_is_named_by_where_it_is() {
        let directory = repository();
        let root = directory.path();
        std::os::unix::fs::symlink(root.join("tools"), root.join("linked")).expect("a link");
        let path = at(root)
            .path_of("--omissions", &root.join("linked/omissions.toml"))
            .expect("a file of the repository");
        assert_eq!(path.as_str(), "tools/omissions.toml");
    }

    #[test]
    fn a_root_without_a_git_entry_is_refused() {
        let directory = repository();
        let root = directory.path();
        // A directory of the repository is not its root.
        let error = at(&root.join("tools"))
            .path_of("--omissions", &root.join("tools/omissions.toml"))
            .expect_err("no .git");
        let text = chain(&error);
        assert!(text.starts_with("--repository-root: "), "{text}");
        assert!(text.contains("has no `.git`"), "{text}");
        assert!(text.contains("--omissions"), "{text}");
    }

    #[test]
    fn a_root_that_does_not_exist_is_refused() {
        let directory = repository();
        let root = directory.path();
        let error = at(&root.join("absent"))
            .path_of("--additions", &root.join("tools/omissions.toml"))
            .expect_err("no root");
        let text = chain(&error);
        assert!(text.starts_with("--repository-root: resolving "), "{text}");
        assert!(text.contains("--additions"), "{text}");
    }

    #[test]
    fn an_input_outside_the_root_is_refused() {
        let directory = repository();
        let outside = tempfile::tempdir().expect("a temporary directory");
        let file = outside.path().join("omissions.toml");
        std::fs::write(&file, "").expect("writes");
        let error = at(directory.path())
            .path_of("--omissions", &file)
            .expect_err("outside the root");
        let text = chain(&error);
        assert!(text.starts_with("--omissions: "), "{text}");
        assert!(text.contains("is not under the root"), "{text}");
        // The root itself is under the root and names nothing.
        let error = at(directory.path())
            .path_of("--declarations", directory.path())
            .expect_err("the root itself");
        let text = chain(&error);
        assert!(text.starts_with("--declarations: "), "{text}");
        assert!(text.contains("it names nothing"), "{text}");
    }

    #[test]
    fn an_input_that_does_not_exist_is_refused() {
        let directory = repository();
        let root = directory.path();
        let error = at(root)
            .path_of("--omissions", &root.join("tools/absent.toml"))
            .expect_err("no file");
        let text = chain(&error);
        assert!(text.starts_with("--omissions: resolving "), "{text}");
    }

    #[test]
    fn a_default_that_does_not_exist_is_no_input_and_a_stated_path_that_does_not_is_refused() {
        let directory = repository();
        let root = directory.path();
        let absent = root.join("tools/absent.toml");
        let default = OptionalInput::Default(absent.clone());
        assert_eq!(
            default
                .present("--additions", InputForm::File)
                .expect("no input"),
            None
        );
        let stated = OptionalInput::Stated(absent);
        let error = stated
            .present("--additions", InputForm::File)
            .expect_err("a stated path that does not exist");
        let text = chain(&error);
        assert!(text.starts_with("--additions: "), "{text}");
        assert!(text.ends_with("absent.toml does not exist"), "{text}");
    }

    #[test]
    fn an_input_that_exists_is_read_whoever_chose_it_when_it_is_of_the_form_asked() {
        let directory = repository();
        let root = directory.path();
        let file = root.join("tools/omissions.toml");
        let declarations = root.join("tools/declarations");
        for input in [
            OptionalInput::Default(file.clone()),
            OptionalInput::Stated(file.clone()),
        ] {
            assert_eq!(
                input
                    .present("--omissions", InputForm::File)
                    .expect("a file"),
                Some(file.as_path())
            );
            let error = input
                .present("--declarations", InputForm::Directory)
                .expect_err("a file where a directory is asked");
            assert!(chain(&error).ends_with("is not a directory"), "{error:#}");
        }
        for input in [
            OptionalInput::Default(declarations.clone()),
            OptionalInput::Stated(declarations.clone()),
        ] {
            assert_eq!(
                input
                    .present("--declarations", InputForm::Directory)
                    .expect("a directory"),
                Some(declarations.as_path())
            );
            let error = input
                .present("--omissions", InputForm::File)
                .expect_err("a directory where a file is asked");
            assert!(chain(&error).ends_with("is not a file"), "{error:#}");
        }
    }
}
