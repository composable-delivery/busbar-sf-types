//! The generated types, built from the parsed declarations: each struct with its merged
//! fields, each enum with its variants, and where each one goes.

use super::declaration_facts::DeclarationFactsError;
use super::documents::Document;
use super::naming::{field_ident_name, pascal_case, snake_case, type_ident_name};
use super::resolution::{Binding, DeclarationId, Program, ResolveError};
use super::typescript::{Definition, Member, TsKind, TsType};
use super::{
    GenerationError, Multiplicity, OmissionsError, Presence, ScalarKind, TypeKind, UnresolvedReason,
};
use crate::categories::{ABSTRACT_METADATA_BASES, INDEX_TYPES};
use crate::categorizer::{Categorizer, Category};
use crate::registry::raw::{RegistryFile, RegistryType};
use crate::schema_additions::NumericKind;
use petgraph::algo::{has_path_connecting, tarjan_scc};
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::{BTreeMap, BTreeSet};

/// The index of a type in [`Model::types`].
pub(super) type TypeId = usize;

/// The name of the TypeScript declaration every metadata type's bases reach.
const METADATA: &str = "Metadata";
/// The name of the base whose members include `content`.
const METADATA_WITH_CONTENT: &str = "MetadataWithContent";
/// The category name whose structs are Tooling records.
const PACKAGING_CATEGORY: &str = "packaging";
/// The end of the name of every org settings type; the rest of the name is the name of the
/// type's one component.
const SETTINGS_SUFFIX: &str = "Settings";
/// The name of the registry type that every org settings type is deployed under.
const SETTINGS_REGISTRY_TYPE: &str = "Settings";
/// The module that holds the scratch-org settings container.
pub(super) const SCRATCH_DEF_MODULE: &str = "settings::scratch_def";
/// The scratch-org settings container's name.
pub(super) const SCRATCH_ORG_SETTINGS: &str = "ScratchOrgSettings";
/// The Cargo feature of the scratch-org settings container. It enables `settings` and the
/// feature of every settings type the container holds.
pub const SCRATCH_ORG_SETTINGS_FEATURE: &str = "scratch-org-settings";

/// The fields declared `any` that the generator writes as the generated crate's `XsiValue`,
/// each as the TypeScript name of the type that declares it and the field's name.
///
/// The declarations give such a field no more than `any`, but the Metadata API writes its
/// element with an `xsi:type` or `xsi:nil` attribute, which `serde_json::Value` does not hold
/// as written. A field in this table whose declared type is not `any` is not changed. Every
/// document type that holds such a field, directly or through other fields, declares the
/// `xsi` and `xsd` namespaces on its root element when it is written.
///
/// An omissions entry declares such a field with the type
/// [`XSI_VALUE_TYPE`](crate::schema_additions::XSI_VALUE_TYPE), which is how a field of a
/// type outside this table is declared. The generated crate compiles the `xsi_value` module
/// with the Cargo feature of every type that holds such a field, whichever way it is declared.
pub const XSI_VALUE_FIELDS: &[(&str, &str)] = &[("CustomMetadataValue", "value")];

/// Every generated type.
#[derive(Debug)]
pub(super) struct Model {
    /// The types, declared ones first in file and name order, then inline ones.
    pub types: Vec<GenType>,
    /// The categories the types were placed by.
    pub categorizer: Categorizer,
    /// The name of every type of the registry, top-level or child; empty without a registry.
    pub registered: BTreeSet<String>,
    /// The semantics of each list field that the list semantics given to the generation name;
    /// empty until [`list_semantics::resolve`](super::list_semantics::resolve) fills it.
    pub list_semantics: super::list_semantics::Resolved,
}

/// One generated struct or enum.
#[derive(Debug, Clone)]
pub(super) struct GenType {
    /// The Rust name.
    pub rust_name: String,
    /// The TypeScript declaration's name; `None` for an inline type or the container.
    pub salesforce_name: Option<String>,
    /// The category feature the type's module belongs to, before merging.
    pub feature: String,
    /// The module path, such as `metadata::apex`.
    pub module: String,
    /// The kind.
    pub kind: TypeKind,
    /// The direct bases.
    pub bases: Vec<TypeId>,
    /// The fields or variants.
    pub body: Body,
    /// Whether every required field's type has a `Default`.
    pub default: bool,
    /// Whether the type's bases reach `MetadataWithContent`.
    pub with_content: bool,
    /// The input that declares the type.
    pub origin: Origin,
}

/// The input that declares a generated type. A struct written for an inline object type has
/// the origin of the type that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Origin {
    /// A file of the source at this place among the sources, in the order they were given.
    Source(usize),
    /// The schema additions.
    Additions,
    /// The omissions.
    Omissions,
    /// The generator, which writes the scratch-org settings container.
    Generator,
}

/// A struct's fields or an enum's variants.
#[derive(Debug, Clone)]
pub(super) enum Body {
    /// A struct.
    Struct(Vec<Field>),
    /// An enum: each variant's Rust name and its wire value.
    Enum(Vec<(String, String)>),
}

/// One struct field.
#[derive(Debug, Clone)]
pub(super) struct Field {
    /// The Rust name, `r#` included for a keyword.
    pub rust_name: String,
    /// The wire name, without the `@` that marks an attribute.
    pub wire_name: String,
    /// Whether the field is an XML attribute of the element rather than a child element.
    pub attribute: bool,
    /// Whether the field is an `Option`.
    pub presence: Presence,
    /// One value, a list or a map.
    pub multiplicity: Multiplicity,
    /// What each value is.
    pub target: Target,
    /// Whether the value is boxed to break a by-value cycle.
    pub boxed: bool,
    /// Whether the field is an `XsiValue` named by [`XSI_VALUE_FIELDS`], whose documents
    /// Salesforce always writes with the `xsi` and `xsd` namespaces declared.
    pub xsi_always: bool,
    /// What the text of a string field is, when the text kinds given to the generation name
    /// it; `None` until [`text_kinds::apply`](super::text_kinds::apply) gives it.
    pub text_kind: Option<super::TextKind>,
}

