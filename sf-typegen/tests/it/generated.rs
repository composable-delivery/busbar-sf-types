//! Harness: runs [`DeclarationSources::generate`] on fixtures and reads what it wrote as parsed
//! items.
//!
//! A field's type is reduced to a [`Shape`]: the wrappers (`Option`, `Vec`, `BTreeMap<String, _>`,
//! `Box`) around a leaf that is a primitive, `TemporalValue`, `serde_json::Value`, or a
//! generated struct or enum named by the absolute path of the module that defines it. A name
//! resolves when it is defined in the field's own module, imported there by an explicit `use`,
//! or written as a `crate::` or `super::` path to its defining module; a glob import is not
//! followed, because it hides which module defines the name. A `type` alias resolves to its
//! target.

use sf_typegen::categorizer::Categorizer;
use sf_typegen::declarations::{
    DeclarationSource, DeclarationSources, FieldTarget, Generation, GenerationError, OutputCrate,
    PackageName, RepositoryPath, TextKindsFile, TypeDescriptor, TypeKind, BASELINE_FILE,
    REQUIREMENTS_FILE, REQUIREMENT_CATEGORIES_FILE,
};
use sf_typegen::documentation_pages::DocumentationPages;
use sf_typegen::registry::{read_registry, RegistryFile, RegistryPreset};
use sf_typegen::schema_additions::{Omissions, SchemaAdditions};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use syn::visit::Visit;
use syn::{Block, Expr, File, GenericArgument, Item, ItemStruct, PathArguments, Type, UseTree};

/// A field type reduced to its wrappers and its leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// A generated struct or enum, by the absolute path of its defining module and its name.
    Type(String),
    /// `String`, `bool`, a number type, or `Decimal`.
    Primitive(String),
    /// `crate::temporal_value::TemporalValue`.
    TemporalValue,
    /// `crate::xsi_value::XsiValue`.
    XsiValue,
    /// `serde_json::Value`.
    Value,
    /// `Option<_>`.
    Option(Box<Shape>),
    /// `Vec<_>`.
    Vec(Box<Shape>),
    /// `BTreeMap<String, _>`.
    Map(Box<Shape>),
    /// `Box<_>`.
    Boxed(Box<Shape>),
    /// A type the harness cannot resolve, as written.
    Unresolved(String),
}

/// A generated struct or enum at `path`.
pub fn ty(path: &str) -> Shape {
    Shape::Type(path.to_owned())
}

/// `Option<inner>`.
pub fn opt(inner: Shape) -> Shape {
    Shape::Option(Box::new(inner))
}

/// `Vec<inner>`.
pub fn list(inner: Shape) -> Shape {
    Shape::Vec(Box::new(inner))
}

/// `BTreeMap<String, inner>`.
pub fn map(inner: Shape) -> Shape {
    Shape::Map(Box::new(inner))
}

/// `String`.
pub fn string() -> Shape {
    Shape::Primitive("String".to_owned())
}

/// The fixture directory named for a case.
pub fn fixture(case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(case)
}

/// The package name `name`, which must be valid.
pub fn package(name: &str) -> PackageName {
    PackageName::new(name).unwrap_or_else(|e| panic!("{name} is a package name: {e}"))
}

/// One source, the package `fixture`, holding every file of the fixture named `case`.
pub fn fixture_source(case: &str) -> DeclarationSource {
    DeclarationSource::all_under_root(package("fixture"), fixture(case))
}

/// The path the sources of a test state for the schema additions given to them.
pub const TEST_ADDITIONS_PATH: &str = "test/additions.json";
/// The path the sources of a test state for the omissions given to them.
pub const TEST_OMISSIONS_PATH: &str = "test/omissions.toml";
/// The path the sources of a test state for the text kinds given to them.
pub const TEST_TEXT_KINDS_PATH: &str = "test/text-kinds.toml";

/// The repository path `path`, which must be one.
pub fn repository_path(path: &str) -> RepositoryPath {
    RepositoryPath::new(path).unwrap_or_else(|e| panic!("{path} is a repository path: {e}"))
}

/// The set of `sources`, which must have distinct package names. It states
/// [`TEST_ADDITIONS_PATH`], [`TEST_OMISSIONS_PATH`] and [`TEST_TEXT_KINDS_PATH`] for the
/// additions, the omissions and the text kinds a test gives it.
pub fn sources(sources: impl IntoIterator<Item = DeclarationSource>) -> DeclarationSources {
    DeclarationSources::new(sources)
        .unwrap_or_else(|e| panic!("distinct sources: {e}"))
        .with_additions_path(repository_path(TEST_ADDITIONS_PATH))
        .with_omissions_path(repository_path(TEST_OMISSIONS_PATH))
        .with_text_kinds_path(repository_path(TEST_TEXT_KINDS_PATH))
}

/// The generator's output, parsed.
pub struct Generated {
    modules: BTreeMap<String, File>,
    /// What the generator reported.
    pub generation: Generation,
}

/// Runs the generator on the one-source fixture named `case` and parses every file it wrote.
pub fn generate(case: &str) -> Generated {
    generate_from(sources([fixture_source(case)]))
}

/// Runs the generator on `sources` and parses every file it wrote.
pub fn generate_from(sources: DeclarationSources) -> Generated {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    Generated {
        modules: parse_modules(output.path()),
        generation,
    }
}

/// Every fixture directory that generates without error, by name, generated.
pub fn every_fixture() -> Vec<(String, Generated)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut names: Vec<String> = fs::read_dir(&root)
        .expect("the fixtures directory")
        .map(|entry| entry.expect("a directory entry"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|case| {
            let output = tempfile::tempdir().expect("a temporary output directory");
            let generation = sources([fixture_source(&case)])
                .generate(&OutputCrate::new(output.path()))
                .ok()?;
            Some((
                case,
                Generated {
                    modules: parse_modules(output.path()),
                    generation,
                },
            ))
        })
        .collect()
}

/// Runs the generator on the one-source fixture named `case`, which must fail.
pub fn generate_error(case: &str) -> GenerationError {
    generate_error_from(sources([fixture_source(case)]))
}

/// Runs the generator on `sources`, which must fail, and returns the error.
pub fn generate_error_from(sources: DeclarationSources) -> GenerationError {
    let output = tempfile::tempdir().expect("a temporary output directory");
    match sources.generate(&OutputCrate::new(output.path())) {
        Ok(generation) => panic!("generating succeeded: {generation:?}"),
        Err(error) => error,
    }
}

