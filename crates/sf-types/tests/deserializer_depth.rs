//! The deserializer's recursion limit is enough because no type it can reach nests a structure
//! inside an open element that already counts as one.
//!
//! `traits::deserialize_unchecked` sets quick-xml's recursion limit to the smaller of
//! `Limits::max_depth` and `UNDECLARED_MAX_DEPTH`, so the number of elements a scanned text may
//! have open and the number the deserializer follows on the call stack are both bounded. That is
//! enough only if, while one element is
//! being read, the deserializer's depth counter has gone up for it at most once. The counter
//! (`Deserializer::depth` in quick-xml 0.42, compared with `max_depth`) goes up in exactly two
//! places:
//!
//! - `ElementMapAccess::new`, which every structure, map, `deserialize_any` of an element and
//!   struct variant reaches, once for the element it reads.
//! - `Deserializer::deserialize_enum`, which reads an enum from the element whose name is the
//!   variant. The element then belongs to the enum, and a variant that holds a value reads that
//!   same element again as a structure through `ElementMapAccess::new`, so the one element
//!   counts twice. An enum that is a field takes `MapValueDeserializer::deserialize_enum`
//!   instead, which reads the text of the element and does not count. A unit variant reads no
//!   structure and counts once.
//!
//! The first test reads the sources of this crate as parsed items, finds every type that a
//! [`MetadataType`](busbar_sf_types::component::MetadataType) holds, directly or through its
//! fields, resolving each type's path through the `mod` and `use` items it is written under, and
//! fails for any of these, each of which makes the count of nested structures depend on
//! something other than the open elements:
//!
//! - an enum with a variant that holds a value, a tuple variant or a struct variant;
//! - a field or variant named `$value`, which hands the children of an element to one field;
//! - `#[serde(flatten)]`, which reads one element's fields through a second structure;
//! - `#[serde(untagged)]`, `tag` or `content`, which read a value through a buffered copy and
//!   several candidate structures;
//! - `deserialize_with` or `with` naming a function that is not in `AUDITED_FUNCTIONS`, whose
//!   own reads are not visible here;
//! - a field that an `impl FromMap` reads through a type that is not in `AUDITED_READERS`;
//! - an `impl Deserialize` written by hand, unless its `deserialize` is one call to a function
//!   of `AUDITED_FUNCTIONS`, which then reads the type in place of its fields and variants, or
//!   one call to `STRUCT_READER`, which reads the type as a struct of its fields;
//! - a field of a type that this crate does not define and `AUDITED_EXTERNAL_TYPES` does not
//!   name.
//!
//! `from` and `try_from` are followed: the type they name is read in place of the type that
//! carries them. The other tests run the analysis over small inline sources, so that each of the
//! shapes above is shown to be reported, and run quick-xml itself to show that the counter
//! behaves as described.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Attribute, Expr, ExprLit, Fields, Item, Lit, Meta, Token, Type, UseTree};

/// The functions that `deserialize_with` may name, or that a hand-written `impl Deserialize` may
/// consist of one call to. Each reads a scalar, a unit enum or a string, or reads one structure
/// at the element it is given, and so counts that element once. `declared_enum::deserialize`
/// asks the deserializer for a string only, as the last test shows.
const AUDITED_FUNCTIONS: &[&str] = &["crate::declared_enum::deserialize"];

/// The function that `deserialize_with` names to read a field through a type, as
/// `crate::struct_reader::deserialize_as::<Reader, _, _>`. It reads what `Reader` reads, so
/// `Reader` is one of [`AUDITED_READERS`].
const READER_FUNCTION: &str = "crate::struct_reader::deserialize_as";

/// The function that a generated `impl Deserialize` is one call to. It asks the deserializer for
/// a struct and reads the entries of the map it gives through the `impl FromMap` of the type, so
/// the type is read as a struct whose fields are its own fields, as serde's derived
/// implementation reads it: the walk follows the fields of the definition.
const STRUCT_READER: &str = "crate::struct_reader::deserialize";

/// The types a field of a generated struct may be read through, in `read_single_as::<Reader, _, _>`
/// or `append_as::<Reader, _, _>` in the `impl FromMap` of the struct, in place of the type's own
/// `Deserialize`. Each reads a scalar, a unit enum or a string from the element it is given, or a
/// list of them from adjacent elements of one name, and so counts no element but that one.
const AUDITED_READERS: &[&str] = &[
    "crate::empty_element::NoneIfEmpty",
    "crate::enum_list::EnumText",
    "crate::xsi_value_reader::SomeXsiValue",
];

/// The types that a field may have without this crate defining them. Each is a wrapper that
/// forwards to its argument, or reads from the text of one element and opens no structure.
/// `Value` is `serde_json::Value`, which reads through `deserialize_any`: an element with
/// children is a map and counts once, as the last test shows.
const AUDITED_EXTERNAL_TYPES: &[&str] = &[
    "Option", "Vec", "Box", "String", "bool", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64",
    "f32", "f64", "Decimal", "Value",
];

/// The names of the modules a path passes through, from the crate root.
type ModulePath = Vec<String>;

/// A type definition found in a source file.
struct Definition {
    file: String,
    item: Item,
}

/// Where a path written in a module points.
#[derive(Debug, PartialEq)]
enum Target {
    /// A type this crate defines, by the key `module::Name`.
    Defined(String),
    /// A type of another crate or of the prelude, by its name.
    External(String),
}

/// A path as written, with the module it is written in.
#[derive(Clone)]
struct Written {
    module: ModulePath,
    segments: Vec<String>,
}