impl Field {
    /// The name serde gives the field: its wire name, with `@` before it for an attribute.
    pub fn serde_name(&self) -> String {
        if self.attribute {
            format!("@{}", self.wire_name)
        } else {
            self.wire_name.clone()
        }
    }
}

/// What a field's value is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Target {
    /// A generated type.
    Type(TypeId),
    /// A scalar.
    Scalar(ScalarKind),
    /// `serde_json::Value`, with the reason and the TypeScript text.
    Untyped(UnresolvedReason, String),
}

impl Model {
    /// Builds every type from the program's declarations, each placed in the category that
    /// `categorizer` gives it. A type that `registry` lists by name is a
    /// [`TypeKind::Settings`] type only when the omissions of `program` state it is a member
    /// of `Settings`.
    ///
    /// # Errors
    ///
    /// Returns [`OmissionsError::SettingsMemberNotRegistered`] when the omissions state that of
    /// a type `registry` does not list.
    pub fn build(
        program: &Program,
        categorizer: Categorizer,
        registry: Option<&RegistryFile>,
    ) -> Result<Self, GenerationError> {
        let mut registered = BTreeSet::new();
        if let Some(registry) = registry {
            registered_names(&registry.types, &mut registered);
            if let Some(name) = program
                .settings_members
                .iter()
                .find(|name| !registered.contains(*name))
            {
                return Err(OmissionsError::SettingsMemberNotRegistered {
                    entry: format!("settings member `{name}`"),
                }
                .into());
            }
        }
        Builder::new(program, categorizer, registered)?.finish()
    }

    /// The name of the one component of the settings type `id`: the type's Salesforce name
    /// without [`SETTINGS_SUFFIX`]. `None` for a type of another kind.
    pub fn settings_member(&self, id: TypeId) -> Option<&str> {
        let t = self.types.get(id)?;
        if t.kind != TypeKind::Settings {
            return None;
        }
        settings_member(t.salesforce_name.as_deref().unwrap_or(&t.rust_name))
    }

    /// The name of the registry type whose entry describes the document of `id`, when the
    /// registry lists it: [`SETTINGS_REGISTRY_TYPE`] for a settings type, the type's own name
    /// for another component, and the child type's name for one of the document types
    /// `documents`.
    pub fn registry_type_name<'m>(
        &'m self,
        id: TypeId,
        documents: &'m BTreeMap<TypeId, Document>,
    ) -> Option<&'m str> {
        let t = self.types.get(id)?;
        let name = match t.kind {
            TypeKind::Settings => SETTINGS_REGISTRY_TYPE,
            TypeKind::MetadataComponent => t.salesforce_name.as_deref()?,
            _ => documents.get(&id)?.name.as_str(),
        };
        self.registered.contains(name).then_some(name)
    }

    /// Marks again the structs that can derive `Default`, after the fields are given their
    /// text kinds: a struct with a required field of a kind whose type has no `Default`
    /// derives none, and so does each struct that requires it.
    pub(super) fn mark_defaults(&mut self) {
        mark_defaults(&mut self.types);
    }

    /// The struct fields of `id`, empty for an enum.
    pub fn fields(&self, id: TypeId) -> &[Field] {
        match self.types.get(id).map(|t| &t.body) {
            Some(Body::Struct(fields)) => fields,
            _ => &[],
        }
    }
}

/// How a declaration is generated.
#[derive(Debug, Clone)]
enum Shape<'p> {
    /// A struct: its base expressions and own members.
    Struct {
        bases: Vec<&'p TsType>,
        members: Vec<&'p Member>,
    },
    /// An enum of string literals.
    Enum(Vec<String>),
    /// An alias: references resolve to its target.
    Alias(&'p TsType),
    /// A generic declaration: references are reported as generic.
    Generic,
    /// A declaration that is not a type the generator writes.
    NotAType,
}

/// A field type, resolved.
#[derive(Debug, Clone)]
enum Resolved {
    One(Target),
    List(Target),
    Map(Target),
}

/// Who an inline type is named for.
#[derive(Debug, Clone)]
struct Owner {
    /// The owning type.
    id: TypeId,
    /// The member's TypeScript name.
    member: String,
}

struct Builder<'p> {
    program: &'p Program,
    categorizer: Categorizer,
    registered: BTreeSet<String>,
    shapes: BTreeMap<DeclarationId, Shape<'p>>,
    ids: BTreeMap<DeclarationId, TypeId>,
    decls: Vec<DeclarationId>,
    types: Vec<GenType>,
    own_fields: Vec<Vec<Field>>,
    declared_names: BTreeSet<String>,
    inline_names: BTreeSet<String>,
    inline_owner: BTreeMap<TypeId, TypeId>,
}

impl<'p> Builder<'p> {
    fn new(
        program: &'p Program,
        categorizer: Categorizer,
        registered: BTreeSet<String>,
    ) -> Result<Self, GenerationError> {
        let mut shapes = BTreeMap::new();
        for (id, definition) in program.declarations() {
            shapes.insert(id, shape_of(definition));
        }
        let mut builder = Self {
            program,
            categorizer,
            registered,
            shapes,
            ids: BTreeMap::new(),
            decls: Vec::new(),
            types: Vec::new(),
            own_fields: Vec::new(),
            declared_names: BTreeSet::new(),
            inline_names: BTreeSet::new(),
            inline_owner: BTreeMap::new(),
        };
        builder.structs_for_object_aliases();
        builder.enums_for_extract_aliases();
        builder.drop_structs_with_unwritable_bases()?;
        builder.assign_ids()?;
        Ok(builder)
    }