/// The workspace root.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The directory of the committed copy of the source-deploy-retrieve registry.
pub fn committed_registry_dir() -> PathBuf {
    workspace_root().join("sf-typegen/registry/source-deploy-retrieve")
}

/// The `package.json` of `@salesforce/types` that `generate_from_typescript` reads by default.
pub const COMMITTED_TYPES_MANIFEST: &str = "node_modules/@salesforce/types/package.json";
/// The `package.json` of `@salesforce/packaging` that `generate_from_typescript` reads by
/// default.
pub const COMMITTED_PACKAGING_MANIFEST: &str = "node_modules/@salesforce/packaging/package.json";
/// The directory of the repository's own declarations.
pub const COMMITTED_DECLARATIONS: &str = "sf-typegen/declarations";
/// The file of the committed schema additions.
pub const COMMITTED_ADDITIONS: &str = "sf-typegen/schema/wsdl-additions.json";
/// The file of the committed omissions.
pub const COMMITTED_OMISSIONS: &str = "sf-typegen/schema/omissions.toml";
/// The file of the committed text kinds.
pub const COMMITTED_TEXT_KINDS: &str = "sf-typegen/schema/text-kinds.toml";

/// The sources `generate_from_typescript` reads by default: the declarations, the
/// documentation pages, the schema additions and omissions, the text kinds, the requirements, ignored features and baseline, and the registry.
pub fn committed_sources() -> DeclarationSources {
    let root = workspace_root();
    let types_root = root.join("node_modules/@salesforce/types/lib");
    let listed = DeclarationSource::listed(
        package("@salesforce/types"),
        &types_root,
        [PathBuf::from("metadata.d.ts")],
    )
    .with_export("metadata", "metadata.d.ts")
    .with_manifest(root.join(COMMITTED_TYPES_MANIFEST));
    let packaging = DeclarationSource::all_under_root(
        package("@salesforce/packaging"),
        root.join("node_modules/@salesforce/packaging/lib/interfaces"),
    )
    .with_manifest(root.join(COMMITTED_PACKAGING_MANIFEST));
    let own = DeclarationSource::declaration_directory(
        root.join(COMMITTED_DECLARATIONS),
        repository_path(COMMITTED_DECLARATIONS),
    )
    .expect("the committed directory of declarations");
    let text = |file: &str| {
        fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file} is readable: {e}"))
    };
    let additions =
        SchemaAdditions::from_json(&text(COMMITTED_ADDITIONS)).expect("the committed additions");
    let omissions =
        Omissions::from_toml(&text(COMMITTED_OMISSIONS)).expect("the committed omissions");
    let text_kinds =
        TextKindsFile::from_toml(&text(COMMITTED_TEXT_KINDS)).expect("the committed text kinds");
    let registry = read_registry(&committed_registry_dir())
        .unwrap_or_else(|e| panic!("the committed registry is read: {e}"));
    let pages = DocumentationPages::from_json(&text("sf-typegen/schema/documentation-pages.json"))
        .expect("the committed documentation pages");
    let preset: RegistryFile = serde_json::from_str(&text(
        "sf-typegen/registry/source-deploy-retrieve/presets/decomposePermissionSetBeta.json",
    ))
    .expect("the committed registry preset");
    sources([listed, packaging, own])
        .with_registry_preset(RegistryPreset::new(
            "decomposePermissionSetBeta.json",
            preset,
        ))
        .with_documentation_pages(pages)
        .with_registry(registry.file)
        .with_additions(additions)
        .with_additions_path(repository_path(COMMITTED_ADDITIONS))
        .with_omissions(omissions)
        .with_omissions_path(repository_path(COMMITTED_OMISSIONS))
        .with_text_kinds(text_kinds)
        .with_text_kinds_path(repository_path(COMMITTED_TEXT_KINDS))
        .with_requirement_files(
            &root.join(REQUIREMENTS_FILE),
            &root.join(REQUIREMENT_CATEGORIES_FILE),
            &root.join(BASELINE_FILE),
        )
        .unwrap_or_else(|e| panic!("the committed requirement files are read: {e}"))
}

/// The generation of the committed inputs into a temporary crate, made once.
pub fn committed_generation() -> &'static Generation {
    static GENERATION: std::sync::OnceLock<Generation> = std::sync::OnceLock::new();
    GENERATION.get_or_init(|| {
        let output = tempfile::tempdir().expect("a temporary output directory");
        committed_sources()
            .generate(&OutputCrate::new(output.path()))
            .unwrap_or_else(|e| panic!("generating the committed inputs failed: {e}"))
    })
}

/// The categorizer the committed crate was generated with: the committed requirements, ignore
/// file and baseline, less the assignments the cycle rule dropped.
pub fn committed_categorizer() -> Categorizer {
    let dropped: BTreeSet<String> = committed_generation()
        .requirements
        .cycle_exclusions
        .iter()
        .map(|exclusion| exclusion.component.clone())
        .collect();
    committed_sources()
        .categorizer()
        .unwrap_or_else(|e| panic!("the committed requirement files give categories: {e}"))
        .without(&dropped)
}

/// The Rust field name the generator writes for the TypeScript member `name`
/// (`startDate` -> `start_date`), without any `r#` prefix.
pub fn rust_field_name(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// One path a `pub use` of `lib.rs` imports, with the text of the item's `cfg` attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReExport {
    /// The imported path without a leading `crate::` (`metadata::apex::ApexComp`).
    pub path: String,
    /// The tokens of each `#[cfg(…)]`, whitespace normalized (`feature = "apex"`).
    pub cfgs: Vec<String>,
}

fn flatten_use(tree: &UseTree, prefix: &mut Vec<String>, out: &mut Vec<String>) {
    let joined = |prefix: &[String], last: &str| {
        let mut parts: Vec<&str> = prefix.iter().map(String::as_str).collect();
        if parts.first() == Some(&"crate") {
            parts.remove(0);
        }
        parts.push(last);
        parts.join("::")
    };
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use(&p.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(n) => out.push(joined(prefix, &n.ident.to_string())),
        UseTree::Rename(r) => out.push(joined(prefix, &r.ident.to_string())),
        UseTree::Glob(_) => out.push(joined(prefix, "*")),
        UseTree::Group(g) => {
            for item in &g.items {
                flatten_use(item, prefix, out);
            }
        }
    }
}