/// What the sources define, import and implement.
#[derive(Default)]
struct Sources {
    definitions: BTreeMap<String, Vec<Definition>>,
    modules: BTreeSet<ModulePath>,
    /// Per module, the names its `use` items introduce and the paths they stand for.
    imports: BTreeMap<ModulePath, BTreeMap<String, Vec<String>>>,
    /// Per module, the paths its glob imports bring in.
    globs: BTreeMap<ModulePath, Vec<Vec<String>>>,
    components: Vec<Written>,
    hand_written: Vec<Written>,
    /// The types whose hand-written `impl Deserialize` is one call to a function of
    /// [`AUDITED_FUNCTIONS`], which reads the type in place of its fields and variants.
    read_by_audited_function: Vec<Written>,
    /// Every type a field is read through in an `impl FromMap`, with the type that has the
    /// field.
    readers: Vec<(Written, String)>,
}

/// The path of the function that the `deserialize` function of `implementation` is one call to,
/// with the deserializer as its only argument.
fn one_call_of(implementation: &syn::ItemImpl) -> Option<String> {
    implementation.items.iter().find_map(|item| {
        let syn::ImplItem::Fn(function) = item else {
            return None;
        };
        if function.sig.ident != "deserialize" {
            return None;
        }
        let [syn::Stmt::Expr(Expr::Call(call), None)] = function.block.stmts.as_slice() else {
            return None;
        };
        let Expr::Path(callee) = &*call.func else {
            return None;
        };
        let path: Vec<String> = callee
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        (call.args.len() == 1).then(|| path.join("::"))
    })
}

/// The types named as the first type argument of every call of `read_single_as` or `append_as`
/// in an `impl`.
#[derive(Default)]
struct ReadersIn(Vec<String>);

impl<'ast> Visit<'ast> for ReadersIn {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Expr::Path(callee) = &*call.func {
            if let Some(last) = callee.path.segments.last() {
                if last.ident == "read_single_as" || last.ident == "append_as" {
                    let reader = match &last.arguments {
                        syn::PathArguments::AngleBracketed(arguments) => {
                            arguments.args.iter().find_map(|argument| match argument {
                                syn::GenericArgument::Type(ty) => {
                                    segments_of(ty).map(|s| s.join("::"))
                                }
                                _ => None,
                            })
                        }
                        _ => None,
                    };
                    self.0.push(reader.unwrap_or_default());
                }
            }
        }
        syn::visit::visit_expr_call(self, call);
    }
}

/// The key of the item `name` of `module`.
fn key(module: &[String], name: &str) -> String {
    module
        .iter()
        .map(String::as_str)
        .chain([name])
        .collect::<Vec<_>>()
        .join("::")
}

/// The path of the module that holds the items of the file `relative`, from `src`.
fn module_of(relative: &Path) -> ModulePath {
    let mut module: ModulePath = relative
        .with_extension("")
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    if matches!(module.last().map(String::as_str), Some("mod" | "lib")) {
        module.pop();
    }
    module
}

/// The path segments of the type `ty`, if it is a path.
fn segments_of(ty: &Type) -> Option<Vec<String>> {
    match ty {
        Type::Path(path) => Some(
            path.path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect(),
        ),
        _ => None,
    }
}

/// The names that the `use` tree `tree` introduces under `prefix`; a glob has no name.
fn flatten(tree: &UseTree, prefix: &mut Vec<String>, out: &mut Vec<(Option<String>, Vec<String>)>) {
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            flatten(&path.tree, prefix, out);
            prefix.pop();
        }
        UseTree::Name(name) if name.ident == "self" => {
            out.push((prefix.last().cloned(), prefix.clone()));
        }
        UseTree::Name(name) => {
            let mut path = prefix.clone();
            path.push(name.ident.to_string());
            out.push((Some(name.ident.to_string()), path));
        }
        UseTree::Rename(rename) => {
            let mut path = prefix.clone();
            if rename.ident != "self" {
                path.push(rename.ident.to_string());
            }
            out.push((Some(rename.rename.to_string()), path));
        }
        UseTree::Glob(_) => out.push((None, prefix.clone())),
        UseTree::Group(group) => {
            for item in &group.items {
                flatten(item, prefix, out);
            }
        }
    }
}

impl Sources {
    /// Parses `text`, which is the file `file` and holds the items of `module`.
    fn add(&mut self, file: &str, module: &[String], text: &str) {
        let parsed = syn::parse_file(text)
            .unwrap_or_else(|error| panic!("{file} is not Rust source: {error}"));
        self.modules.insert(module.to_vec());
        self.add_items(file, module, parsed.items);
    }

