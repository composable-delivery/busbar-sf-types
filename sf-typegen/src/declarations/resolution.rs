//! Name resolution across the files of every source, by TypeScript's scoping rule.
//!
//! [`Program::resolve`] implements the rule stated on
//! [`DeclarationSources`](super::DeclarationSources): the file's own declaration (innermost
//! namespace first), then its `import`, then a global script's declaration.

use super::model::Origin;
use super::typescript::{parse_file, Definition, Import, ParsedFile, ReExport, Scope};
use super::{additions, omissions};
use super::{DeclarationSources, GenerationError, PackageName, SourceFiles};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The index of a file in [`Program::files`].
pub(super) type FileId = usize;

/// A declaration: its file and its path there (enclosing namespaces, then its name).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct DeclarationId {
    /// The declaring file.
    pub file: FileId,
    /// The enclosing namespaces' names, then the declaration's name.
    pub path: Vec<String>,
}

impl DeclarationId {
    /// The declared name.
    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// The namespaces that enclose the declaration.
    pub fn namespace(&self) -> &[String] {
        self.path.split_last().map_or(&[], |(_, ns)| ns)
    }
}

/// What a name resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Binding {
    /// A declaration among the inputs.
    Declaration(DeclarationId),
    /// A module among the inputs, bound by `import * as`.
    Module(FileId),
    /// A declaration in a package that is not among the sources.
    Outside,
    /// Nothing the inputs declare or import.
    NotFound,
}

/// Why a name could not be resolved at all.
#[derive(Debug, Clone)]
pub(super) enum ResolveError {
    /// Two global scripts declare the name.
    Ambiguous(Vec<PathBuf>),
    /// A ready-made generation error (an import that does not resolve).
    Generation(ImportError),
}

/// An import that a source should provide but does not.
#[derive(Debug, Clone)]
pub(super) enum ImportError {
    /// The specifier resolves to no input file.
    Unresolved {
        /// The importing file.
        file: PathBuf,
        /// The specifier.
        specifier: String,
    },
    /// The imported file does not export the name.
    NotExported {
        /// The importing file.
        file: PathBuf,
        /// The specifier.
        specifier: String,
        /// The imported name.
        name: String,
    },
}

impl From<ImportError> for GenerationError {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::Unresolved { file, specifier } => {
                GenerationError::UnresolvedImport { file, specifier }
            }
            ImportError::NotExported {
                file,
                specifier,
                name,
            } => GenerationError::NotExported {
                file,
                specifier,
                name,
            },
        }
    }
}

/// One parsed input file.
#[derive(Debug)]
pub(super) struct InputFile {
    /// Its path (the source root joined with its relative path, normalized).
    pub path: PathBuf,
    /// Its contents.
    pub parsed: ParsedFile,
    /// The declarations of other files that names in this file are bound to without an
    /// `import`: consulted after the file's own declarations and its imports.
    pub bound: BTreeMap<String, DeclarationId>,
    /// The input whose types and enumerations the file holds, for a file that a merge wrote;
    /// `None` for a file of a source.
    pub merged_from: Option<MergedInput>,
}

/// An input that is merged into the program as a file of declarations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MergedInput {
    /// The schema additions.
    Additions,
    /// The omissions.
    Omissions,
}

/// A source's root, name and exports, as resolution needs them.
#[derive(Debug)]
struct SourceRoot {
    /// The place of the source among the sources, in the order they were given.
    source: usize,
    package: PackageName,
    root: PathBuf,
    exports: BTreeMap<String, PathBuf>,
}

/// Every input file of a generation, parsed, with what resolution needs.
#[derive(Debug)]
pub(super) struct Program {
    /// The files, ordered by path.
    pub files: Vec<InputFile>,
    /// The number of leading members of each type that are XML attributes rather than child
    /// elements, by the name of the type that holds them. A type may have an attribute and
    /// an element of one name, so the members are told apart by position.
    pub attributes: BTreeMap<String, usize>,
    /// The members the omissions declare as `XsiValue`, each as the name of the type that
    /// holds it and the member's name.
    pub xsi_values: BTreeSet<(String, String)>,
    /// The members that a correction of the omissions only made optional: the correction kept
    /// the type and the list shape the source declares for a member it declares required.
    /// Each is the name of the type that holds the member and the member's name.
    pub made_optional: BTreeSet<(String, String)>,
    /// The names of the types the omissions state an org deploys as members of `Settings`
    /// although the registry lists a type of the name.
    pub settings_members: BTreeSet<String>,
    by_path: BTreeMap<PathBuf, FileId>,
    roots: Vec<SourceRoot>,
}