/// The one descriptor of `generation` whose Salesforce name is `salesforce_name`.
pub fn named<'g>(generation: &'g Generation, salesforce_name: &str) -> &'g TypeDescriptor {
    let found: Vec<&TypeDescriptor> = generation
        .types
        .iter()
        .filter(|t| t.salesforce_name.as_deref() == Some(salesforce_name))
        .collect();
    match found.as_slice() {
        [one] => one,
        other => panic!(
            "{} descriptors have the Salesforce name {salesforce_name}",
            other.len()
        ),
    }
}

/// Where each type went: Salesforce name (Rust name for an inline struct) -> (module, feature).
pub fn placement(generation: &Generation) -> BTreeMap<String, (String, String)> {
    generation
        .types
        .iter()
        .map(|t| {
            let name = t
                .salesforce_name
                .clone()
                .unwrap_or_else(|| t.rust_name.clone());
            (name, (t.module.clone(), t.feature.clone()))
        })
        .collect()
}

/// The module graph of a generation: each module to the other modules its types' fields
/// and bases name.
pub fn module_graph(generation: &Generation) -> BTreeMap<String, BTreeSet<String>> {
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for t in &generation.types {
        let targets = graph.entry(t.module.clone()).or_default();
        let named = t
            .bases
            .iter()
            .chain(t.fields.iter().filter_map(|f| match &f.target {
                sf_typegen::declarations::FieldTarget::Type(target) => Some(target),
                _ => None,
            }));
        for target in named {
            if target.module != t.module {
                targets.insert(target.module.clone());
            }
        }
    }
    graph
}

/// The type graph of a generation as "Placement" on `DeclarationSources::generate` reads it:
/// every type but the indexes, by `module::RustName`, with the types its fields and bases
/// name, and which of them are homes.
pub struct Reach<'g> {
    types: BTreeMap<String, &'g TypeDescriptor>,
    edges: BTreeMap<String, BTreeSet<String>>,
    homes: BTreeSet<String>,
}

/// Whether a descriptor kind makes a type a home by itself: a component, a settings type or a
/// Tooling record. Roots are homes too; [`Reach`] finds them.
pub fn is_home_kind(kind: TypeKind) -> bool {
    matches!(
        kind,
        TypeKind::MetadataComponent | TypeKind::Settings | TypeKind::ToolingRecord
    )
}

/// The `module::RustName` of every type a descriptor's fields and bases name.
pub fn targets_of(t: &TypeDescriptor) -> impl Iterator<Item = String> + '_ {
    t.bases
        .iter()
        .chain(t.fields.iter().filter_map(|f| match &f.target {
            FieldTarget::Type(target) => Some(target),
            _ => None,
        }))
        .map(ToString::to_string)
}

impl<'g> Reach<'g> {
    /// The graph of `generation` without its indexes, with its homes: the components,
    /// settings types and Tooling records, and the roots, each root being the member with the
    /// smallest Salesforce name of a strongly connected set of the other types that no home's
    /// walk passes and that no type outside the set refers to.
    pub fn of(generation: &'g Generation) -> Self {
        let types: BTreeMap<String, &TypeDescriptor> = generation
            .types
            .iter()
            .filter(|t| t.kind != TypeKind::Index)
            .map(|t| (format!("{}::{}", t.module, t.rust_name), t))
            .collect();
        let edges: BTreeMap<String, BTreeSet<String>> = types
            .iter()
            .map(|(path, t)| {
                let targets = targets_of(t).filter(|to| types.contains_key(to)).collect();
                (path.clone(), targets)
            })
            .collect();
        let mut reach = Reach {
            homes: types
                .iter()
                .filter(|(_, t)| is_home_kind(t.kind))
                .map(|(path, _)| path.clone())
                .collect(),
            types,
            edges,
        };
        let passed: BTreeSet<String> = reach
            .homes
            .iter()
            .flat_map(|home| reach.walk(home).0)
            .collect();
        let candidates: BTreeSet<&String> = reach
            .types
            .keys()
            .filter(|path| !reach.homes.contains(*path) && !passed.contains(*path))
            .collect();
        let reachable = |from: &String| -> BTreeSet<String> {
            let mut seen = BTreeSet::new();
            let mut pending = vec![from.clone()];
            while let Some(next) = pending.pop() {
                for to in &reach.edges[&next] {
                    if candidates.contains(to) && seen.insert(to.clone()) {
                        pending.push(to.clone());
                    }
                }
            }
            seen
        };
        let reachable: BTreeMap<&String, BTreeSet<String>> =
            candidates.iter().map(|c| (*c, reachable(c))).collect();
        let mut roots = BTreeSet::new();
        for c in &candidates {
            let referred_from_outside = candidates
                .iter()
                .any(|d| d != c && reachable[d].contains(*c) && !reachable[*c].contains(*d));
            if referred_from_outside {
                continue;
            }
            let name = |path: &String| {
                let t = reach.types[path];
                t.salesforce_name
                    .clone()
                    .unwrap_or_else(|| t.rust_name.clone())
            };
            let smallest = candidates
                .iter()
                .filter(|d| *d == c || (reachable[*c].contains(**d) && reachable[*d].contains(*c)))
                .min_by_key(|d| name(d))
                .expect("the set holds c");
            roots.insert((*smallest).clone());
        }
        reach.homes.extend(roots);
        reach
    }

    /// The homes, components and roots alike, by `module::RustName`.
    pub fn homes(&self) -> &BTreeSet<String> {
        &self.homes
    }

    /// The types `from`'s walk passes through, and the homes it stops at.
    pub fn walk(&self, from: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let (mut passed, mut stops) = (BTreeSet::new(), BTreeSet::new());
        let mut pending = vec![from.to_owned()];
        while let Some(next) = pending.pop() {
            for to in &self.edges[&next] {
                if self.homes.contains(to) {
                    stops.insert(to.clone());
                } else if passed.insert(to.clone()) {
                    pending.push(to.clone());
                }
            }
        }
        (passed, stops)
    }

    /// The modules of the homes whose walk passes `path`: its categories *above*.
    pub fn above(&self, path: &str) -> BTreeSet<String> {
        self.homes
            .iter()
            .filter(|home| self.walk(home).0.contains(path))
            .map(|home| self.types[home].module.clone())
            .collect()
    }