    fn add_items(&mut self, file: &str, module: &[String], items: Vec<Item>) {
        for item in items {
            match &item {
                Item::Struct(definition) => {
                    self.define(file, module, &definition.ident, item.clone());
                }
                Item::Enum(definition) => {
                    self.define(file, module, &definition.ident, item.clone());
                }
                Item::Type(definition) => {
                    self.define(file, module, &definition.ident, item.clone());
                }
                Item::Mod(declared) => {
                    let mut inner_module = module.to_vec();
                    inner_module.push(declared.ident.to_string());
                    self.modules.insert(inner_module.clone());
                    if let Some((_, inner)) = &declared.content {
                        self.add_items(file, &inner_module, inner.clone());
                    }
                }
                Item::Use(import) => {
                    let mut names = Vec::new();
                    flatten(&import.tree, &mut Vec::new(), &mut names);
                    for (name, path) in names {
                        match name {
                            Some(name) => {
                                self.imports
                                    .entry(module.to_vec())
                                    .or_default()
                                    .insert(name, path);
                            }
                            None => self.globs.entry(module.to_vec()).or_default().push(path),
                        }
                    }
                }
                Item::Impl(implementation) => {
                    let Some((trait_path, _)) = &implementation.trait_ else {
                        continue;
                    };
                    let Some(segments) = segments_of(&implementation.self_ty) else {
                        continue;
                    };
                    let written = Written {
                        module: module.to_vec(),
                        segments,
                    };
                    match trait_path.segments.last().map(|s| s.ident.to_string()) {
                        Some(t) if t == "MetadataType" => self.components.push(written),
                        Some(t) if t == "Deserialize" => match one_call_of(implementation) {
                            // Read as a struct: the fields of the definition are followed.
                            Some(path) if path == STRUCT_READER => {}
                            Some(path) if AUDITED_FUNCTIONS.contains(&path.as_str()) => {
                                self.read_by_audited_function.push(written);
                            }
                            _ => self.hand_written.push(written),
                        },
                        Some(t) if t == "FromMap" => {
                            let mut readers = ReadersIn::default();
                            readers.visit_item_impl(implementation);
                            self.readers
                                .extend(readers.0.into_iter().map(|path| (written.clone(), path)));
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn define(&mut self, file: &str, module: &[String], name: &syn::Ident, item: Item) {
        self.definitions
            .entry(key(module, &name.to_string()))
            .or_default()
            .push(Definition {
                file: file.to_owned(),
                item,
            });
    }

    /// Adds every `.rs` file under `directory`, as the module its path under `base` names.
    fn add_directory(&mut self, base: &Path, directory: &Path) {
        let mut entries: Vec<PathBuf> = fs::read_dir(directory)
            .unwrap_or_else(|error| panic!("{} is not readable: {error}", directory.display()))
            .map(|entry| entry.expect("a directory entry is readable").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                self.add_directory(base, &path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("{} is not readable: {error}", path.display()));
                let relative = path.strip_prefix(base).unwrap_or(&path);
                self.add(&relative.display().to_string(), &module_of(relative), &text);
            }
        }
    }

    /// Whether the crate has a module or a type at `path`.
    fn knows(&self, path: &[String]) -> bool {
        self.modules.contains(path)
            || path
                .split_last()
                .is_some_and(|(name, module)| self.definitions.contains_key(&key(module, name)))
    }

    /// The path `segments` names when written in `module`, if it starts with `crate`, `self` or
    /// `super`, from the crate root.
    fn absolute(module: &[String], segments: &[String]) -> Option<Vec<String>> {
        let (first, rest) = segments.split_first()?;
        match first.as_str() {
            "crate" => Some(rest.to_vec()),
            "self" => Some(module.iter().chain(rest).cloned().collect()),
            "super" => {
                let mut path = module.to_vec();
                path.pop();
                let mut rest = rest;
                while let Some((next, after)) = rest.split_first() {
                    if next != "super" {
                        break;
                    }
                    path.pop();
                    rest = after;
                }
                path.extend_from_slice(rest);
                Some(path)
            }
            _ => None,
        }
    }

    /// Where `segments`, written in `module`, points.
    fn resolve(&self, module: &[String], segments: &[String]) -> Target {
        self.resolve_within(module, segments, 0)
    }

    fn resolve_within(&self, module: &[String], segments: &[String], depth: usize) -> Target {
        let name = segments.last().cloned().unwrap_or_default();
        // Re-exports can name each other in a cycle; a path that needs more steps is not a type.
        if depth > 16 {
            return Target::External(name);
        }
        if let Some(path) = Self::absolute(module, segments) {
            return self.lookup(&path, depth);
        }
        let (first, rest) = segments.split_first().expect("a path has a segment");
        if let Some(target) = self.imports.get(module).and_then(|names| names.get(first)) {
            let mut path = target.clone();
            path.extend_from_slice(rest);
            if let Some(path) = Self::absolute(module, &path) {
                return self.lookup(&path, depth);
            }
            let local: Vec<String> = module.iter().chain(&path).cloned().collect();
            let first_local: Vec<String> = module.iter().chain(path.first()).cloned().collect();
            return if self.knows(&first_local) {
                self.lookup(&local, depth)
            } else {
                Target::External(name)
            };
        }
        let local: Vec<String> = module.iter().chain(segments).cloned().collect();
        let first_local: Vec<String> = module.iter().chain([first]).cloned().collect();
        if self.knows(&first_local) {
            return self.lookup(&local, depth);
        }
        for glob in self.globs.get(module).into_iter().flatten() {
            let Some(base) = Self::absolute(module, glob) else {
                continue;
            };
            let candidate: Vec<String> = base.iter().chain(segments).cloned().collect();
            if let found @ Target::Defined(_) = self.lookup(&candidate, depth) {
                return found;
            }
        }
        Target::External(name)
    }

    /// The type at the absolute `path`, following a re-export of it.
    fn lookup(&self, path: &[String], depth: usize) -> Target {
        let Some((name, module)) = path.split_last() else {
            return Target::External(String::new());
        };
        if self.definitions.contains_key(&key(module, name)) {
            return Target::Defined(key(module, name));
        }
        if self
            .imports
            .get(module)
            .is_some_and(|names| names.contains_key(name))
        {
            return self.resolve_within(module, std::slice::from_ref(name), depth + 1);
        }
        for glob in self.globs.get(module).into_iter().flatten() {
            let Some(base) = Self::absolute(module, glob) else {
                continue;
            };
            let candidate: Vec<String> = base.iter().chain([name]).cloned().collect();
            if let found @ Target::Defined(_) = self.lookup(&candidate, depth + 1) {
                return found;
            }
        }
        Target::External(name.clone())
    }
}

/// The path of every type in the types it visits, including those in generic arguments.
#[derive(Default)]
struct PathsIn(Vec<Vec<String>>);

impl<'ast> Visit<'ast> for PathsIn {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.0
            .push(path.segments.iter().map(|s| s.ident.to_string()).collect());
        syn::visit::visit_path(self, path);
    }
}

/// The options of every `#[serde(...)]` attribute in `attributes`.
fn serde_options(attributes: &[Attribute]) -> Vec<Meta> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("serde"))
        .flat_map(|attribute| {
            attribute
                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                .expect("a serde attribute is a list of options")
        })
        .collect()
}

/// The string a `name = "string"` option holds.
fn string_value(meta: &Meta) -> Option<String> {
    let Meta::NameValue(pair) = meta else {
        return None;
    };
    match &pair.value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

/// Whether `function` is [`READER_FUNCTION`] with one of [`AUDITED_READERS`] as its first type
/// argument.
fn reads_through_audited(function: &str) -> bool {
    let Ok(path) = syn::parse_str::<syn::ExprPath>(function) else {
        return false;
    };
    let named: Vec<String> = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let Some(syn::PathArguments::AngleBracketed(arguments)) =
        path.path.segments.last().map(|last| &last.arguments)
    else {
        return false;
    };
    let reader = arguments.args.iter().find_map(|argument| match argument {
        syn::GenericArgument::Type(ty) => segments_of(ty).map(|segments| segments.join("::")),
        _ => None,
    });
    named.join("::") == READER_FUNCTION
        && reader.is_some_and(|reader| AUDITED_READERS.contains(&reader.as_str()))
}

/// What one `#[serde(...)]` option reaches: a shape to report, or a type to read as well.
fn judge_option(meta: &Meta, reported: &mut Vec<String>, followed: &mut Vec<Type>) {
    let name = meta
        .path()
        .get_ident()
        .map(ToString::to_string)
        .unwrap_or_default();
    match name.as_str() {
        "flatten" | "untagged" | "tag" | "content" => {
            reported.push(format!("#[serde({name})]"));
        }
        "rename" | "alias" if string_value(meta).is_some_and(|text| text == "$value") => {
            reported.push(format!("a `$value` {name}"));
        }
        "with" | "deserialize_with" => {
            let function = string_value(meta).unwrap_or_default();
            if !AUDITED_FUNCTIONS.contains(&function.as_str()) && !reads_through_audited(&function)
            {
                reported.push(format!("{name} = \"{function}\", which is not audited"));
            }
        }
        "from" | "try_from" => {
            let source = string_value(meta).unwrap_or_default();
            match syn::parse_str::<Type>(&source) {
                Ok(ty) => followed.push(ty),
                Err(_) => reported.push(format!("{name} = \"{source}\", which is not a type")),
            }
        }
        _ => {}
    }
}

/// Judges every option of every `#[serde(...)]` attribute in `attributes`.
fn judge_options(attributes: &[Attribute], reported: &mut Vec<String>, followed: &mut Vec<Type>) {
    for meta in serde_options(attributes) {
        judge_option(&meta, reported, followed);
    }
}

/// The shapes `definition` has that the recursion limit does not allow, the types it reads, and
/// the names of its type parameters.
fn examine(definition: &Item) -> (Vec<String>, Vec<Type>, BTreeSet<String>) {
    let mut reported = Vec::new();
    let mut followed = Vec::new();
    let mut parameters = BTreeSet::new();
    let attributes: &[Attribute] = match definition {
        Item::Struct(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        _ => &[],
    };
    judge_options(attributes, &mut reported, &mut followed);
    if !followed.is_empty() {
        // `from` or `try_from`: the type that carries them is read as the type they name, and
        // its own fields and variants are not read.
        return (reported, followed, parameters);
    }
    match definition {
        Item::Struct(item) => {
            parameters.extend(item.generics.type_params().map(|p| p.ident.to_string()));
            for field in &item.fields {
                judge_options(&field.attrs, &mut reported, &mut followed);
                followed.push(field.ty.clone());
            }
        }
        Item::Enum(item) => {
            parameters.extend(item.generics.type_params().map(|p| p.ident.to_string()));
            for variant in &item.variants {
                judge_options(&variant.attrs, &mut reported, &mut followed);
                if !matches!(variant.fields, Fields::Unit) {
                    reported.push(format!("the variant `{}` holds a value", variant.ident));
                }
                for field in &variant.fields {
                    judge_options(&field.attrs, &mut reported, &mut followed);
                    followed.push(field.ty.clone());
                }
            }
        }
        Item::Type(item) => {
            parameters.extend(item.generics.type_params().map(|p| p.ident.to_string()));
            followed.push((*item.ty).clone());
        }
        _ => {}
    }
    (reported, followed, parameters)
}

/// The module that holds the item with the key `key`.
fn module_of_key(key: &str) -> ModulePath {
    let mut parts: Vec<String> = key.split("::").map(str::to_owned).collect();
    parts.pop();
    parts
}

/// The name of the item with the key `key`.
fn name_of_key(key: &str) -> &str {
    key.rsplit("::").next().unwrap_or(key)
}

/// Everything in `sources` that breaks the one count per open element, one line each, for the
/// types that a [`MetadataType`](busbar_sf_types::component::MetadataType) reaches, and the keys
/// of the types reached.
fn violations(sources: &Sources) -> (Vec<String>, BTreeSet<String>) {
    let mut found = Vec::new();
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let defined = |written: &[Written]| -> BTreeSet<String> {
        written
            .iter()
            .filter_map(
                |written| match sources.resolve(&written.module, &written.segments) {
                    Target::Defined(key) => Some(key),
                    Target::External(_) => None,
                },
            )
            .collect()
    };
    let hand_written = defined(&sources.hand_written);
    let read_by_audited_function = defined(&sources.read_by_audited_function);
    let mut readers_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (written, reader) in &sources.readers {
        if let Target::Defined(key) = sources.resolve(&written.module, &written.segments) {
            readers_of.entry(key).or_default().push(reader);
        }
    }
    let mut queue: VecDeque<(Target, String)> = sources
        .components
        .iter()
        .map(|written| {
            (
                sources.resolve(&written.module, &written.segments),
                "an `impl MetadataType`".to_owned(),
            )
        })
        .collect();
    while let Some((target, from)) = queue.pop_front() {
        let key = match target {
            Target::Defined(key) => key,
            Target::External(name) => {
                if !AUDITED_EXTERNAL_TYPES.contains(&name.as_str()) {
                    found.push(format!(
                        "`{name}`, read by {from}, is not defined in this crate and is not an audited external type"
                    ));
                }
                continue;
            }
        };
        if !reached.insert(key.clone()) {
            continue;
        }
        let name = name_of_key(&key);
        if hand_written.contains(&key) {
            found.push(format!(
                "`{name}` has an `impl Deserialize` written by hand"
            ));
        }
        for reader in readers_of.get(&key).into_iter().flatten() {
            if !AUDITED_READERS.contains(reader) {
                found.push(format!(
                    "`{name}` reads a field through `{reader}`, which is not audited"
                ));
            }
        }
        if read_by_audited_function.contains(&key) && !hand_written.contains(&key) {
            // The audited function reads the type; its fields and variants are not read.
            continue;
        }
        let module = module_of_key(&key);
        for definition in &sources.definitions[&key] {
            let (reported, followed, parameters) = examine(&definition.item);
            for shape in reported {
                found.push(format!("`{name}` ({}): {shape}", definition.file));
            }
            let mut paths = PathsIn::default();
            for ty in &followed {
                paths.visit_type(ty);
            }
            for path in paths.0 {
                if path.len() == 1 && (parameters.contains(&path[0]) || path[0] == "Self") {
                    continue;
                }
                queue.push_back((sources.resolve(&module, &path), format!("`{name}`")));
            }
        }
    }
    found.sort();
    found.dedup();
    (found, reached)
}

/// Sources of one file, `inline.rs`, in the crate root.
fn sources_of(text: &str) -> Sources {
    let mut sources = Sources::default();
    sources.add("inline.rs", &[], text);
    sources
}

fn reported(text: &str) -> Vec<String> {
    violations(&sources_of(text)).0
}

#[test]
fn every_type_a_component_reaches_counts_each_open_element_once() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Sources::default();
    sources.add_directory(&source, &source);
    let (found, reached) = violations(&sources);
    assert!(
        sources.components.len() > 500,
        "the walk found only {} component types",
        sources.components.len()
    );
    for known in ["CustomObject", "Flow", "ApexClass", "XsiValue"] {
        assert!(
            reached.iter().any(|key| name_of_key(key) == known),
            "the walk did not reach `{known}`; it reached {} types",
            reached.len()
        );
    }
    assert!(
        found.is_empty(),
        "a type reachable by the deserializer can count one open element more than once, so \
         `Limits::max_depth` no longer bounds its nesting:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_struct_of_structs_and_unit_enums_is_accepted() {
    let found = reported(
        r#"
        impl MetadataType for Outer {}
        #[derive(Deserialize)]
        struct Outer {
            inner: Option<Box<Inner>>,
            many: Vec<Inner>,
            kind: Kind,
            text: String,
            #[serde(rename = "@attr", deserialize_with = "crate::declared_enum::deserialize")]
            count: Option<u32>,
        }
        #[derive(Deserialize)]
        struct Inner { back: Option<Box<Outer>>, alias: Name }
        type Name = String;
        #[derive(Deserialize)]
        enum Kind { A, #[serde(rename = "b")] B }
        "#,
    );
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn an_enum_variant_that_holds_a_value_is_reported() {
    for variant in ["V(String)", "V(Inner)", "V { x: String }"] {
        let found = reported(&format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ kind: Kind }}
             struct Inner {{}}
             enum Kind {{ Unit, {variant} }}"
        ));
        assert_eq!(
            found,
            ["`Kind` (inline.rs): the variant `V` holds a value"],
            "{variant}"
        );
    }
}

#[test]
fn a_value_field_is_reported() {
    for attribute in ["rename = \"$value\"", "alias = \"$value\""] {
        let found = reported(&format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ #[serde({attribute})] children: Vec<Inner> }}
             struct Inner {{}}"
        ));
        assert_eq!(found.len(), 1, "{attribute}: {found:?}");
        assert!(found[0].contains("`$value`"), "{attribute}: {found:?}");
    }
}

#[test]
fn a_flattened_field_is_reported() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer { #[serde(flatten)] rest: Inner }
         struct Inner {}",
    );
    assert_eq!(found, ["`Outer` (inline.rs): #[serde(flatten)]"]);
}

#[test]
fn an_untagged_tagged_or_adjacently_tagged_enum_is_reported() {
    for attribute in ["untagged", "tag = \"t\"", "tag = \"t\", content = \"c\""] {
        let found = reported(&format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ kind: Kind }}
             #[serde({attribute})]
             enum Kind {{ A }}"
        ));
        assert!(!found.is_empty(), "{attribute}");
        assert!(
            found
                .iter()
                .all(|line| line.starts_with("`Kind` (inline.rs): #[serde(")),
            "{attribute}: {found:?}"
        );
    }
}