impl Program {
    /// Reads and parses every file of every source.
    pub fn read(sources: &DeclarationSources) -> Result<Self, GenerationError> {
        let mut paths = BTreeSet::new();
        let mut roots = Vec::new();
        for source in sources {
            let root = normalize(source.root());
            match source.files() {
                SourceFiles::AllUnderRoot => collect_declaration_files(&root, &mut paths)?,
                SourceFiles::Listed(files) => {
                    paths.extend(files.iter().map(|file| normalize(&root.join(file))));
                }
            }
            roots.push(SourceRoot {
                source: roots.len(),
                package: source.package().clone(),
                exports: source
                    .exports()
                    .iter()
                    .map(|(subpath, file)| (subpath.clone(), normalize(&root.join(file))))
                    .collect(),
                root,
            });
        }
        roots.sort_by_key(|r| std::cmp::Reverse(r.package.as_str().len()));
        let files = paths
            .into_iter()
            .map(|path| {
                parse_file(&path).map(|parsed| InputFile {
                    path: path.clone(),
                    parsed,
                    bound: BTreeMap::new(),
                    merged_from: None,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let by_path = files
            .iter()
            .enumerate()
            .map(|(id, file)| (file.path.clone(), id))
            .collect();
        let mut program = Self {
            files,
            attributes: BTreeMap::new(),
            xsi_values: BTreeSet::new(),
            made_optional: BTreeSet::new(),
            settings_members: BTreeSet::new(),
            by_path,
            roots,
        };
        if let Some(additions) = sources.additions() {
            program = additions::merge(program, additions, MergedInput::Additions)?;
        }
        if let Some(omissions) = sources.omissions() {
            program = omissions::merge(program, omissions)?;
        }
        Ok(program)
    }

    /// The input that declares the types of the file `file`: the input a merge wrote the file
    /// from, else the source whose root holds the file, the one of the deepest root when
    /// several do. `None` for a file that no source's root holds.
    pub fn origin_of(&self, file: FileId) -> Option<Origin> {
        let file = self.files.get(file)?;
        match file.merged_from {
            Some(MergedInput::Additions) => return Some(Origin::Additions),
            Some(MergedInput::Omissions) => return Some(Origin::Omissions),
            None => {}
        }
        self.roots
            .iter()
            .filter(|root| file.path.starts_with(&root.root))
            .max_by_key(|root| root.root.components().count())
            .map(|root| Origin::Source(root.source))
    }

    /// Every top-level declaration of a type, in any file, named `name`.
    pub fn top_level(&self, name: &str) -> Vec<DeclarationId> {
        self.files
            .iter()
            .enumerate()
            .filter(|(_, file)| {
                file.parsed.scope.declarations.get(name).is_some_and(|d| {
                    matches!(
                        d.definition,
                        Definition::Interface { .. } | Definition::Alias { .. }
                    )
                })
            })
            .map(|(file, _)| DeclarationId {
                file,
                path: vec![name.to_owned()],
            })
            .collect()
    }

    /// The definition a declaration id names.
    pub fn definition(&self, id: &DeclarationId) -> Option<&Definition> {
        let file = self.files.get(id.file)?;
        let (name, namespace) = id.path.split_last()?;
        let mut scope: &Scope = &file.parsed.scope;
        for segment in namespace {
            match &scope.declarations.get(segment)?.definition {
                Definition::Namespace(inner) => scope = inner,
                _ => return None,
            }
        }
        scope.declarations.get(name).map(|d| &d.definition)
    }

    /// Every declaration of every file, namespace members included, in file and name order.
    pub fn declarations(&self) -> Vec<(DeclarationId, &Definition)> {
        fn walk<'p>(
            file: FileId,
            prefix: &[String],
            scope: &'p Scope,
            out: &mut Vec<(DeclarationId, &'p Definition)>,
        ) {
            for (name, declared) in &scope.declarations {
                let mut path = prefix.to_vec();
                path.push(name.clone());
                if let Definition::Namespace(inner) = &declared.definition {
                    walk(file, &path, inner, out);
                }
                out.push((DeclarationId { file, path }, &declared.definition));
            }
        }
        let mut out = Vec::new();
        for (id, file) in self.files.iter().enumerate() {
            walk(id, &[], &file.parsed.scope, &mut out);
        }
        out
    }

    /// Resolves the (possibly qualified) name `path`, written in `file` inside the namespaces
    /// `namespace`.
    pub fn resolve(
        &self,
        file: FileId,
        namespace: &[String],
        path: &[String],
    ) -> Result<Binding, ResolveError> {
        self.resolve_path(file, namespace, path, &mut BTreeSet::new())
    }

    fn resolve_path(
        &self,
        file: FileId,
        namespace: &[String],
        path: &[String],
        visiting: &mut BTreeSet<(FileId, String)>,
    ) -> Result<Binding, ResolveError> {
        let Some((first, rest)) = path.split_first() else {
            return Ok(Binding::NotFound);
        };
        let mut binding = self.resolve_first(file, namespace, first, visiting)?;
        for segment in rest {
            binding = self.member(binding, segment, visiting)?;
        }
        Ok(binding)
    }

    fn resolve_first(
        &self,
        file: FileId,
        namespace: &[String],
        name: &str,
        visiting: &mut BTreeSet<(FileId, String)>,
    ) -> Result<Binding, ResolveError> {
        let Some(input) = self.files.get(file) else {
            return Ok(Binding::NotFound);
        };
        for depth in (0..=namespace.len()).rev() {
            let mut path = namespace[..depth].to_vec();
            path.push(name.to_owned());
            let id = DeclarationId { file, path };
            if self.definition(&id).is_some() {
                return Ok(Binding::Declaration(id));
            }
        }
        if let Some(import) = input.parsed.imports.get(name) {
            if !visiting.insert((file, name.to_owned())) {
                return Ok(Binding::NotFound);
            }
            let bound = self.import(file, import, visiting);
            visiting.remove(&(file, name.to_owned()));
            return bound;
        }
        if let Some(id) = input.bound.get(name) {
            return Ok(Binding::Declaration(id.clone()));
        }
        let globals: Vec<FileId> = self
            .files
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.parsed.is_module && f.parsed.scope.declarations.contains_key(name))
            .map(|(id, _)| id)
            .collect();
        match globals.as_slice() {
            [] => Ok(Binding::NotFound),
            [one] => Ok(Binding::Declaration(DeclarationId {
                file: *one,
                path: vec![name.to_owned()],
            })),
            many => Err(ResolveError::Ambiguous(
                many.iter().map(|id| self.files[*id].path.clone()).collect(),
            )),
        }
    }

    fn import(
        &self,
        file: FileId,
        import: &Import,
        visiting: &mut BTreeSet<(FileId, String)>,
    ) -> Result<Binding, ResolveError> {
        match import {
            Import::Named {
                specifier,
                imported,
            } => match self.module(file, specifier)? {
                None => Ok(Binding::Outside),
                Some(target) => match self.exported(target, imported, visiting)? {
                    Some(binding) => Ok(binding),
                    None => Err(ResolveError::Generation(ImportError::NotExported {
                        file: self.files[file].path.clone(),
                        specifier: specifier.clone(),
                        name: imported.clone(),
                    })),
                },
            },
            Import::Namespace { specifier } => Ok(self
                .module(file, specifier)?
                .map_or(Binding::Outside, Binding::Module)),
            Import::Alias(path) => self.resolve_path(file, &[], path, visiting),
        }
    }

    fn member(
        &self,
        binding: Binding,
        segment: &str,
        visiting: &mut BTreeSet<(FileId, String)>,
    ) -> Result<Binding, ResolveError> {
        match binding {
            Binding::Declaration(id) => match self.definition(&id) {
                Some(Definition::Namespace(scope)) if scope.declarations.contains_key(segment) => {
                    let mut path = id.path;
                    path.push(segment.to_owned());
                    Ok(Binding::Declaration(DeclarationId {
                        file: id.file,
                        path,
                    }))
                }
                _ => Ok(Binding::NotFound),
            },
            Binding::Module(file) => Ok(self
                .exported(file, segment, visiting)?
                .unwrap_or(Binding::NotFound)),
            other @ (Binding::Outside | Binding::NotFound) => Ok(other),
        }
    }

    /// What `file` exports as `name`: `None` when it exports nothing by that name.
    fn exported(
        &self,
        file: FileId,
        name: &str,
        visiting: &mut BTreeSet<(FileId, String)>,
    ) -> Result<Option<Binding>, ResolveError> {
        let Some(input) = self.files.get(file) else {
            return Ok(None);
        };
        if input
            .parsed
            .scope
            .declarations
            .get(name)
            .is_some_and(|d| d.exported)
        {
            return Ok(Some(Binding::Declaration(DeclarationId {
                file,
                path: vec![name.to_owned()],
            })));
        }
        let key = (file, format!("export {name}"));
        if !visiting.insert(key.clone()) {
            return Ok(None);
        }
        let mut found = None;
        let mut outside_star = false;
        for reexport in &input.parsed.reexports {
            match reexport {
                ReExport::Local { local, exported } if exported == name => {
                    found = Some(self.resolve_first(file, &[], local, visiting)?);
                }
                ReExport::Named {
                    specifier,
                    local,
                    exported,
                } if exported == name => {
                    found = Some(match self.module(file, specifier)? {
                        None => Binding::Outside,
                        Some(target) => self
                            .exported(target, local, visiting)?
                            .unwrap_or(Binding::NotFound),
                    });
                }
                ReExport::Star { specifier } => match self.module(file, specifier)? {
                    None => outside_star = true,
                    Some(target) => found = self.exported(target, name, visiting)?,
                },
                _ => {}
            }
            if found.is_some() {
                break;
            }
        }
        visiting.remove(&key);
        Ok(found.or(outside_star.then_some(Binding::Outside)))
    }

    /// The input file a module specifier in `file` names, or `None` when it names a module
    /// outside every source.
    fn module(&self, file: FileId, specifier: &str) -> Result<Option<FileId>, ResolveError> {
        let unresolved = || {
            ResolveError::Generation(ImportError::Unresolved {
                file: self.files[file].path.clone(),
                specifier: specifier.to_owned(),
            })
        };
        if specifier.starts_with("./") || specifier.starts_with("../") {
            let directory = self.files[file].path.parent().unwrap_or(Path::new(""));
            let base = normalize(&directory.join(specifier));
            if !self.roots.iter().any(|r| base.starts_with(&r.root)) {
                return Ok(None);
            }
            return self.lookup(&base).map(Some).ok_or_else(unresolved);
        }
        for source in &self.roots {
            let name = source.package.as_str();
            let subpath = if specifier == name {
                ""
            } else if let Some(rest) = specifier
                .strip_prefix(name)
                .and_then(|r| r.strip_prefix('/'))
            {
                rest
            } else {
                continue;
            };
            if let Some(exported) = source.exports.get(subpath) {
                return self
                    .by_path
                    .get(exported)
                    .copied()
                    .map(Some)
                    .ok_or_else(unresolved);
            }
            let base = normalize(&source.root.join(subpath));
            return self.lookup(&base).map(Some).ok_or_else(unresolved);
        }
        Ok(None)
    }

    /// TypeScript's file lookup for a module path without extension.
    fn lookup(&self, base: &Path) -> Option<FileId> {
        let with = |suffix: &str| {
            let mut text: OsString = base.as_os_str().to_owned();
            text.push(suffix);
            PathBuf::from(text)
        };
        let stem = base
            .to_str()
            .and_then(|t| t.strip_suffix(".js"))
            .map(PathBuf::from);
        let mut candidates = vec![base.to_path_buf()];
        if let Some(stem) = &stem {
            for suffix in [".ts", ".d.ts"] {
                let mut text: OsString = stem.as_os_str().to_owned();
                text.push(suffix);
                candidates.push(PathBuf::from(text));
            }
        }
        candidates.extend([
            with(".ts"),
            with(".d.ts"),
            base.join("index.ts"),
            base.join("index.d.ts"),
        ]);
        candidates
            .iter()
            .find_map(|candidate| self.by_path.get(candidate).copied())
    }
}

/// Adds every `.ts` and `.d.ts` file under `root` to `paths`.
fn collect_declaration_files(
    root: &Path,
    paths: &mut BTreeSet<PathBuf>,
) -> Result<(), GenerationError> {
    let io = |source| GenerationError::Io {
        path: root.to_path_buf(),
        source,
    };
    for entry in fs::read_dir(root).map_err(io)? {
        let path = entry.map_err(io)?.path();
        if path.is_dir() {
            collect_declaration_files(&path, paths)?;
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".ts"))
        {
            paths.insert(normalize(&path));
        }
    }
    Ok(())
}

/// `path` with `.` and `..` components removed lexically.
pub(super) fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