    /// The modules of the homes `path`'s walk stops at: its categories *below*.
    pub fn below(&self, path: &str) -> BTreeSet<String> {
        self.walk(path)
            .1
            .iter()
            .map(|home| self.types[home].module.clone())
            .collect()
    }

    /// The types that are neither homes nor indexes, by `module::RustName`.
    pub fn non_homes(&self) -> impl Iterator<Item = (&String, &&'g TypeDescriptor)> {
        self.types
            .iter()
            .filter(|(path, _)| !self.homes.contains(*path))
    }

    /// The graph between the modules of homes: each home's module to the modules of the homes
    /// its walk stops at, its own excluded.
    pub fn home_reach_graph(&self) -> BTreeMap<String, BTreeSet<String>> {
        let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for home in &self.homes {
            let module = &self.types[home].module;
            for stop in self.walk(home).1 {
                let other = &self.types[&stop].module;
                if other != module {
                    graph
                        .entry(module.clone())
                        .or_default()
                        .insert(other.clone());
                }
            }
        }
        graph
    }
}

/// Whether the directed graph `graph` has a cycle.
pub fn has_cycle(graph: &BTreeMap<String, BTreeSet<String>>) -> bool {
    fn visit(
        node: &str,
        graph: &BTreeMap<String, BTreeSet<String>>,
        stack: &mut Vec<String>,
        done: &mut BTreeSet<String>,
    ) -> bool {
        if stack.iter().any(|n| n == node) {
            return true;
        }
        if !done.insert(node.to_owned()) {
            return false;
        }
        stack.push(node.to_owned());
        let cyclic = graph
            .get(node)
            .is_some_and(|next| next.iter().any(|n| visit(n, graph, stack, done)));
        stack.pop();
        cyclic
    }
    let mut done = BTreeSet::new();
    graph
        .keys()
        .any(|node| visit(node, graph, &mut Vec::new(), &mut done))
}

/// The file names of `paths`, sorted.
pub fn file_names(paths: &[PathBuf]) -> Vec<String> {
    let mut names: Vec<String> = paths
        .iter()
        .filter_map(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Parses every `.rs` file under `root`, keyed by its module path (`crate::metadata::flows`).
pub fn parse_modules(root: &Path) -> BTreeMap<String, File> {
    let mut modules = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("reading {dir:?}: {e}"));
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let text =
                    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"));
                let file = syn::parse_file(&text)
                    .unwrap_or_else(|e| panic!("{path:?} is not valid Rust: {e}"));
                let relative = path.strip_prefix(root).expect("a file under the root");
                modules.insert(module_path(relative), file);
            }
        }
    }
    modules
}

/// `metadata/flows.rs` -> `crate::metadata::flows`; `metadata/mod.rs` -> `crate::metadata`.
fn module_path(relative: &Path) -> String {
    let mut parts: Vec<String> = relative
        .with_extension("")
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts
        .last()
        .is_some_and(|last| last == "mod" || last == "lib")
    {
        parts.pop();
    }
    std::iter::once("crate".to_owned())
        .chain(parts)
        .collect::<Vec<_>>()
        .join("::")
}

impl Generated {
    /// The Cargo feature the generation gates `module` (`crate::metadata::flows`) on.
    pub fn feature_of_module(&self, module: &str) -> String {
        let path = module.strip_prefix("crate::").unwrap_or(module);
        self.generation
            .modules
            .iter()
            .find(|m| m.path == path)
            .map(|m| m.feature.clone())
            .unwrap_or_else(|| {
                panic!(
                    "no module descriptor for {path} among {:?}",
                    self.generation.modules
                )
            })
    }
}