#[test]
fn a_function_that_is_not_audited_is_reported() {
    for option in ["deserialize_with", "with"] {
        let found = reported(&format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ #[serde({option} = \"crate::elsewhere::read\")] x: u32 }}"
        ));
        assert_eq!(
            found,
            [format!(
                "`Outer` (inline.rs): {option} = \"crate::elsewhere::read\", which is not audited"
            )]
        );
    }
}

/// A field read through `deserialize_as` is accepted only for an audited reader.
#[test]
fn a_reader_named_in_deserialize_with_is_audited() {
    let found = |reader: &str| {
        reported(&format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{
                 #[serde(deserialize_with = \"crate::struct_reader::deserialize_as::<{reader}, _, _>\")]
                 x: Option<u32>,
             }}"
        ))
    };
    assert_eq!(found("crate::empty_element::NoneIfEmpty"), [""; 0]);
    assert_eq!(
        found("crate::elsewhere::Reader"),
        ["`Outer` (inline.rs): deserialize_with = \"crate::struct_reader::deserialize_as::<crate::elsewhere::Reader, _, _>\", which is not audited"]
    );
}

#[test]
fn an_implementation_written_by_hand_is_reported() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer { inner: Inner }
         struct Inner {}
         impl<'de> Deserialize<'de> for Inner {}",
    );
    assert_eq!(found, ["`Inner` has an `impl Deserialize` written by hand"]);
}