    /// Turns each alias `type A = B` whose target, followed through aliases, is a declared
    /// struct into a struct of its own with `B` as its only base and no members of its own.
    fn structs_for_object_aliases(&mut self) {
        let structs: Vec<(DeclarationId, &'p TsType)> = self
            .shapes
            .iter()
            .filter_map(|(id, shape)| {
                let Shape::Alias(ty) = shape else { return None };
                let TsKind::Reference { path, args } = &ty.kind else {
                    return None;
                };
                if !args.is_empty() {
                    return None;
                }
                let Ok(Binding::Declaration(next)) =
                    self.program.resolve(id.file, id.namespace(), path)
                else {
                    return None;
                };
                let target = self.alias_target(next, 1)?;
                matches!(self.shapes.get(&target), Some(Shape::Struct { .. }))
                    .then(|| (id.clone(), *ty))
            })
            .collect();
        for (id, ty) in structs {
            self.shapes.insert(
                id,
                Shape::Struct {
                    bases: vec![ty],
                    members: Vec::new(),
                },
            );
        }
    }

    /// Turns each alias `type A = Extract<B, 'x' | 'y'>`, where `B` is a declared enum of
    /// string literals, into an enum of the values of `B` that are named, in `B`'s order. Any
    /// other use of `Extract` stays an alias, which is reported as generic where it is used.
    fn enums_for_extract_aliases(&mut self) {
        let enums: Vec<(DeclarationId, Vec<String>)> = self
            .shapes
            .iter()
            .filter_map(|(id, shape)| Some((id.clone(), self.extracted(id, shape)?)))
            .collect();
        for (id, values) in enums {
            self.shapes.insert(id, Shape::Enum(values));
        }
    }

    /// The values of the enum that the alias `id` extracts, `None` when it is not one that
    /// [`Self::enums_for_extract_aliases`] rewrites.
    fn extracted(&self, id: &DeclarationId, shape: &Shape<'p>) -> Option<Vec<String>> {
        let Shape::Alias(ty) = shape else {
            return None;
        };
        let TsKind::Reference { path, args } = &ty.kind else {
            return None;
        };
        let ([name], [source, filter]) = (path.as_slice(), args.as_slice()) else {
            return None;
        };
        let resolve = |path: &[String]| self.program.resolve(id.file, id.namespace(), path).ok();
        if name != "Extract" || !matches!(resolve(path), Some(Binding::NotFound)) {
            return None;
        }
        let TsKind::Reference { path, args } = &source.kind else {
            return None;
        };
        let Some(Binding::Declaration(target)) = resolve(path) else {
            return None;
        };
        let target = self.alias_target(target, 0)?;
        let Some(Shape::Enum(values)) = self.shapes.get(&target) else {
            return None;
        };
        let alternatives = match &filter.kind {
            TsKind::Union(alternatives) => alternatives.as_slice(),
            _ => std::slice::from_ref(filter),
        };
        let named: BTreeSet<&String> = alternatives
            .iter()
            .map(|a| match &a.kind {
                TsKind::StringLiteral(value) => Some(value),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let values: Vec<String> = values
            .iter()
            .filter(|value| named.contains(value))
            .cloned()
            .collect();
        (args.is_empty() && !values.is_empty()).then_some(values)
    }

    /// Turns each struct whose bases cannot all be written (a base outside the sources, an
    /// enum or alias base, a base that is itself dropped) into a declaration that is not a
    /// type; a base that nothing declares is an error.
    fn drop_structs_with_unwritable_bases(&mut self) -> Result<(), GenerationError> {
        loop {
            let mut dropped = Vec::new();
            for (id, shape) in &self.shapes {
                let Shape::Struct { bases, .. } = shape else {
                    continue;
                };
                for base in bases {
                    match self.base(id, base)? {
                        Some(base_id)
                            if matches!(self.shapes.get(&base_id), Some(Shape::Struct { .. })) => {}
                        _ => {
                            dropped.push(id.clone());
                            break;
                        }
                    }
                }
            }
            if dropped.is_empty() {
                return Ok(());
            }
            for id in dropped {
                self.shapes.insert(id, Shape::NotAType);
            }
        }
    }

    /// The declaration a base expression of `owner` names: `None` when it names something
    /// other than a declaration among the inputs.
    fn base(
        &self,
        owner: &DeclarationId,
        base: &TsType,
    ) -> Result<Option<DeclarationId>, GenerationError> {
        let TsKind::Reference { path, args } = &base.kind else {
            return Ok(None);
        };
        if !args.is_empty() {
            return Ok(None);
        }
        let binding = self
            .program
            .resolve(owner.file, owner.namespace(), path)
            .map_err(|error| self.resolve_error(error, owner.name(), "", &base.text))?;
        match binding {
            Binding::Declaration(id) => {
                let target = self.alias_target(id, 0);
                Ok(target)
            }
            Binding::NotFound => Err(GenerationError::UnresolvedBase {
                owner: owner.name().to_owned(),
                base: base.text.clone(),
            }),
            Binding::Module(_) | Binding::Outside => Ok(None),
        }
    }

    /// Follows an alias whose target is a plain reference to its declaration.
    fn alias_target(&self, id: DeclarationId, depth: usize) -> Option<DeclarationId> {
        match self.shapes.get(&id) {
            Some(Shape::Alias(ty)) if depth < 32 => match &ty.kind {
                TsKind::Reference { path, args } if args.is_empty() => {
                    match self.program.resolve(id.file, id.namespace(), path) {
                        Ok(Binding::Declaration(next)) => self.alias_target(next, depth + 1),
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => Some(id),
        }
    }

    /// Gives each declaration that is written as a struct or an enum its type.
    ///
    /// # Errors
    ///
    /// Returns [`DeclarationFactsError::UnattributedType`] for a declaration in a file that
    /// no source's root holds and no merge wrote, so no input is known to declare it.
    fn assign_ids(&mut self) -> Result<(), GenerationError> {
        for (id, shape) in &self.shapes {
            let body = match shape {
                Shape::Struct { .. } => Body::Struct(Vec::new()),
                Shape::Enum(values) => Body::Enum(variants(values)),
                _ => continue,
            };
            let name = id.name().to_owned();
            let origin = self.program.origin_of(id.file).ok_or_else(|| {
                DeclarationFactsError::UnattributedType {
                    name: name.clone(),
                    file: self
                        .program
                        .files
                        .get(id.file)
                        .map(|file| file.path.clone()),
                }
            })?;
            let category = self.categorizer.find(&name);
            let type_id = self.types.len();
            self.ids.insert(id.clone(), type_id);
            self.decls.push(id.clone());
            self.declared_names.insert(type_ident_name(&name));
            self.types.push(GenType {
                rust_name: type_ident_name(&name),
                salesforce_name: Some(name),
                feature: category_feature(category.as_ref()),
                module: category_module(category.as_ref()),
                kind: if matches!(body, Body::Enum(_)) {
                    TypeKind::Enum
                } else {
                    TypeKind::NestedValue
                },
                bases: Vec::new(),
                body,
                default: true,
                with_content: false,
                origin,
            });
            self.own_fields.push(Vec::new());
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Model, GenerationError> {
        let declared = self.decls.clone();
        for (type_id, decl) in declared.iter().enumerate() {
            let Some(Shape::Struct { bases, members }) = self.shapes.get(decl).cloned() else {
                continue;
            };
            let mut base_ids = Vec::new();
            for base in bases {
                if let Some(base_decl) = self.base(decl, base)? {
                    if let Some(base_id) = self.ids.get(&base_decl) {
                        base_ids.push(*base_id);
                    }
                }
            }
            self.types[type_id].bases = base_ids;
            let fields = self.members(type_id, decl, &members)?;
            self.own_fields[type_id] = fields;
        }
        let merged = self.merge_fields();
        for (type_id, fields) in merged.into_iter().enumerate() {
            if let Body::Struct(slot) = &mut self.types[type_id].body {
                *slot = fields;
            }
        }
        self.assign_kinds();
        self.add_scratch_org_settings();
        let fixed: BTreeSet<TypeId> = self
            .types
            .iter()
            .enumerate()
            .filter(|(_, t)| t.module == SCRATCH_DEF_MODULE && t.salesforce_name.is_none())
            .map(|(id, _)| id)
            .collect();
        super::placement::place(&mut self.types, &fixed, &self.categorizer);
        self.place_same_named_types();
        self.box_cycles();
        self.mark_defaults();
        Ok(Model {
            types: self.types,
            categorizer: self.categorizer,
            registered: self.registered,
            list_semantics: super::list_semantics::Resolved::new(),
        })
    }

    /// Gives distinct Rust names to types that would share one in a module: two or more such
    /// types declared in one file take their namespace path, outermost first and in upper
    /// camel case, as a prefix and stay in the module; the others move into child modules
    /// named for their declaring files. A name that still collides takes a number.
    fn place_same_named_types(&mut self) {
        let mut by_place: BTreeMap<(String, String), Vec<TypeId>> = BTreeMap::new();
        for (id, t) in self.types.iter().enumerate().take(self.decls.len()) {
            by_place
                .entry((t.module.clone(), t.rust_name.clone()))
                .or_default()
                .push(id);
        }
        for ids in by_place.into_values().filter(|ids| ids.len() > 1) {
            let mut by_file: BTreeMap<usize, Vec<TypeId>> = BTreeMap::new();
            for id in ids {
                by_file.entry(self.decls[id].file).or_default().push(id);
            }
            for (_, ids) in by_file.into_iter().filter(|(_, ids)| ids.len() > 1) {
                for id in ids {
                    let prefix: String = self.decls[id]
                        .namespace()
                        .iter()
                        .map(|segment| {
                            let mut chars = segment.chars();
                            chars.next().map_or_else(String::new, |first| {
                                first.to_ascii_uppercase().to_string() + chars.as_str()
                            })
                        })
                        .collect();
                    let t = &mut self.types[id];
                    t.rust_name = type_ident_name(&format!("{prefix}{}", t.rust_name));
                }
            }
        }
        let mut by_place: BTreeMap<(String, String), Vec<TypeId>> = BTreeMap::new();
        for (id, t) in self.types.iter().enumerate().take(self.decls.len()) {
            by_place
                .entry((t.module.clone(), t.rust_name.clone()))
                .or_default()
                .push(id);
        }
        for ids in by_place.into_values().filter(|ids| ids.len() > 1) {
            for id in ids {
                let decl = &self.decls[id];
                let stem = self.program.files[decl.file]
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.trim_end_matches(".ts").trim_end_matches(".d"))
                    .unwrap_or("source");
                let child = field_ident_name(&snake_case(stem))
                    .trim_start_matches("r#")
                    .to_owned();
                let t = &mut self.types[id];
                t.module = format!("{}::{child}", t.module);
            }
        }
        let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
        for id in 0..self.decls.len() {
            let key = (
                self.types[id].module.clone(),
                self.types[id].rust_name.clone(),
            );
            let count = seen.entry(key).or_default();
            *count += 1;
            if *count > 1 {
                let prefix: String = self.decls[id].namespace().concat();
                let t = &mut self.types[id];
                t.rust_name = type_ident_name(&format!("{prefix}{}{}", t.rust_name, *count));
            }
        }
    }

    /// The own fields of struct `owner` declared by `members` in `decl`'s scope, each with
    /// whether its member is optional as written.
    fn members(
        &mut self,
        owner: TypeId,
        decl: &DeclarationId,
        members: &[&Member],
    ) -> Result<Vec<Field>, GenerationError> {
        let mut fields = Vec::new();
        for (position, member) in members.iter().enumerate() {
            let context = Owner {
                id: owner,
                member: member.name.clone(),
            };
            let (mut resolved, nullable) = self.resolve(decl, &member.ty, &context, 0)?;
            let owner_name = self.types[owner].salesforce_name.as_deref();
            let mut xsi_always = false;
            if matches!(
                resolved,
                Resolved::One(Target::Untyped(UnresolvedReason::Any, _))
            ) {
                let in_table = owner_name.is_some_and(|owner| {
                    XSI_VALUE_FIELDS
                        .iter()
                        .any(|(name, field)| *name == owner && *field == member.name)
                });
                let by_omission = owner_name.is_some_and(|owner| {
                    self.program
                        .xsi_values
                        .contains(&(owner.to_owned(), member.name.clone()))
                });
                if in_table || by_omission {
                    resolved = Resolved::One(Target::Scalar(ScalarKind::XsiValue));
                    xsi_always = in_table;
                }
            }
            let (multiplicity, target) = match resolved {
                Resolved::One(t) => (Multiplicity::One, t),
                Resolved::List(t) => (Multiplicity::List, t),
                Resolved::Map(t) => (Multiplicity::Map, t),
            };
            let presence = if member.optional || nullable {
                Presence::Optional
            } else {
                Presence::Required
            };
            let attribute = owner_name
                .and_then(|owner| self.program.attributes.get(owner))
                .is_some_and(|count| position < *count);
            fields.push(Field {
                rust_name: String::new(),
                wire_name: member.name.clone(),
                attribute,
                presence,
                multiplicity,
                target,
                boxed: false,
                xsi_always,
                text_kind: None,
            });
        }
        Ok(fields)
    }

    /// Resolves the type expression `ty`, written in `decl`'s scope, for the member `owner`;
    /// returns the resolution and whether `null` or `undefined` is one of its alternatives.
    fn resolve(
        &mut self,
        decl: &DeclarationId,
        ty: &TsType,
        owner: &Owner,
        depth: usize,
    ) -> Result<(Resolved, bool), GenerationError> {
        let bad = |reason: UnresolvedReason| {
            Ok((
                Resolved::One(Target::Untyped(reason, ty.text.clone())),
                false,
            ))
        };
        if depth > 32 {
            return bad(UnresolvedReason::OtherExpression);
        }
        match &ty.kind {
            TsKind::String | TsKind::StringLiteral(_) => {
                Ok((Resolved::One(Target::Scalar(ScalarKind::String)), false))
            }
            TsKind::Number => Ok((Resolved::One(Target::Scalar(ScalarKind::Number)), false)),
            TsKind::Numeric(kind) => Ok((
                Resolved::One(Target::Scalar(match kind {
                    NumericKind::Int => ScalarKind::Int,
                    NumericKind::Long => ScalarKind::Long,
                    NumericKind::Double => ScalarKind::Decimal,
                })),
                false,
            )),
            TsKind::Boolean => Ok((Resolved::One(Target::Scalar(ScalarKind::Boolean)), false)),
            TsKind::Any => bad(UnresolvedReason::Any),
            TsKind::Unknown => bad(UnresolvedReason::Unknown),
            TsKind::ObjectKeyword => bad(UnresolvedReason::Object),
            TsKind::Tuple => bad(UnresolvedReason::Tuple),
            TsKind::Function => bad(UnresolvedReason::Function),
            TsKind::Null | TsKind::Undefined | TsKind::Intersection(_) | TsKind::Other => {
                bad(UnresolvedReason::OtherExpression)
            }
            TsKind::Union(alternatives) => {
                let present: Vec<&TsType> = alternatives
                    .iter()
                    .filter(|a| !matches!(a.kind, TsKind::Null | TsKind::Undefined))
                    .collect();
                let nullable = present.len() < alternatives.len();
                let literals: Option<Vec<String>> = present
                    .iter()
                    .map(|a| match &a.kind {
                        TsKind::StringLiteral(value) => Some(value.clone()),
                        _ => None,
                    })
                    .collect();
                match (present.as_slice(), literals) {
                    ([], _) => bad(UnresolvedReason::OtherExpression),
                    ([one], None) => {
                        let (resolved, inner) = self.resolve(decl, one, owner, depth + 1)?;
                        Ok((resolved, nullable || inner))
                    }
                    (_, Some(values)) => {
                        let id = self.inline_type(owner, Body::Enum(variants(&values)))?;
                        Ok((Resolved::One(Target::Type(id)), nullable))
                    }
                    _ => bad(UnresolvedReason::Union),
                }
            }
            TsKind::Array(element) => {
                let (resolved, _) = self.resolve(decl, element, owner, depth + 1)?;
                match resolved {
                    Resolved::One(target @ Target::Untyped(..)) => {
                        Ok((Resolved::One(target), false))
                    }
                    Resolved::One(target) => Ok((Resolved::List(target), false)),
                    Resolved::List(_) | Resolved::Map(_) => bad(UnresolvedReason::OtherExpression),
                }
            }
            TsKind::Repeated(element) => {
                let (resolved, _) = self.resolve(decl, element, owner, depth + 1)?;
                match resolved {
                    Resolved::One(target) => Ok((Resolved::List(target), false)),
                    Resolved::List(_) | Resolved::Map(_) => bad(UnresolvedReason::OtherExpression),
                }
            }
            TsKind::Object {
                members,
                index,
                has_methods,
            } => {
                if members.is_empty() {
                    return match index {
                        Some(value) => {
                            let (resolved, _) = self.resolve(decl, value, owner, depth + 1)?;
                            Ok((map_of(resolved, &ty.text), false))
                        }
                        None if *has_methods => bad(UnresolvedReason::Function),
                        None => bad(UnresolvedReason::Object),
                    };
                }
                let id = self.inline_type(owner, Body::Struct(Vec::new()))?;
                let own: Vec<&Member> = members.iter().collect();
                let fields = self.members(id, decl, &own)?;
                self.own_fields[id] = fields;
                Ok((Resolved::One(Target::Type(id)), false))
            }
            TsKind::Reference { path, args } => self.reference(decl, ty, path, args, owner, depth),
        }
    }

    fn reference(
        &mut self,
        decl: &DeclarationId,
        ty: &TsType,
        path: &[String],
        args: &[TsType],
        owner: &Owner,
        depth: usize,
    ) -> Result<(Resolved, bool), GenerationError> {
        let bad = |reason: UnresolvedReason| {
            Ok((
                Resolved::One(Target::Untyped(reason, ty.text.clone())),
                false,
            ))
        };
        let owner_name = self.types[owner.id]
            .salesforce_name
            .clone()
            .unwrap_or_default();
        let binding = self
            .program
            .resolve(decl.file, decl.namespace(), path)
            .map_err(|error| {
                self.resolve_error(error, &owner_name, &owner.member, &path.join("."))
            })?;
        match binding {
            Binding::Declaration(target) => {
                if let Some(id) = self.ids.get(&target) {
                    return if args.is_empty() {
                        Ok((Resolved::One(Target::Type(*id)), false))
                    } else {
                        bad(UnresolvedReason::Generic)
                    };
                }
                match self.shapes.get(&target).cloned() {
                    Some(Shape::Alias(aliased)) if args.is_empty() => {
                        self.resolve(&target, aliased, owner, depth + 1)
                    }
                    Some(Shape::Alias(_) | Shape::Generic) => bad(UnresolvedReason::Generic),
                    _ if !args.is_empty() => bad(UnresolvedReason::Generic),
                    _ => bad(UnresolvedReason::NotDeclared),
                }
            }
            Binding::NotFound => match (path, args) {
                ([name], []) if name == "Date" => Ok((
                    Resolved::One(Target::Scalar(ScalarKind::TemporalValue)),
                    false,
                )),
                ([name], [element]) if name == "Array" || name == "ReadonlyArray" => {
                    let as_array = TsType {
                        kind: TsKind::Array(Box::new(element.clone())),
                        text: ty.text.clone(),
                    };
                    self.resolve(decl, &as_array, owner, depth + 1)
                }
                ([name], [key, value])
                    if name == "Record" && matches!(key.kind, TsKind::String) =>
                {
                    let (resolved, _) = self.resolve(decl, value, owner, depth + 1)?;
                    Ok((map_of(resolved, &ty.text), false))
                }
                (_, []) => bad(UnresolvedReason::NotDeclared),
                _ => bad(UnresolvedReason::Generic),
            },
            Binding::Module(_) | Binding::Outside if args.is_empty() => {
                bad(UnresolvedReason::NotDeclared)
            }
            Binding::Module(_) | Binding::Outside => bad(UnresolvedReason::Generic),
        }
    }

    fn resolve_error(
        &self,
        error: ResolveError,
        owner: &str,
        field: &str,
        type_name: &str,
    ) -> GenerationError {
        match error {
            ResolveError::Ambiguous(declared_in) => GenerationError::AmbiguousReference {
                owner: owner.to_owned(),
                field: field.to_owned(),
                type_name: type_name.to_owned(),
                declared_in,
            },
            ResolveError::Generation(error) => error.into(),
        }
    }

    /// Adds a type generated from an inline type expression, named for its owner and member.
    fn inline_type(&mut self, owner: &Owner, body: Body) -> Result<TypeId, GenerationError> {
        let owner_type = &self.types[owner.id];
        let name = type_ident_name(&format!(
            "{}{}",
            owner_type.rust_name,
            pascal_case(&owner.member)
        ));
        if self.declared_names.contains(&name) || !self.inline_names.insert(name.clone()) {
            return Err(GenerationError::InlineObjectNameTaken {
                owner: owner_type
                    .salesforce_name
                    .clone()
                    .unwrap_or_else(|| owner_type.rust_name.clone()),
                field: owner.member.clone(),
                name,
            });
        }
        let id = self.types.len();
        let kind = if matches!(body, Body::Enum(_)) {
            TypeKind::Enum
        } else {
            TypeKind::NestedValue
        };
        let placed = GenType {
            rust_name: name,
            salesforce_name: None,
            feature: owner_type.feature.clone(),
            module: owner_type.module.clone(),
            kind,
            bases: Vec::new(),
            body,
            default: true,
            with_content: false,
            origin: owner_type.origin.clone(),
        };
        self.types.push(placed);
        self.own_fields.push(Vec::new());
        self.inline_owner.insert(id, owner.id);
        Ok(id)
    }

    /// Each struct's fields: its bases' fields in operand order, then its own; a member
    /// declared twice keeps its first position and is optional only if every declaration
    /// makes it optional.
    fn merge_fields(&self) -> Vec<Vec<Field>> {
        let mut merged: Vec<Option<Vec<Field>>> = vec![None; self.types.len()];
        for id in 0..self.types.len() {
            self.merged(id, &mut merged, &mut BTreeSet::new());
        }
        merged
            .into_iter()
            .map(|fields| {
                let mut used = BTreeSet::new();
                fields
                    .unwrap_or_default()
                    .into_iter()
                    .map(|mut field| {
                        field.rust_name = unique_field_name(&field.wire_name, &mut used);
                        field
                    })
                    .collect()
            })
            .collect()
    }

    fn merged(
        &self,
        id: TypeId,
        merged: &mut Vec<Option<Vec<Field>>>,
        visiting: &mut BTreeSet<TypeId>,
    ) -> Vec<Field> {
        if let Some(Some(done)) = merged.get(id) {
            return done.clone();
        }
        if !visiting.insert(id) {
            return Vec::new();
        }
        let mut declarations: Vec<Vec<Field>> = Vec::new();
        for base in &self.types[id].bases {
            declarations.push(self.merged(*base, merged, visiting));
        }
        declarations.push(self.own_fields[id].clone());
        let mut fields: Vec<Field> = Vec::new();
        for field in declarations.into_iter().flatten() {
            match fields
                .iter_mut()
                .find(|f| f.wire_name == field.wire_name && f.attribute == field.attribute)
            {
                Some(existing) => {
                    if field.presence == Presence::Required {
                        existing.presence = Presence::Required;
                    }
                }
                None => fields.push(field),
            }
        }
        // XML attributes lead the fields: the serializer writes them before any child element,
        // and a base's fields would otherwise precede a derived type's own attributes.
        fields.sort_by_key(|field| !field.attribute);
        visiting.remove(&id);
        if let Some(slot) = merged.get_mut(id) {
            *slot = Some(fields.clone());
        }
        fields
    }

    /// Sets each declared struct's kind from its bases, its name, the registry and its
    /// category.
    fn assign_kinds(&mut self) {
        let metadata: BTreeSet<TypeId> = self
            .types
            .iter()
            .enumerate()
            .filter(|(id, t)| {
                t.salesforce_name.as_deref() == Some(METADATA)
                    && !self.inline_owner.contains_key(id)
            })
            .map(|(id, _)| id)
            .collect();
        let with_content: BTreeSet<TypeId> = self
            .types
            .iter()
            .enumerate()
            .filter(|(_, t)| t.salesforce_name.as_deref() == Some(METADATA_WITH_CONTENT))
            .map(|(id, _)| id)
            .collect();
        for id in 0..self.types.len() {
            if !matches!(self.types[id].body, Body::Struct(_))
                || self.inline_owner.contains_key(&id)
            {
                continue;
            }
            let reaches_metadata = self.reaches(id, &metadata);
            let reaches_content = !with_content.contains(&id) && self.reaches(id, &with_content);
            let t = &self.types[id];
            let packaging = self
                .categorizer
                .find(t.salesforce_name.as_deref().unwrap_or_default())
                .is_some_and(|c| c.name == PACKAGING_CATEGORY);
            let index = t
                .salesforce_name
                .as_deref()
                .is_some_and(|name| INDEX_TYPES.contains(&name));
            let abstract_base = t
                .salesforce_name
                .as_deref()
                .is_some_and(|name| ABSTRACT_METADATA_BASES.contains(&name));
            // The registry lists every org settings type under the one type `Settings`. A type
            // it lists by name has a directory and a suffix of its own, whatever its name,
            // unless the omissions state that an org deploys it as a member of `Settings`.
            let name = t.salesforce_name.as_deref().unwrap_or(&t.rust_name);
            let org_settings = settings_member(name).is_some()
                && (!self.registered.contains(name)
                    || self.program.settings_members.contains(name));
            let kind = if index {
                TypeKind::Index
            } else if metadata.contains(&id) || (reaches_metadata && abstract_base) {
                TypeKind::MetadataBase
            } else if reaches_metadata && org_settings {
                TypeKind::Settings
            } else if reaches_metadata {
                TypeKind::MetadataComponent
            } else if packaging {
                TypeKind::ToolingRecord
            } else {
                TypeKind::NestedValue
            };
            let t = &mut self.types[id];
            t.kind = kind;
            t.with_content =
                reaches_content && matches!(kind, TypeKind::MetadataComponent | TypeKind::Settings);
        }
    }

    /// Whether `id`'s bases, followed transitively, reach one of `targets`.
    fn reaches(&self, id: TypeId, targets: &BTreeSet<TypeId>) -> bool {
        let mut pending = self.types[id].bases.clone();
        let mut seen = BTreeSet::new();
        while let Some(next) = pending.pop() {
            if targets.contains(&next) {
                return true;
            }
            if seen.insert(next) {
                pending.extend(self.types[next].bases.iter().copied());
            }
        }
        false
    }

    /// Adds the scratch-org settings container when there are settings types: one optional
    /// field per settings type that no other settings type holds, whatever category the type
    /// is in. The container's feature enables the feature of each type it holds.
    fn add_scratch_org_settings(&mut self) {
        let settings: Vec<TypeId> = self
            .types
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TypeKind::Settings)
            .map(|(id, _)| id)
            .collect();
        if settings.is_empty() || self.declared_names.contains(SCRATCH_ORG_SETTINGS) {
            return;
        }
        let held: BTreeSet<TypeId> = settings
            .iter()
            .flat_map(|id| self.fields_of(*id))
            .filter_map(|f| match f.target {
                Target::Type(t) => Some(t),
                _ => None,
            })
            .collect();
        let mut top: Vec<TypeId> = settings
            .into_iter()
            .filter(|id| !held.contains(id))
            .collect();
        top.sort_by(|a, b| self.types[*a].rust_name.cmp(&self.types[*b].rust_name));
        let mut used = BTreeSet::new();
        let fields = top
            .into_iter()
            .map(|id| {
                let wire = scratch_def_key(&self.types[id].rust_name);
                Field {
                    rust_name: unique_field_name(&wire, &mut used),
                    wire_name: wire,
                    attribute: false,
                    presence: Presence::Optional,
                    multiplicity: Multiplicity::One,
                    target: Target::Type(id),
                    boxed: false,
                    xsi_always: false,
                    text_kind: None,
                }
            })
            .collect();
        self.types.push(GenType {
            rust_name: SCRATCH_ORG_SETTINGS.to_owned(),
            salesforce_name: None,
            feature: SCRATCH_ORG_SETTINGS_FEATURE.to_owned(),
            module: SCRATCH_DEF_MODULE.to_owned(),
            kind: TypeKind::NestedValue,
            bases: Vec::new(),
            body: Body::Struct(fields),
            default: true,
            with_content: false,
            origin: Origin::Generator,
        });
    }

    fn fields_of(&self, id: TypeId) -> Vec<Field> {
        match &self.types[id].body {
            Body::Struct(fields) => fields.clone(),
            Body::Enum(_) => Vec::new(),
        }
    }

    /// Boxes the fewest by-value fields, in type and field order, that leave no struct
    /// holding itself by value: each boxed field closes a cycle among the fields kept.
    fn box_cycles(&mut self) {
        let mut graph: DiGraph<TypeId, ()> = DiGraph::new();
        let nodes: Vec<NodeIndex> = (0..self.types.len()).map(|id| graph.add_node(id)).collect();
        let mut by_value = Vec::new();
        for (owner, t) in self.types.iter().enumerate() {
            if let Body::Struct(fields) = &t.body {
                for (index, field) in fields.iter().enumerate() {
                    if let (Multiplicity::One, Target::Type(target)) =
                        (&field.multiplicity, &field.target)
                    {
                        if matches!(self.types[*target].body, Body::Struct(_)) {
                            by_value.push((owner, index, *target));
                            graph.add_edge(nodes[owner], nodes[*target], ());
                        }
                    }
                }
            }
        }
        let mut component = vec![usize::MAX; self.types.len()];
        for (index, members) in tarjan_scc(&graph).into_iter().enumerate() {
            let cyclic =
                members.len() > 1 || members.first().is_some_and(|n| graph.contains_edge(*n, *n));
            if cyclic {
                for node in members {
                    component[graph[node]] = index;
                }
            }
        }
        let mut kept: DiGraph<TypeId, ()> = DiGraph::new();
        let kept_nodes: Vec<NodeIndex> =
            (0..self.types.len()).map(|id| kept.add_node(id)).collect();
        for (owner, index, target) in by_value {
            let in_cycle = component[owner] != usize::MAX && component[owner] == component[target];
            if in_cycle
                && (owner == target
                    || has_path_connecting(&kept, kept_nodes[target], kept_nodes[owner], None))
            {
                if let Body::Struct(fields) = &mut self.types[owner].body {
                    if let Some(field) = fields.get_mut(index) {
                        field.boxed = true;
                    }
                }
            } else {
                kept.add_edge(kept_nodes[owner], kept_nodes[target], ());
            }
        }
    }

    fn mark_defaults(&mut self) {
        mark_defaults(&mut self.types);
    }
}

/// Marks the structs of `types` that can derive `Default`: every required field's type has
/// one.
///
/// A struct once marked as without a `Default` stays so, so the marks of an earlier call hold
/// when this runs again after the fields are given their text kinds.
fn mark_defaults(types: &mut [GenType]) {
    loop {
        let mut changed = false;
        for id in 0..types.len() {
            if !types[id].default {
                continue;
            }
            let Body::Struct(fields) = &types[id].body else {
                continue;
            };
            let lacks = fields.iter().any(|f| {
                f.presence == Presence::Required
                    && f.multiplicity == Multiplicity::One
                    && match f.target {
                        Target::Scalar(ScalarKind::TemporalValue) => true,
                        Target::Scalar(ScalarKind::String) => {
                            f.text_kind.is_some_and(|kind| !kind.has_default())
                        }
                        Target::Type(t) => !types[t].default,
                        _ => false,
                    }
            });
            if lacks {
                types[id].default = false;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

/// How a declaration is generated.
fn shape_of(definition: &Definition) -> Shape<'_> {
    match definition {
        Definition::Interface { generic: true, .. } | Definition::Alias { generic: true, .. } => {
            Shape::Generic
        }
        Definition::Interface {
            extends, members, ..
        } => Shape::Struct {
            bases: extends.iter().collect(),
            members: members.iter().collect(),
        },
        Definition::Alias { ty, .. } => alias_shape(ty),
        Definition::Namespace(_) | Definition::Other => Shape::NotAType,
    }
}

fn alias_shape(ty: &TsType) -> Shape<'_> {
    match &ty.kind {
        TsKind::Object { members, index, .. } if !members.is_empty() || index.is_none() => {
            Shape::Struct {
                bases: Vec::new(),
                members: members.iter().collect(),
            }
        }
        TsKind::Intersection(operands) => {
            let mut bases = Vec::new();
            let mut members = Vec::new();
            for operand in operands {
                match &operand.kind {
                    TsKind::Reference { args, .. } if args.is_empty() => bases.push(operand),
                    TsKind::Object { members: own, .. } => members.extend(own.iter()),
                    _ => return Shape::NotAType,
                }
            }
            Shape::Struct { bases, members }
        }
        TsKind::StringLiteral(value) => Shape::Enum(vec![value.clone()]),
        TsKind::Union(alternatives) => {
            let literals: Option<Vec<String>> = alternatives
                .iter()
                .filter(|a| !matches!(a.kind, TsKind::Null | TsKind::Undefined))
                .map(|a| match &a.kind {
                    TsKind::StringLiteral(value) => Some(value.clone()),
                    _ => None,
                })
                .collect();
            match literals {
                Some(values) if !values.is_empty() => Shape::Enum(values),
                _ => Shape::Alias(ty),
            }
        }
        _ => Shape::Alias(ty),
    }
}

fn map_of(resolved: Resolved, text: &str) -> Resolved {
    match resolved {
        Resolved::One(target @ Target::Untyped(..)) => Resolved::One(target),
        Resolved::One(target) => Resolved::Map(target),
        Resolved::List(_) | Resolved::Map(_) => Resolved::One(Target::Untyped(
            UnresolvedReason::OtherExpression,
            text.to_owned(),
        )),
    }
}

/// The variants of an enum of `values`: each value's Rust name and the value, in order,
/// duplicates dropped.
fn variants(values: &[String]) -> Vec<(String, String)> {
    let mut used = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for value in values {
        if !seen.insert(value.clone()) {
            continue;
        }
        let base = super::naming::variant_ident_name(value);
        let mut name = base.clone();
        let mut n = 2;
        while !used.insert(name.clone()) {
            name = format!("{base}{n}");
            n += 1;
        }
        out.push((name, value.clone()));
    }
    out
}

/// A field name for `wire` that is not in `used`.
fn unique_field_name(wire: &str, used: &mut BTreeSet<String>) -> String {
    let base = field_ident_name(&snake_case(wire));
    let mut name = base.clone();
    let mut n = 2;
    while !used.insert(name.clone()) {
        name = format!("{}_{n}", base.trim_start_matches("r#"));
        n += 1;
    }
    name
}

/// Adds the name of each of `types`, and of their child types at every depth, to `names`.
fn registered_names(types: &BTreeMap<String, RegistryType>, names: &mut BTreeSet<String>) {
    for registered in types.values() {
        names.insert(registered.name.clone());
        if let Some(children) = &registered.children {
            registered_names(&children.types, names);
        }
    }
}

/// The name of the one component of an org settings type named `type_name`: the name without
/// [`SETTINGS_SUFFIX`]. `None` when the name does not end in the suffix or is the suffix alone.
pub(super) fn settings_member(type_name: &str) -> Option<&str> {
    type_name
        .strip_suffix(SETTINGS_SUFFIX)
        .filter(|member| !member.is_empty())
}

/// The key of a settings type in a scratch org definition: its name in camel case.
pub(super) fn scratch_def_key(rust_name: &str) -> String {
    super::naming::camel_case(rust_name)
}

/// The feature of a category; `uncategorized` for none.
pub(super) fn category_feature(category: Option<&Category>) -> String {
    category.map_or_else(|| "uncategorized".to_owned(), |c| c.feature.clone())
}

/// The module path of a category (`metadata::apex`); `uncategorized` for none.
pub(super) fn category_module(category: Option<&Category>) -> String {
    category.map_or_else(|| "uncategorized".to_owned(), |c| c.module.clone())
}