impl Generated {
    /// Every item at the top of every generated file.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.modules.values().flat_map(|file| &file.items)
    }

    /// The one generated struct named `name`, with the path of its module.
    pub fn struct_named(&self, name: &str) -> (&str, &ItemStruct) {
        let found: Vec<(&str, &ItemStruct)> = self
            .modules
            .iter()
            .flat_map(|(module, file)| {
                file.items.iter().filter_map(move |item| match item {
                    Item::Struct(s) if s.ident == name => Some((module.as_str(), s)),
                    _ => None,
                })
            })
            .collect();
        match found.as_slice() {
            [one] => *one,
            [] => panic!("no generated struct is named {name}"),
            many => panic!(
                "{} structs are named {name}, in {:?}",
                many.len(),
                many.iter().map(|(m, _)| *m).collect::<Vec<_>>()
            ),
        }
    }

    /// The generated struct at the absolute path `path`.
    pub fn struct_at(&self, path: &str) -> &ItemStruct {
        match self.item_at(path) {
            Some((_, Item::Struct(s))) => s,
            other => panic!("{path} is not a generated struct: {other:?}"),
        }
    }

    /// The Rust field names of struct `owner`, in declaration order.
    pub fn field_names(&self, owner: &str) -> Vec<String> {
        field_names(self.struct_named(owner).1)
    }

    /// The Rust field names of the struct at the absolute path `path`, in declaration order.
    pub fn field_names_at(&self, path: &str) -> Vec<String> {
        field_names(self.struct_at(path))
    }

    /// Every generated struct and enum, by absolute path.
    pub fn type_paths(&self) -> BTreeSet<String> {
        self.modules
            .iter()
            .flat_map(|(module, file)| {
                file.items.iter().filter_map(move |item| match item {
                    Item::Struct(s) => Some(format!("{module}::{}", s.ident)),
                    Item::Enum(e) => Some(format!("{module}::{}", e.ident)),
                    _ => None,
                })
            })
            .collect()
    }

    /// The fields of struct `owner` as (Rust name, the name its `#[serde(rename = "…")]`
    /// gives, if any), in declaration order.
    pub fn serde_names(&self, owner: &str) -> Vec<(String, Option<String>)> {
        self.struct_named(owner)
            .1
            .fields
            .iter()
            .map(|f| {
                let rust = f.ident.as_ref().map(unraw).unwrap_or_default();
                (rust, serde_rename(&f.attrs))
            })
            .collect()
    }

    /// The one generated enum named `name`, with the file that defines it.
    fn enum_named(&self, name: &str) -> (&File, &syn::ItemEnum) {
        let found: Vec<(&File, &syn::ItemEnum)> = self
            .modules
            .values()
            .flat_map(|file| {
                file.items.iter().filter_map(move |item| match item {
                    Item::Enum(e) if e.ident == name => Some((file, e)),
                    _ => None,
                })
            })
            .collect();
        let [one] = found.as_slice() else {
            panic!("{} generated enums are named {name}", found.len());
        };
        *one
    }

    /// The declared variants of the one generated enum named `name` as (Rust name, its wire
    /// text when that differs from the Rust name), in declaration order.
    ///
    /// The wire texts are the enum's `DeclaredEnum::DECLARED`, one for each unit variant in
    /// the same order.
    pub fn enum_variants(&self, name: &str) -> Vec<(String, Option<String>)> {
        let (file, item) = self.enum_named(name);
        let units: Vec<String> = item
            .variants
            .iter()
            .filter(|v| matches!(v.fields, syn::Fields::Unit))
            .map(|v| unraw(&v.ident))
            .collect();
        let wires = declared_wires(file, name);
        assert_eq!(
            units.len(),
            wires.len(),
            "{name}: one DECLARED text for each unit variant"
        );
        units
            .into_iter()
            .zip(wires)
            .map(|(rust, wire)| {
                let differs = (rust != wire).then_some(wire);
                (rust, differs)
            })
            .collect()
    }

    /// The variants of the one generated enum named `name` that hold fields, by Rust name.
    pub fn enum_field_variants(&self, name: &str) -> Vec<String> {
        self.enum_named(name)
            .1
            .variants
            .iter()
            .filter(|v| !matches!(v.fields, syn::Fields::Unit))
            .map(|v| unraw(&v.ident))
            .collect()
    }

    /// The attributes of the one generated enum named `name`, each as its path, such as
    /// `derive` or `non_exhaustive`.
    pub fn enum_attribute_paths(&self, name: &str) -> Vec<String> {
        self.enum_named(name)
            .1
            .attrs
            .iter()
            .map(|attr| {
                attr.path()
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::")
            })
            .collect()
    }

    /// The descriptor the generation reports for the type whose Rust name is `rust_name`.
    pub fn descriptor(&self, rust_name: &str) -> &TypeDescriptor {
        let found: Vec<&TypeDescriptor> = self
            .generation
            .types
            .iter()
            .filter(|t| t.rust_name == rust_name)
            .collect();
        match found.as_slice() {
            [one] => one,
            other => panic!("{} descriptors are named {rust_name}", other.len()),
        }
    }

    /// The module, as `TypeDescriptor::module` writes it, of the type named `salesforce_name`.
    pub fn module_of(&self, salesforce_name: &str) -> &str {
        &named(&self.generation, salesforce_name).module
    }

    /// The feature of the type named `salesforce_name`.
    pub fn feature_of(&self, salesforce_name: &str) -> &str {
        &named(&self.generation, salesforce_name).feature
    }

    /// `crate::<module>::<Rust name>` of the type named `salesforce_name`, the path a
    /// [`Shape::Type`] holds.
    pub fn path_of(&self, salesforce_name: &str) -> String {
        let t = named(&self.generation, salesforce_name);
        format!("crate::{}::{}", t.module, t.rust_name)
    }

    /// The parsed generated `lib.rs`.
    pub fn lib(&self) -> &File {
        self.modules.get("crate").expect("a generated lib.rs")
    }

    /// Every `pub use` of the generated `lib.rs`, one per imported path, with the text of its
    /// `#[cfg(…)]` attributes (`feature = "apex"`); a glob import has the path `a::b::*`.
    pub fn root_re_exports(&self) -> Vec<ReExport> {
        let mut out = Vec::new();
        for item in &self.lib().items {
            let Item::Use(u) = item else { continue };
            if !matches!(u.vis, syn::Visibility::Public(_)) {
                continue;
            }
            let cfgs: Vec<String> = u
                .attrs
                .iter()
                .filter(|a| a.path().is_ident("cfg"))
                .filter_map(|a| a.meta.require_list().ok())
                .map(|list| {
                    list.tokens
                        .to_string()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            let mut paths = Vec::new();
            flatten_use(&u.tree, &mut Vec::new(), &mut paths);
            out.extend(paths.into_iter().map(|path| ReExport {
                path,
                cfgs: cfgs.clone(),
            }));
        }
        out
    }

    /// The root re-exports whose last path segment is `rust_name`.
    pub fn root_re_exports_of(&self, rust_name: &str) -> Vec<ReExport> {
        self.root_re_exports()
            .into_iter()
            .filter(|r| r.path.rsplit("::").next() == Some(rust_name))
            .collect()
    }
    /// Whether an implementation of the trait whose last path segment is `trait_name` is
    /// written for the type whose last path segment is `type_name`.
    pub fn implements(&self, type_name: &str, trait_name: &str) -> bool {
        trait_impls(&self.modules, trait_name)
            .iter()
            .any(|(name, _)| name == type_name)
    }

    /// The [`Shape`] of field `field` (its Rust name) of struct `owner`.
    pub fn shape(&self, owner: &str, field: &str) -> Shape {
        let (module, item) = self.struct_named(owner);
        let found = item
            .fields
            .iter()
            .find(|f| f.ident.as_ref().is_some_and(|i| unraw(i) == field))
            .unwrap_or_else(|| {
                panic!(
                    "{owner} has no field {field}; it has {:?}",
                    field_names(item)
                )
            });
        resolve(&self.modules, module, &found.ty)
    }

    /// The field `field` (its Rust name) of struct `owner`.
    fn field(&self, owner: &str, field: &str) -> &syn::Field {
        let (_, item) = self.struct_named(owner);
        item.fields
            .iter()
            .find(|f| f.ident.as_ref().is_some_and(|i| unraw(i) == field))
            .unwrap_or_else(|| {
                panic!(
                    "{owner} has no field {field}; it has {:?}",
                    field_names(item)
                )
            })
    }

    /// Whether the serde attribute of field `field` (its Rust name) of struct `owner` has
    /// `default`, so that a document without the element reads as the `Default` of the type.
    pub fn reads_absent_as_default(&self, owner: &str, field: &str) -> bool {
        let mut default = false;
        let found = self.field(owner, field);
        for attr in found.attrs.iter().filter(|a| a.path().is_ident("serde")) {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("default") {
                    default = true;
                } else if meta.input.peek(syn::Token![=]) {
                    let _: Expr = meta.value()?.parse()?;
                }
                Ok(())
            })
            .unwrap_or_else(|e| panic!("a serde attribute: {e}"));
        }
        default
    }

    /// The path of the type that reads field `field` (its Rust name) of struct `owner` in place
    /// of the field's own `Deserialize`: the first type argument of
    /// `read_single_as::<Reader, _, _>(&mut slot_<field>, ..)` or
    /// `append_as::<Reader, _, _>(&mut slot_<field>, ..)` in `impl FromMap`.
    pub fn reader(&self, owner: &str, field: &str) -> Option<String> {
        /// The path of the first type argument of the last segment of `path`.
        fn first_type_argument(path: &syn::Path) -> Option<String> {
            let syn::PathArguments::AngleBracketed(arguments) = &path.segments.last()?.arguments
            else {
                return None;
            };
            arguments.args.iter().find_map(|argument| match argument {
                GenericArgument::Type(Type::Path(path)) => Some(
                    path.path
                        .segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect::<Vec<_>>()
                        .join("::"),
                ),
                _ => None,
            })
        }

        /// The turbofish type of each `read_single_as` or `append_as` call, with the slot
        /// passed as its first argument.
        #[derive(Default)]
        struct Readers(Vec<(String, String)>);

        impl<'ast> Visit<'ast> for Readers {
            fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
                if let Expr::Path(callee) = &*call.func {
                    if let Some(last) = callee.path.segments.last() {
                        if last.ident == "read_single_as" || last.ident == "append_as" {
                            let slot = call.args.first().and_then(|arg| match arg {
                                Expr::Reference(reference) => match &*reference.expr {
                                    Expr::Path(path) => {
                                        path.path.get_ident().map(ToString::to_string)
                                    }
                                    _ => None,
                                },
                                _ => None,
                            });
                            let reader = first_type_argument(&callee.path);
                            if let (Some(slot), Some(reader)) = (slot, reader) {
                                self.0.push((slot, reader));
                            }
                        }
                    }
                }
                syn::visit::visit_expr_call(self, call);
            }
        }

        let (module, _) = self.struct_named(owner);
        let mut readers = Readers::default();
        for item in &self.modules[module].items {
            if let Item::Impl(implementation) = item {
                let reads_map = implementation
                    .trait_
                    .as_ref()
                    .and_then(|(path, _)| path.segments.last())
                    .is_some_and(|segment| segment.ident == "FromMap");
                let for_owner = matches!(&*implementation.self_ty,
                    Type::Path(path) if path.path.is_ident(owner));
                if reads_map && for_owner {
                    readers.visit_item_impl(implementation);
                }
            }
        }
        let slot = format!("slot_{field}");
        readers
            .0
            .into_iter()
            .find_map(|(name, reader)| (name == slot).then_some(reader))
    }

    /// Whether struct `owner` has a generated `impl FromMap`.
    pub fn has_from_map(&self, owner: &str) -> bool {
        let (module, _) = self.struct_named(owner);
        self.modules[module].items.iter().any(|item| {
            let Item::Impl(implementation) = item else {
                return false;
            };
            let is_from_map = implementation
                .trait_
                .as_ref()
                .and_then(|(path, _)| path.segments.last())
                .is_some_and(|segment| segment.ident == "FromMap");
            let for_name = matches!(&*implementation.self_ty,
                Type::Path(path) if path.path.is_ident(owner));
            is_from_map && for_name
        })
    }

    /// Every field of every generated struct, as (module, struct, field, shape).
    pub fn all_fields(&self) -> Vec<(String, String, String, Shape)> {
        let mut out = Vec::new();
        for (module, file) in &self.modules {
            for item in &file.items {
                if let Item::Struct(s) = item {
                    for f in &s.fields {
                        let name = f.ident.as_ref().map(unraw).unwrap_or_default();
                        let shape = resolve(&self.modules, module, &f.ty);
                        out.push((module.clone(), s.ident.to_string(), name, shape));
                    }
                }
            }
        }
        out
    }

    /// The body of `api_name` in the one `MetadataType` implementation for `type_name`.
    pub fn api_name_body(&self, type_name: &str) -> &Block {
        let found: Vec<&Block> = metadata_type_impls(&self.modules)
            .into_iter()
            .filter(|(name, _)| name == type_name)
            .map(|(_, body)| body)
            .collect();
        match found.as_slice() {
            [one] => one,
            other => panic!(
                "{} MetadataType implementations with api_name for {type_name}",
                other.len()
            ),
        }
    }

    /// The `XsiNamespaces` variant (`Always`, `WhenUsed`) that the `MetadataType`
    /// implementation of `type_name` sets `XSI_NAMESPACES` to; `None` for a type whose
    /// implementation does not set it and takes the trait's default, `Never`.
    pub fn xsi_namespaces(&self, type_name: &str) -> Option<String> {
        let found: Vec<&syn::ItemImpl> = trait_impls(&self.modules, "MetadataType")
            .into_iter()
            .filter(|(name, _)| name == type_name)
            .map(|(_, imp)| imp)
            .collect();
        let [imp] = found.as_slice() else {
            panic!(
                "{} MetadataType implementations for {type_name}",
                found.len()
            );
        };
        imp.items.iter().find_map(|item| match item {
            syn::ImplItem::Const(c) if c.ident == "XSI_NAMESPACES" => match &c.expr {
                Expr::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
                _ => None,
            },
            _ => None,
        })
    }

    /// The features `feature` enables, itself included, following the generated table.
    pub fn feature_closure(&self, feature: &str) -> BTreeSet<String> {
        let mut closure = BTreeSet::new();
        let mut pending = vec![feature.to_owned()];
        while let Some(next) = pending.pop() {
            if closure.insert(next.clone()) {
                if let Some(enabled) = self.generation.features.get(&next) {
                    pending.extend(enabled.iter().cloned());
                }
            }
        }
        closure
    }

    fn item_at(&self, path: &str) -> Option<(&str, &Item)> {
        item_at(&self.modules, path)
    }
}