/// An `impl Deserialize` that is one call to an audited function reads the type through that
/// function, so a variant that holds a value is not read; any other body is reported, and the
/// variant with it.
#[test]
fn an_implementation_that_calls_one_audited_function_is_accepted_and_no_other() {
    let implementation = |body: &str| {
        format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ kind: Kind }}
             enum Kind {{ A, B(String) }}
             impl<'de> Deserialize<'de> for Kind {{
                 fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{
                     {body}
                 }}
             }}"
        )
    };
    assert_eq!(
        reported(&implementation(
            "crate::declared_enum::deserialize(deserializer)"
        )),
        Vec::<String>::new()
    );
    let expected = [
        "`Kind` (inline.rs): the variant `B` holds a value",
        "`Kind` has an `impl Deserialize` written by hand",
    ];
    for body in [
        "crate::elsewhere::read(deserializer)",
        "let kind = crate::declared_enum::deserialize(deserializer); kind",
        "crate::declared_enum::deserialize(deserializer, 1)",
    ] {
        assert_eq!(reported(&implementation(body)), expected, "{body}");
    }
}

/// An `impl Deserialize` that is one call to `STRUCT_READER` reads the type as a struct, so the
/// fields of its definition are followed, as they are for a derived implementation.
#[test]
fn an_implementation_that_calls_the_struct_reader_reads_the_fields_of_the_struct() {
    let implementation = |body: &str, kind: &str| {
        format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ kind: Kind }}
             {kind}
             impl<'de> Deserialize<'de> for Outer {{
                 fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{
                     {body}
                 }}
             }}"
        )
    };
    let reads_struct = "crate::struct_reader::deserialize(deserializer)";
    assert_eq!(
        reported(&implementation(reads_struct, "enum Kind { A, B }")),
        Vec::<String>::new()
    );
    assert_eq!(
        reported(&implementation(reads_struct, "enum Kind { A, B(String) }")),
        ["`Kind` (inline.rs): the variant `B` holds a value"]
    );
    assert_eq!(
        reported(&implementation(
            "crate::elsewhere::read(deserializer)",
            "enum Kind { A, B }"
        )),
        ["`Outer` has an `impl Deserialize` written by hand"]
    );
}

/// The types an `impl FromMap` reads a field through are audited.
#[test]
fn a_reader_that_is_not_audited_is_reported() {
    let source = |single_reader: &str, list_reader: &str| {
        format!(
            "impl MetadataType for Outer {{}}
             struct Outer {{ count: Option<u32>, items: Vec<String> }}
             impl<'de> FromMap<'de> for Outer {{
                 fn from_map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {{
                     read_single_as::<{single_reader}, _, _>(&mut slot_count, \"count\", &mut map)?;
                     read_single_as(&mut slot_other, \"other\", &mut map)?;
                     append_as::<{list_reader}, _, _>(&mut slot_items, &mut map)?;
                 }}
             }}"
        )
    };
    assert_eq!(
        reported(&source(
            "crate::empty_element::NoneIfEmpty",
            "crate::enum_list::EnumText"
        )),
        ["`Outer` reads a field through ``, which is not audited"]
    );
    assert_eq!(
        reported(&source(
            "crate::elsewhere::Reader",
            "crate::elsewhere::ListReader"
        )),
        [
            "`Outer` reads a field through ``, which is not audited",
            "`Outer` reads a field through `crate::elsewhere::ListReader`, which is not audited",
            "`Outer` reads a field through `crate::elsewhere::Reader`, which is not audited",
        ]
    );
}

#[test]
fn a_type_that_is_neither_defined_nor_audited_is_reported() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer { map: std::collections::HashMap<String, u32> }",
    );
    assert_eq!(
        found,
        ["`HashMap`, read by `Outer`, is not defined in this crate and is not an audited external type"]
    );
}