/// The texts of `const DECLARED: &[&str] = &[…]` in the `DeclaredEnum` implementation of the
/// enum named `name` in `file`.
fn declared_wires(file: &File, name: &str) -> Vec<String> {
    let implementation = file
        .items
        .iter()
        .find_map(|item| match item {
            Item::Impl(i)
                if i.trait_.as_ref().is_some_and(|(path, _)| {
                    path.segments
                        .last()
                        .is_some_and(|s| s.ident == "DeclaredEnum")
                }) && matches!(&*i.self_ty, Type::Path(p)
                    if p.path.segments.last().is_some_and(|s| s.ident == name)) =>
            {
                Some(i)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no DeclaredEnum implementation for {name}"));
    let value = implementation
        .items
        .iter()
        .find_map(|item| match item {
            syn::ImplItem::Const(c) if c.ident == "DECLARED" => Some(&c.expr),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no DECLARED in the DeclaredEnum implementation for {name}"));
    let Expr::Reference(reference) = value else {
        panic!("{name}: DECLARED is not a reference to an array");
    };
    let Expr::Array(array) = &*reference.expr else {
        panic!("{name}: DECLARED is not a reference to an array");
    };
    array
        .elems
        .iter()
        .map(|element| match element {
            Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => text.value(),
            other => panic!("{name}: a DECLARED item is not a string literal: {other:?}"),
        })
        .collect()
}

/// The value of `rename = "…"` in a `#[serde(…)]` attribute, if any.
fn serde_rename(attrs: &[syn::Attribute]) -> Option<String> {
    let mut rename = None;
    for attr in attrs.iter().filter(|a| a.path().is_ident("serde")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value: syn::LitStr = meta.value()?.parse()?;
                rename = Some(value.value());
            } else if meta.input.peek(syn::Token![=]) {
                let _: Expr = meta.value()?.parse()?;
            }
            Ok(())
        })
        .unwrap_or_else(|e| panic!("a serde attribute: {e}"));
    }
    rename
}

fn field_names(item: &ItemStruct) -> Vec<String> {
    item.fields
        .iter()
        .filter_map(|f| f.ident.as_ref().map(unraw))
        .collect()
}

fn unraw(ident: &syn::Ident) -> String {
    let text = ident.to_string();
    text.strip_prefix("r#").map(str::to_owned).unwrap_or(text)
}

fn item_at<'m>(modules: &'m BTreeMap<String, File>, path: &str) -> Option<(&'m str, &'m Item)> {
    let (module, name) = path.rsplit_once("::")?;
    let (key, file) = modules.get_key_value(module)?;
    file.items
        .iter()
        .find(|item| declared_name(item).is_some_and(|n| n == name))
        .map(|item| (key.as_str(), item))
}

fn declared_name(item: &Item) -> Option<String> {
    match item {
        Item::Struct(s) => Some(s.ident.to_string()),
        Item::Enum(e) => Some(e.ident.to_string()),
        Item::Type(t) => Some(t.ident.to_string()),
        _ => None,
    }
}

/// The explicit (non-glob) imports of a file: imported name -> absolute path.
fn explicit_imports(file: &File) -> BTreeMap<String, String> {
    fn walk(tree: &UseTree, prefix: &[String], out: &mut BTreeMap<String, String>) {
        match tree {
            UseTree::Path(p) => {
                let mut next = prefix.to_vec();
                next.push(p.ident.to_string());
                walk(&p.tree, &next, out);
            }
            UseTree::Name(n) => {
                let mut full = prefix.to_vec();
                full.push(n.ident.to_string());
                out.insert(n.ident.to_string(), full.join("::"));
            }
            UseTree::Rename(r) => {
                let mut full = prefix.to_vec();
                full.push(r.ident.to_string());
                out.insert(r.rename.to_string(), full.join("::"));
            }
            UseTree::Group(g) => g.items.iter().for_each(|t| walk(t, prefix, out)),
            UseTree::Glob(_) => {}
        }
    }
    let mut out = BTreeMap::new();
    for item in &file.items {
        if let Item::Use(u) = item {
            walk(&u.tree, &[], &mut out);
        }
    }
    out
}

fn generic_types(args: &PathArguments) -> Vec<&Type> {
    match args {
        PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|arg| match arg {
                GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

const PRIMITIVES: &[&str] = &["String", "bool", "f64", "f32", "i64", "i32", "u64", "u32"];

fn resolve(modules: &BTreeMap<String, File>, module: &str, ty: &Type) -> Shape {
    let Type::Path(path) = ty else {
        return Shape::Unresolved(format!("{ty:?}"));
    };
    if path.qself.is_some() {
        return Shape::Unresolved(format!("{ty:?}"));
    }
    let idents: Vec<String> = path
        .path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    let written = idents.join("::");
    let last = path.path.segments.last().expect("a path has a segment");
    let args = generic_types(&last.arguments);
    let wrap = |make: fn(Box<Shape>) -> Shape| match args.as_slice() {
        [inner] => make(Box::new(resolve(modules, module, inner))),
        _ => Shape::Unresolved(written.clone()),
    };
    match (idents.as_slice(), last.ident.to_string().as_str()) {
        ([a, b], _) if a == "serde_json" && b == "Value" => Shape::Value,
        (_, "Option") => wrap(Shape::Option),
        (_, "Vec") => wrap(Shape::Vec),
        (_, "Box") => wrap(Shape::Boxed),
        (_, "BTreeMap") => match args.as_slice() {
            [key, value]
                if resolve(modules, module, key) == Shape::Primitive("String".to_owned()) =>
            {
                Shape::Map(Box::new(resolve(modules, module, value)))
            }
            _ => Shape::Unresolved(written),
        },
        ([single], _) if PRIMITIVES.contains(&single.as_str()) => Shape::Primitive(single.clone()),
        ([root, decimal], _) if root == "crate" && decimal == "Decimal" => {
            Shape::Primitive("Decimal".to_owned())
        }
        ([.., m, t], _) if m == "xsi_value" && t == "XsiValue" => Shape::XsiValue,
        ([single], _) if single == "TemporalValue" => Shape::TemporalValue,
        ([.., m, t], _) if m == "temporal_value" && t == "TemporalValue" => Shape::TemporalValue,
        _ => match absolute_path(modules, module, &idents) {
            Some(absolute) => match item_at(modules, &absolute) {
                Some((_, Item::Type(alias))) => {
                    let alias_module = absolute.rsplit_once("::").expect("a path").0;
                    resolve(modules, alias_module, &alias.ty)
                }
                Some(_) => Shape::Type(absolute),
                None => Shape::Unresolved(written),
            },
            None => Shape::Unresolved(written),
        },
    }
}

fn absolute_path(
    modules: &BTreeMap<String, File>,
    module: &str,
    idents: &[String],
) -> Option<String> {
    match idents {
        [first, ..] if first == "crate" => Some(idents.join("::")),
        [first, rest @ ..] if first == "super" => {
            let parent = module.rsplit_once("::")?.0;
            Some(format!("{parent}::{}", rest.join("::")))
        }
        [single] => {
            let file = modules.get(module)?;
            let local = format!("{module}::{single}");
            if item_at(modules, &local).is_some() {
                Some(local)
            } else {
                explicit_imports(file).get(single).cloned()
            }
        }
        _ => None,
    }
}

/// Every implementation of the trait whose last path segment is `trait_name`, with the last
/// path segment of the type it is for.
pub fn trait_impls<'m>(
    modules: &'m BTreeMap<String, File>,
    trait_name: &str,
) -> Vec<(String, &'m syn::ItemImpl)> {
    let mut out = Vec::new();
    for file in modules.values() {
        for item in &file.items {
            let Item::Impl(imp) = item else { continue };
            let Some((trait_path, _)) = &imp.trait_ else {
                continue;
            };
            if trait_path
                .segments
                .last()
                .is_none_or(|s| s.ident != trait_name)
            {
                continue;
            }
            let Type::Path(self_ty) = imp.self_ty.as_ref() else {
                continue;
            };
            let name = self_ty
                .path
                .segments
                .last()
                .expect("a path has a segment")
                .ident
                .to_string();
            out.push((name, imp));
        }
    }
    out
}

/// The type names of every `MetadataType` implementation in `modules`.
pub fn metadata_type_impl_names(modules: &BTreeMap<String, File>) -> Vec<String> {
    trait_impls(modules, "MetadataType")
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// Every `static` of type `TypeDescriptor` whose `kind` is `TypeKind::<kind>`, by static name.
pub fn descriptor_statics_of_kind(modules: &BTreeMap<String, File>, kinds: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for file in modules.values() {
        for item in &file.items {
            let Item::Static(s) = item else { continue };
            let Expr::Struct(value) = s.expr.as_ref() else {
                continue;
            };
            let kind = value
                .fields
                .iter()
                .find_map(|f| match (&f.member, &f.expr) {
                    (syn::Member::Named(m), Expr::Path(p)) if m == "kind" => {
                        p.path.segments.last().map(|s| s.ident.to_string())
                    }
                    _ => None,
                });
            if kind.is_some_and(|k| kinds.contains(&k.as_str())) {
                out.push(s.ident.to_string());
            }
        }
    }
    out
}

/// The text of a string literal, or of `Some` of one.
fn string_literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) => Some(text.value()),
        Expr::Call(call) => match call.args.first() {
            Some(argument) if call.args.len() == 1 => string_literal(argument),
            _ => None,
        },
        _ => None,
    }
}

/// The `rust_name` and the `settings_member` of every `static` of type `TypeDescriptor` whose
/// `kind` is `TypeKind::Settings`, sorted. The member is `None` when the field is not `Some`
/// of a string literal.
pub fn settings_descriptor_members(
    modules: &BTreeMap<String, File>,
) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    for file in modules.values() {
        for item in &file.items {
            let Item::Static(s) = item else { continue };
            let Expr::Struct(value) = s.expr.as_ref() else {
                continue;
            };
            let field = |name: &str| {
                value.fields.iter().find_map(|f| match &f.member {
                    syn::Member::Named(member) if member == name => Some(&f.expr),
                    _ => None,
                })
            };
            let is_settings = matches!(
                field("kind"),
                Some(Expr::Path(p)) if p.path.segments.last().is_some_and(|s| s.ident == "Settings")
            );
            if !is_settings {
                continue;
            }
            let rust_name = field("rust_name")
                .and_then(string_literal)
                .unwrap_or_else(|| panic!("{} has a rust_name", s.ident));
            out.push((rust_name, field("settings_member").and_then(string_literal)));
        }
    }
    out.sort();
    out
}

/// The type and the `MEMBER_NAME` of every `SettingsType` implementation in `modules`, sorted.
/// The name is `None` when the constant is absent or not a string literal.
pub fn settings_type_member_names(
    modules: &BTreeMap<String, File>,
) -> Vec<(String, Option<String>)> {
    let mut out: Vec<(String, Option<String>)> = trait_impls(modules, "SettingsType")
        .into_iter()
        .map(|(name, imp)| {
            let member = imp.items.iter().find_map(|item| match item {
                syn::ImplItem::Const(constant) if constant.ident == "MEMBER_NAME" => {
                    string_literal(&constant.expr)
                }
                _ => None,
            });
            (name, member)
        })
        .collect();
    out.sort();
    out
}

/// Every `MetadataType` implementation in `modules` that defines `api_name`: (type, body).
pub fn metadata_type_impls(modules: &BTreeMap<String, File>) -> Vec<(String, &Block)> {
    let mut out = Vec::new();
    for (name, imp) in trait_impls(modules, "MetadataType") {
        {
            for impl_item in &imp.items {
                if let syn::ImplItem::Fn(f) = impl_item {
                    if f.sig.ident == "api_name" {
                        out.push((name.clone(), &f.block));
                    }
                }
            }
        }
    }
    out
}

/// Whether a function body is exactly the expression `None`.
pub fn is_none(body: &Block) -> bool {
    match body.stmts.as_slice() {
        [syn::Stmt::Expr(Expr::Path(p), None)] => p.path.is_ident("None"),
        _ => false,
    }
}

/// Whether a function body reads the field `field` of `self`.
pub fn reads_self_field(body: &Block, field: &str) -> bool {
    struct Finder<'f> {
        field: &'f str,
        found: bool,
    }
    impl<'ast> Visit<'ast> for Finder<'_> {
        fn visit_expr_field(&mut self, e: &'ast syn::ExprField) {
            let on_self = matches!(e.base.as_ref(), Expr::Path(p) if p.path.is_ident("self"));
            let named = matches!(&e.member, syn::Member::Named(i) if i == self.field);
            self.found |= on_self && named;
            syn::visit::visit_expr_field(self, e);
        }
    }
    let mut finder = Finder {
        field,
        found: false,
    };
    finder.visit_block(body);
    finder.found
}