#[test]
fn a_type_is_followed_through_from_and_aliases() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer { id: Id, name: Alias }
         #[serde(try_from = \"Wire\")]
         struct Id(String);
         enum Wire { Held(u32) }
         type Alias = Other;
         enum Other { Held { x: u32 } }",
    );
    assert_eq!(
        found,
        [
            "`Other` (inline.rs): the variant `Held` holds a value",
            "`Wire` (inline.rs): the variant `Held` holds a value",
        ]
    );
}

#[test]
fn a_type_read_through_from_does_not_have_its_own_fields_read() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer { id: Id }
         #[serde(try_from = \"String\", into = \"String\")]
         struct Id(Inner);
         enum Inner { Held(u32) }",
    );
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_type_that_no_component_reaches_is_not_examined() {
    let found = reported(
        "impl MetadataType for Outer {}
         struct Outer {}
         enum Elsewhere { Held(u32) }",
    );
    assert_eq!(found, Vec::<String>::new());
}

/// Three modules: `a` holds `outer` and the component, `b` defines a `Kind` of unit variants,
/// and `c` defines a `Kind` with a variant that holds a value, and re-exports a type that
/// holds it.
fn two_kinds(outer: &str) -> Sources {
    let mut sources = Sources::default();
    sources.add("lib.rs", &[], "mod a; mod b; mod c;");
    sources.add(
        "a.rs",
        &["a".to_owned()],
        &format!("impl MetadataType for Outer {{}}\n{outer}"),
    );
    sources.add("b.rs", &["b".to_owned()], "pub enum Kind { A, B }");
    sources.add(
        "c.rs",
        &["c".to_owned()],
        "pub enum Kind { Held(String) }
         pub use self::inner::Reexported;
         mod inner { pub struct Reexported { pub x: Option<super::Kind> } }",
    );
    sources
}

#[test]
fn a_path_is_resolved_through_use_items_not_by_name() {
    for outer in [
        "use crate::b::Kind; struct Outer { kind: Kind }",
        "use super::b::Kind as Renamed; struct Outer { kind: Renamed }",
        "use crate::b; struct Outer { kind: b::Kind }",
        "struct Outer { kind: crate::b::Kind }",
        "struct Outer { kind: super::b::Kind }",
        "use crate::b::*; struct Outer { kind: Kind }",
        "mod nested { pub struct Wrapper { pub kind: crate::b::Kind } } struct Outer { w: nested::Wrapper }",
    ] {
        let (found, reached) = violations(&two_kinds(outer));
        assert_eq!(found, Vec::<String>::new(), "{outer}");
        assert!(reached.contains("b::Kind"), "{outer}: {reached:?}");
        assert!(!reached.contains("c::Kind"), "{outer}: {reached:?}");
    }
}

#[test]
fn a_path_to_the_other_type_of_the_same_name_is_reported() {
    for outer in [
        "use crate::c::Kind; struct Outer { kind: Kind }",
        "struct Outer { kind: crate::c::Kind }",
        "use crate::c::Reexported; struct Outer { r: Reexported }",
        "use crate::c::*; struct Outer { kind: Kind }",
    ] {
        let (found, _) = violations(&two_kinds(outer));
        assert_eq!(
            found,
            ["`Kind` (c.rs): the variant `Held` holds a value"],
            "{outer}"
        );
    }
}

/// Reads `xml` as `T` with the recursion limit `limit`, as `deserialize_unchecked` does.
fn read<T: serde::de::DeserializeOwned>(xml: &str, limit: usize) -> Result<T, String> {
    let mut deserializer = quick_xml::de::Deserializer::from_str(xml);
    deserializer.recursion_limit(limit);
    T::deserialize(&mut deserializer).map_err(|error| format!("{error:?}"))
}

#[derive(Debug, serde::Deserialize)]
struct Leaf {
    text: String,
}

#[derive(Debug, serde::Deserialize)]
struct Holder {
    kind: Unit,
    leaf: Leaf,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
enum Unit {
    A,
}

#[derive(Debug, serde::Deserialize)]
enum Root {
    Structure { text: String },
}

#[test]
fn quick_xml_counts_a_structure_once_and_a_field_enum_not_at_all() {
    let xml = "<Holder><kind>A</kind><leaf><text>x</text></leaf></Holder>";
    // Two structures are open at the deepest element: `Holder` and `leaf`.
    let holder = read::<Holder>(xml, 2).expect("two structures fit a limit of two");
    assert_eq!((holder.kind, holder.leaf.text.as_str()), (Unit::A, "x"));
    let error = read::<Holder>(xml, 1).expect_err("two structures do not fit a limit of one");
    assert!(error.contains("TooDeeplyNested(1)"), "{error}");
}

#[derive(Debug, serde::Deserialize)]
struct Free {
    value: serde_json::Value,
}

#[test]
fn quick_xml_counts_each_element_of_a_free_value_once() {
    // Four elements are open at `b`, and each is read as a map, so the count is four.
    let xml = "<Free><value><a><b>x</b></a></value></Free>";
    let free = read::<Free>(xml, 4).expect("four open elements fit a limit of four");
    assert_eq!(
        free.value,
        serde_json::json!({ "a": { "b": { "$text": "x" } } })
    );
    let error = read::<Free>(xml, 3).expect_err("four open elements do not fit a limit of three");
    assert!(error.contains("TooDeeplyNested(3)"), "{error}");
}

#[test]
fn quick_xml_counts_an_enum_that_holds_a_value_a_second_time() {
    let xml = "<Structure><text>x</text></Structure>";
    // One element is open while the structure is read, and the count is two.
    let Root::Structure { text } =
        read::<Root>(xml, 2).expect("a count of two fits a limit of two");
    assert_eq!(text, "x");
    let error = read::<Root>(xml, 1).expect_err("a count of two does not fit a limit of one");
    assert!(error.contains("TooDeeplyNested(1)"), "{error}");
}

// An enum read through `declared_enum::deserialize`, as every generated enum is.
use busbar_sf_types::sobjects::FieldType as Declared;

#[derive(Debug, serde::Deserialize)]
struct DeclaredHolder {
    kind: Declared,
    kinds: Vec<Declared>,
    leaf: Leaf,
}

#[test]
fn quick_xml_counts_a_declared_enum_not_at_all() {
    let xml = "<DeclaredHolder><kind>boolean</kind><kinds>id</kinds><kinds>string</kinds>\
               <leaf><text>x</text></leaf></DeclaredHolder>";
    // As for a unit enum field, only `DeclaredHolder` and `leaf` count.
    let holder = read::<DeclaredHolder>(xml, 2).expect("two structures fit a limit of two");
    assert_eq!(holder.kind, Declared::Boolean);
    assert_eq!(holder.kinds, [Declared::Id, Declared::String]);
    assert_eq!(holder.leaf.text, "x");
    let error =
        read::<DeclaredHolder>(xml, 1).expect_err("two structures do not fit a limit of one");
    assert!(error.contains("TooDeeplyNested(1)"), "{error}");
    // Text the enum does not declare is refused at the same count, with the text.
    let undeclared = xml.replace("<kind>boolean</kind>", "<kind>B</kind>");
    let error = read::<DeclaredHolder>(&undeclared, 2).expect_err("`B` is not declared");
    assert!(error.contains("unknown variant `B`"), "{error}");
}

/// Typed reads of a generated self-nesting type through a `Document` parsed under raised limits.
#[cfg(feature = "ai")]
mod typed_read_bound {
    use busbar_sf_types::descriptor::UNDECLARED_MAX_DEPTH;
    use busbar_sf_types::document::{Document, Limits};
    use busbar_sf_types::metadata::ai::{MLDataDefinition, MLField};
    use busbar_sf_types::traits::XmlSerializable;

    /// An `MLDataDefinition` whose text has `depth` open elements at the deepest point: the root,
    /// then `depth - 1` nested `MLField` elements.
    fn nested_definition(depth: usize) -> MLDataDefinition {
        let mut field = MLField::default();
        for _ in 2..depth {
            field = MLField {
                related_field: Some(Box::new(field)),
                ..MLField::default()
            };
        }
        let mut definition = MLDataDefinition::default();
        definition.join_fields.push(field);
        definition
    }

    fn raised() -> Limits {
        Limits::DEFAULT.with_max_depth(1_000_000)
    }

    fn document(depth: usize) -> Document {
        let xml = nested_definition(depth)
            .to_metadata_xml()
            .expect("the value serializes");
        Document::parse_within(&xml, &raised()).expect("the raised limits allow the depth")
    }

    #[test]
    fn read_follows_the_bound_and_refuses_one_deeper() {
        let at = document(UNDECLARED_MAX_DEPTH);
        assert_eq!(
            at.read::<MLDataDefinition>().expect("reads at the bound"),
            nested_definition(UNDECLARED_MAX_DEPTH)
        );
        let past = document(UNDECLARED_MAX_DEPTH + 1);
        let error = past
            .read::<MLDataDefinition>()
            .expect_err("one past the bound is refused");
        assert!(
            format!("{error:?}").contains(&format!("TooDeeplyNested({UNDECLARED_MAX_DEPTH})")),
            "{error:?}"
        );
    }

    #[test]
    fn update_follows_the_bound_and_refuses_one_deeper() {
        let value = nested_definition(UNDECLARED_MAX_DEPTH);
        let mut at = document(UNDECLARED_MAX_DEPTH);
        at.update(&value).expect("updates at the bound");
        let mut past = document(UNDECLARED_MAX_DEPTH + 1);
        let error = past
            .update(&value)
            .expect_err("one past the bound is refused");
        assert!(
            matches!(error, busbar_sf_types::document::UpdateError::Read(_)),
            "{error:?}"
        );
    }

    #[test]
    fn a_very_deep_document_is_an_error_not_a_stack_overflow() {
        let depth = 200_000;
        let mut xml = String::from("<MLDataDefinition><joinFields>");
        xml.push_str(&"<relatedField>".repeat(depth));
        xml.push_str(&"</relatedField>".repeat(depth));
        xml.push_str("</joinFields></MLDataDefinition>");
        let mut document =
            Document::parse_within(&xml, &raised()).expect("the raised limits allow the depth");
        assert!(document.read::<MLDataDefinition>().is_err());
        assert!(document.update(&MLDataDefinition::default()).is_err());
        assert_eq!(document.to_xml(), xml);
        drop(document.clone());
    }
}
