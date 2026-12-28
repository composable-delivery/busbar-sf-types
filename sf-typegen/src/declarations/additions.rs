//! The merge of [`SchemaAdditions`] into the parsed declarations of a [`Program`].
//!
//! The added types and enumerations become declarations of a global script of their own, which
//! every file resolves a name against last; the added elements and enumeration values become
//! members and alternatives of the declarations they extend. Nothing after the merge tells an
//! addition from a declaration.

use super::resolution::{DeclarationId, InputFile, MergedInput, Program};
use super::typescript::{Declared, Definition, Member, ParsedFile, Scope, TsKind, TsType};
use super::GenerationError;
use crate::schema_additions::{AddedType, Element, NumericKind, SchemaAdditions};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The path the added declarations are given as a file.
const ADDITIONS_FILE: &str = "schema_additions.d.ts";

/// Why [`DeclarationSources::with_additions`](super::DeclarationSources::with_additions) could
/// not merge its additions.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AdditionsError {
    /// Elements or bases name types that no declaration and no addition provides, that are not
    /// listed in [`SchemaAdditions::undeclared`], and that are not XML Schema scalars.
    #[error("the additions name types that nothing declares: {}", .names.join(", "))]
    UnknownTypeNames {
        /// Every such name, in ascending order.
        names: Vec<String>,
    },
    /// Elements have an XML Schema scalar as their type that the generator has no mapping for.
    #[error("the additions use scalar types with no mapping: {}", .names.join(", "))]
    UnsupportedScalars {
        /// Every such name, in ascending order.
        names: Vec<String>,
    },
    /// Two input files declare the name of a type that an addition names.
    #[error("the additions name `{name}`, which is declared in each of {declared_in:?}")]
    AmbiguousName {
        /// The name.
        name: String,
        /// Every input file that declares it.
        declared_in: Vec<PathBuf>,
    },
    /// An addition adds elements or values to a name that no declaration has.
    #[error("the additions extend `{name}`, which no input file declares")]
    NotDeclared {
        /// The name.
        name: String,
    },
    /// An addition declares a type or an enumeration that a declaration already has. An alias
    /// of a scalar is not such a declaration: an added enumeration of its name replaces the
    /// alias, and an added type of its name is its own.
    #[error("the additions declare `{name}`, which an input file already declares")]
    AlreadyDeclared {
        /// The name.
        name: String,
    },
    /// An addition declares an enumeration whose name a declaration gives to something other
    /// than a struct, an enumeration or an alias of `string`.
    #[error("the additions declare the enumeration `{name}`, which an input file declares as something other than an alias of `string`")]
    NotAStringAlias {
        /// The name.
        name: String,
    },
    /// The additions give an element a numeric kind, and the declarations have no member of
    /// that name in the type itself, or its type holds no `number`.
    #[error("the additions give `{owner}.{element}` a numeric kind, and the declarations do not declare it as a number")]
    NotANumber {
        /// The type that holds the element.
        owner: String,
        /// The element's name.
        element: String,
    },
    /// The additions say an element is a list, and the declarations have no member of that
    /// name in the type itself.
    #[error(
        "the additions say `{owner}.{element}` is a list, and the declarations do not declare it"
    )]
    NotAnElement {
        /// The type that holds the element.
        owner: String,
        /// The element's name.
        element: String,
    },
    /// An addition adds an element that the type already declares itself, or lists twice.
    #[error("the additions add the element `{owner}.{element}`, which the type already declares")]
    ElementAlreadyDeclared {
        /// The type that holds the element.
        owner: String,
        /// The element's name.
        element: String,
    },
    /// An addition adds a value that the enumeration already has, or lists twice.
    #[error("the additions add the value `{name}.{value}`, which the enumeration already has")]
    ValueAlreadyDeclared {
        /// The enumeration.
        name: String,
        /// The value.
        value: String,
    },
    /// An addition extends a declaration that is not written as the kind of type it adds to.
    #[error("the additions add {added} to `{name}`, which is not {expected}")]
    NotExtensible {
        /// The name.
        name: String,
        /// What is added: `elements` or `values`.
        added: &'static str,
        /// What the declaration would have to be: `a struct` or `an enumeration`.
        expected: &'static str,
    },
}

/// Merges `additions` into `program`, as the declarations of the input `input`.
///
/// An enumeration whose name a declaration gives to an alias of `string` replaces that alias,
/// so every field the alias typed is typed by the enumeration.
///
/// Takes `program` and returns it merged. An error drops the program, which may be partly
/// merged by then.
pub(super) fn merge(
    mut program: Program,
    additions: &SchemaAdditions,
    input: MergedInput,
) -> Result<Program, GenerationError> {
    merge_into(&mut program, additions, input)?;
    Ok(program)
}

fn merge_into(
    program: &mut Program,
    additions: &SchemaAdditions,
    input: MergedInput,
) -> Result<(), GenerationError> {
    let replaced = replace_string_aliases(program, additions)?;
    let added: BTreeSet<&str> = additions
        .types
        .keys()
        .chain(
            additions
                .enums
                .keys()
                .filter(|name| !replaced.contains(name.as_str())),
        )
        .map(String::as_str)
        .collect();
    for name in &added {
        let written = program
            .top_level(name)
            .iter()
            .any(|id| program.definition(id).is_some_and(writes_a_type));
        if written {
            return Err(AdditionsError::AlreadyDeclared {
                name: (*name).to_owned(),
            }
            .into());
        }
    }

    let mut typer = Typer::new(&added, &additions.undeclared);
    let mut scope = Scope::default();
    for (name, added_type) in &additions.types {
        scope
            .declarations
            .insert(name.clone(), typer.interface(added_type));
    }
    for (name, values) in &additions.enums {
        if !replaced.contains(name.as_str()) {
            scope
                .declarations
                .insert(name.clone(), declared_enum(values));
        }
    }
    let members: BTreeMap<&str, Vec<Member>> = additions
        .elements
        .iter()
        .map(|(name, elements)| {
            let members = elements
                .iter()
                .map(|element| typer.member(element))
                .collect();
            (name.as_str(), members)
        })
        .collect();
    let declared = typer.resolve(program)?;
    let targets = targets(program, additions)?;
    check_not_declared(program, additions, &targets)?;

    for (owner, elements) in &additions.numbers {
        for (element, kind) in elements {
            let retyped = member_mut(program, &targets[owner.as_str()], element)
                .is_some_and(|member| retype_number(&mut member.ty, *kind));
            if !retyped {
                return Err(AdditionsError::NotANumber {
                    owner: owner.clone(),
                    element: element.clone(),
                }
                .into());
            }
        }
    }
    for (owner, elements) in &additions.lists {
        for element in elements {
            let member =
                member_mut(program, &targets[owner.as_str()], element).ok_or_else(|| {
                    AdditionsError::NotAnElement {
                        owner: owner.clone(),
                        element: element.clone(),
                    }
                })?;
            member.ty = repeated(member.ty.clone());
        }
    }

    for (name, members) in members {
        let id = &targets[name];
        extend_struct(program, id, members).map_err(|()| AdditionsError::NotExtensible {
            name: name.to_owned(),
            added: "elements",
            expected: "a struct",
        })?;
        let bound = additions.elements[name]
            .iter()
            .filter_map(|element| {
                let id = declared.get(&element.type_name)?;
                Some((element.type_name.clone(), id.clone()))
            })
            .collect::<Vec<_>>();
        // A name is bound only to its one top-level declaration (`Typer::resolve` refuses a
        // name with several), and declarations are only ever added, so a name that is already
        // bound in this file is bound to the same declaration and `extend` changes nothing.
        program.files[id.file].bound.extend(bound);
    }
    for (name, values) in &additions.enum_values {
        let id = &targets[name.as_str()];
        extend_enum(program, id, values).map_err(|()| AdditionsError::NotExtensible {
            name: name.clone(),
            added: "values",
            expected: "an enumeration",
        })?;
    }

    program.files.push(InputFile {
        path: PathBuf::from(ADDITIONS_FILE),
        parsed: ParsedFile {
            is_module: false,
            imports: BTreeMap::new(),
            reexports: Vec::new(),
            scope,
        },
        bound: declared,
        merged_from: Some(input),
    });
    Ok(())
}

/// Gives the member `element.name` of the struct `owner` the type, optionality and list shape
/// of `element`, all three together, whatever the declared member had.
///
/// The declared member is changed in place, so every type that extends `owner`, or has it as
/// an operand of an intersection, has the changed member too.
///
/// Binding the names of the corrected type into the file of `owner` cannot change what another
/// declaration of that file resolves to. A name resolves to the file's own declarations and
/// imports first, and the bound names are consulted last; a name is bound only to its one
/// top-level declaration, and top-level declarations are only ever added, so a name already
/// bound is bound to the same declaration.
///
/// `added` holds the names of the types and enumerations that were merged before this call;
/// a name of `element`'s type that is not one of them is bound to its one declaration in the
/// file of `owner`.
///
/// # Errors
///
/// Returns [`AdditionsError::NotDeclared`] when no declaration has the name `owner`,
/// [`AdditionsError::AmbiguousName`] when several do, [`AdditionsError::NotAnElement`] when
/// the struct declares no member of that name itself, and the error of resolving the names
/// of the type.
pub(super) fn correct_element(
    program: &mut Program,
    owner: &str,
    element: &Element,
    added: &BTreeSet<&str>,
) -> Result<(), GenerationError> {
    let mut typer = Typer::new(added, &[]);
    let corrected = typer.member(element);
    let bound = typer.resolve(program)?;
    let id = match program.top_level(owner).as_slice() {
        [] => {
            return Err(AdditionsError::NotDeclared {
                name: owner.to_owned(),
            }
            .into())
        }
        [one] => one.clone(),
        many => return Err(ambiguous(program, owner.to_owned(), many).into()),
    };
    let member =
        member_mut(program, &id, &element.name).ok_or_else(|| AdditionsError::NotAnElement {
            owner: owner.to_owned(),
            element: element.name.clone(),
        })?;
    member.ty = corrected.ty;
    member.optional = corrected.optional;
    program.files[id.file].bound.extend(bound);
    Ok(())
}

/// Checks that no element or value of `additions` is one its target declares, or one that
/// `additions` lists twice for the same target.
fn check_not_declared(
    program: &Program,
    additions: &SchemaAdditions,
    targets: &BTreeMap<&str, DeclarationId>,
) -> Result<(), AdditionsError> {
    for (owner, elements) in &additions.elements {
        let mut seen: BTreeSet<&str> = program
            .definition(&targets[owner.as_str()])
            .and_then(struct_members)
            .into_iter()
            .flatten()
            .map(|member| member.name.as_str())
            .collect();
        for element in elements {
            if !seen.insert(&element.name) {
                return Err(AdditionsError::ElementAlreadyDeclared {
                    owner: owner.clone(),
                    element: element.name.clone(),
                });
            }
        }
    }
    for (name, values) in &additions.enum_values {
        let mut seen: BTreeSet<&str> = program
            .definition(&targets[name.as_str()])
            .and_then(enum_values)
            .into_iter()
            .flatten()
            .collect();
        for value in values {
            if !seen.insert(value) {
                return Err(AdditionsError::ValueAlreadyDeclared {
                    name: name.clone(),
                    value: value.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Replaces each alias of `string` that an enumeration of `additions` has the name of with the
/// enumeration, and returns the names it replaced.
fn replace_string_aliases(
    program: &mut Program,
    additions: &SchemaAdditions,
) -> Result<BTreeSet<String>, GenerationError> {
    let mut replaced = BTreeSet::new();
    for (name, values) in &additions.enums {
        let declared = program.top_level(name);
        let writes = declared
            .iter()
            .any(|id| program.definition(id).is_some_and(writes_a_type));
        if declared.is_empty() || writes {
            continue;
        }
        let [id] = declared.as_slice() else {
            return Err(ambiguous(program, name.clone(), &declared).into());
        };
        let Some(Definition::Alias { generic: false, ty }) = definition_mut(program, id) else {
            return Err(AdditionsError::NotAStringAlias { name: name.clone() }.into());
        };
        if !matches!(ty.kind, TsKind::String) {
            return Err(AdditionsError::NotAStringAlias { name: name.clone() }.into());
        }
        *ty = enum_type(values);
        replaced.insert(name.clone());
    }
    Ok(replaced)
}

/// The member `element` that the type `id` declares itself, not through a base.
fn member_mut<'p>(
    program: &'p mut Program,
    id: &DeclarationId,
    element: &str,
) -> Option<&'p mut Member> {
    let definition = definition_mut(program, id)?;
    own_members_mut(definition)
        .into_iter()
        .find(|member| member.name == element)
}

/// The members a struct declares itself: those of an interface, of an object type, and of the
/// object operands of an intersection.
fn own_members_mut(definition: &mut Definition) -> Vec<&mut Member> {
    fn of_type(ty: &mut TsType) -> Vec<&mut Member> {
        match &mut ty.kind {
            TsKind::Object { members, .. } => members.iter_mut().collect(),
            TsKind::Intersection(operands) => operands.iter_mut().flat_map(of_type).collect(),
            _ => Vec::new(),
        }
    }
    match definition {
        Definition::Interface {
            generic: false,
            members,
            ..
        } => members.iter_mut().collect(),
        Definition::Alias {
            generic: false, ty, ..
        } => of_type(ty),
        _ => Vec::new(),
    }
}

/// Gives every `number` in `ty` the numeric `kind`, and returns whether there was one.
fn retype_number(ty: &mut TsType, kind: NumericKind) -> bool {
    match &mut ty.kind {
        TsKind::Number => {
            ty.kind = TsKind::Numeric(kind);
            true
        }
        TsKind::Array(element) => retype_number(element, kind),
        TsKind::Union(alternatives) => alternatives.iter_mut().fold(false, |found, alternative| {
            retype_number(alternative, kind) | found
        }),
        TsKind::Reference { path, args } if matches!(path.as_slice(), [name] if name == "Array" || name == "ReadonlyArray") => {
            args.iter_mut().fold(false, |found, argument| {
                retype_number(argument, kind) | found
            })
        }
        _ => false,
    }
}

/// `ty` as the type of a list: its element type repeated, however many `[]` it was written
/// with.
fn repeated(ty: TsType) -> TsType {
    let text = format!("{}[]", ty.text);
    let kind = match ty.kind {
        TsKind::Array(element) => TsKind::Repeated(element),
        TsKind::Union(alternatives) => {
            let present = |alternative: &TsType| {
                !matches!(alternative.kind, TsKind::Null | TsKind::Undefined)
            };
            return TsType {
                kind: TsKind::Union(
                    alternatives
                        .into_iter()
                        .map(|alternative| {
                            if present(&alternative) {
                                repeated(alternative)
                            } else {
                                alternative
                            }
                        })
                        .collect(),
                ),
                text,
            };
        }
        other => TsKind::Repeated(Box::new(TsType {
            kind: other,
            text: ty.text,
        })),
    };
    TsType { kind, text }
}

/// Whether the generator writes `definition` as a struct or an enumeration: an alias of a
/// scalar, such as `type ActionPlanTemplateType = string`, is not one.
pub(super) fn writes_a_type(definition: &Definition) -> bool {
    match definition {
        Definition::Interface { generic, .. } => !generic,
        Definition::Alias { generic, ty } => {
            !generic
                && matches!(
                    ty.kind,
                    TsKind::Object { .. }
                        | TsKind::Intersection(_)
                        | TsKind::Union(_)
                        | TsKind::StringLiteral(_)
                )
        }
        Definition::Namespace(_) | Definition::Other => false,
    }
}

/// The kind of the type of an element that is the XML Schema scalar `name`, or `None` for a
/// name that is not a scalar the generator maps.
pub(super) fn mapped_scalar(name: &str) -> Option<TsKind> {
    match name {
        "boolean" => Some(TsKind::Boolean),
        "int" => Some(TsKind::Numeric(NumericKind::Int)),
        "long" => Some(TsKind::Numeric(NumericKind::Long)),
        "double" => Some(TsKind::Numeric(NumericKind::Double)),
        "string" | "anyURI" | "base64Binary" | "date" | "dateTime" | "time" => Some(TsKind::String),
        "anyType" => Some(TsKind::Any),
        _ => None,
    }
}

/// The members that `definition` declares itself, or `None` when it is not written as a struct
/// that [`merge`] can add elements to.
pub(super) fn struct_members(definition: &Definition) -> Option<Vec<&Member>> {
    fn of_type(ty: &TsType) -> Vec<&Member> {
        match &ty.kind {
            TsKind::Object { members, .. } => members.iter().collect(),
            TsKind::Intersection(operands) => operands.iter().flat_map(of_type).collect(),
            _ => Vec::new(),
        }
    }
    match definition {
        Definition::Interface {
            generic: false,
            members,
            ..
        } => Some(members.iter().collect()),
        Definition::Alias {
            generic: false, ty, ..
        } => match &ty.kind {
            TsKind::Object { .. } | TsKind::Intersection(_) => Some(of_type(ty)),
            TsKind::Reference { args, .. } if args.is_empty() => Some(Vec::new()),
            _ => None,
        },
        _ => None,
    }
}

/// The values of `definition` when it is written as a string literal or a union of them, or
/// `None` when it is not.
pub(super) fn enum_values(definition: &Definition) -> Option<Vec<&str>> {
    let Definition::Alias {
        generic: false, ty, ..
    } = definition
    else {
        return None;
    };
    match &ty.kind {
        TsKind::StringLiteral(value) => Some(vec![value.as_str()]),
        TsKind::Union(alternatives) => Some(
            alternatives
                .iter()
                .filter_map(|alternative| match &alternative.kind {
                    TsKind::StringLiteral(value) => Some(value.as_str()),
                    _ => None,
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Whether `definition` is an alias of `string`, which an added enumeration replaces.
pub(super) fn is_string_alias(definition: &Definition) -> bool {
    matches!(
        definition,
        Definition::Alias { generic: false, ty } if matches!(ty.kind, TsKind::String)
    )
}

/// Types elements and writes interfaces, recording every name they refer to.
struct Typer<'a> {
    /// The names of the added types and enumerations.
    added: &'a BTreeSet<&'a str>,
    /// The names that no WSDL file declares.
    undeclared: BTreeSet<&'a str>,
    /// The scalar names with no mapping.
    unsupported: BTreeSet<String>,
    /// The names of types the declarations have that an element or a base refers to.
    referenced: BTreeSet<String>,
}

impl<'a> Typer<'a> {
    fn new(added: &'a BTreeSet<&'a str>, undeclared: &'a [String]) -> Self {
        Self {
            added,
            undeclared: undeclared.iter().map(String::as_str).collect(),
            unsupported: BTreeSet::new(),
            referenced: BTreeSet::new(),
        }
    }

    /// The member an element is.
    fn member(&mut self, element: &Element) -> Member {
        let name = element.type_name.as_str();
        let kind = match mapped_scalar(name) {
            Some(kind) => kind,
            None if element.is_scalar() => {
                self.unsupported.insert(name.to_owned());
                TsKind::Any
            }
            None if self.undeclared.contains(name) => TsKind::Any,
            None => {
                self.refer(name);
                TsKind::Reference {
                    path: vec![name.to_owned()],
                    args: Vec::new(),
                }
            }
        };
        let single = TsType {
            kind,
            text: name.to_owned(),
        };
        let ty = if element.list {
            TsType {
                text: format!("{name}[]"),
                kind: TsKind::Array(Box::new(single)),
            }
        } else {
            single
        };
        Member {
            name: element.name.clone(),
            optional: element.optional,
            ty,
        }
    }

    /// An interface for an added type, extending its base.
    fn interface(&mut self, added: &AddedType) -> Declared {
        let extends = added
            .base
            .iter()
            .map(|base| {
                self.refer(base);
                TsType {
                    kind: TsKind::Reference {
                        path: vec![base.clone()],
                        args: Vec::new(),
                    },
                    text: base.clone(),
                }
            })
            .collect();
        let members = added
            .elements
            .iter()
            .map(|element| self.member(element))
            .collect();
        Declared {
            exported: true,
            definition: Definition::Interface {
                generic: false,
                extends,
                members,
            },
        }
    }

    fn refer(&mut self, name: &str) {
        if !self.added.contains(name) {
            self.referenced.insert(name.to_owned());
        }
    }

    /// The declaration of every type the additions refer to that the declarations have, or the
    /// error that lists the scalars with no mapping or the names nothing declares.
    fn resolve(self, program: &Program) -> Result<BTreeMap<String, DeclarationId>, AdditionsError> {
        if !self.unsupported.is_empty() {
            return Err(AdditionsError::UnsupportedScalars {
                names: self.unsupported.into_iter().collect(),
            });
        }
        let mut declared = BTreeMap::new();
        let mut unknown = Vec::new();
        for name in self.referenced {
            match program.top_level(&name).as_slice() {
                [] => unknown.push(name),
                [one] => {
                    declared.insert(name, one.clone());
                }
                many => {
                    return Err(ambiguous(program, name, many));
                }
            }
        }
        if unknown.is_empty() {
            Ok(declared)
        } else {
            Err(AdditionsError::UnknownTypeNames { names: unknown })
        }
    }
}

fn ambiguous(program: &Program, name: String, declarations: &[DeclarationId]) -> AdditionsError {
    AdditionsError::AmbiguousName {
        name,
        declared_in: declarations
            .iter()
            .map(|id| program.files[id.file].path.clone())
            .collect(),
    }
}

/// The declaration of every type and enumeration that the additions extend or whose elements
/// they give a numeric kind or a list.
fn targets<'a>(
    program: &Program,
    additions: &'a SchemaAdditions,
) -> Result<BTreeMap<&'a str, DeclarationId>, AdditionsError> {
    let names = additions
        .elements
        .keys()
        .chain(additions.enum_values.keys())
        .chain(additions.numbers.keys())
        .chain(additions.lists.keys())
        .map(String::as_str);
    let mut targets = BTreeMap::new();
    for name in names {
        match program.top_level(name).as_slice() {
            [] => {
                return Err(AdditionsError::NotDeclared {
                    name: name.to_owned(),
                })
            }
            [one] => {
                targets.insert(name, one.clone());
            }
            many => return Err(ambiguous(program, name.to_owned(), many)),
        }
    }
    Ok(targets)
}

/// A union of string literals for an added enumeration.
fn declared_enum(values: &[String]) -> Declared {
    Declared {
        exported: true,
        definition: Definition::Alias {
            generic: false,
            ty: enum_type(values),
        },
    }
}

/// The union of the string literals `values`.
fn enum_type(values: &[String]) -> TsType {
    TsType {
        kind: TsKind::Union(values.iter().map(|value| literal(value)).collect()),
        text: values
            .iter()
            .map(|value| format!("'{value}'"))
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

fn literal(value: &str) -> TsType {
    TsType {
        kind: TsKind::StringLiteral(value.to_owned()),
        text: format!("'{value}'"),
    }
}

/// An object type of `members`.
fn object(members: Vec<Member>) -> TsType {
    TsType {
        kind: TsKind::Object {
            members,
            index: None,
            has_methods: false,
        },
        text: "{ ... }".to_owned(),
    }
}

/// The definition of `id`, mutably.
fn definition_mut<'p>(program: &'p mut Program, id: &DeclarationId) -> Option<&'p mut Definition> {
    let declared = program
        .files
        .get_mut(id.file)?
        .parsed
        .scope
        .declarations
        .get_mut(id.name())?;
    Some(&mut declared.definition)
}

/// Where added members go among the members a struct declares.
#[derive(Clone, Copy)]
enum Placement {
    /// Before every declared member.
    Front,
    /// After every declared member.
    Back,
}

impl Placement {
    /// Puts `members` into `own` at this placement.
    fn put(self, own: &mut Vec<Member>, members: Vec<Member>) {
        match self {
            Self::Front => {
                own.splice(0..0, members);
            }
            Self::Back => own.extend(members),
        }
    }
}

/// Appends `members` to the struct `id` declares, or returns `Err` when it is not written as
/// an interface or an object type or intersection.
fn extend_struct(
    program: &mut Program,
    id: &DeclarationId,
    members: Vec<Member>,
) -> Result<(), ()> {
    place_in_struct(program, id, members, Placement::Back)
}

/// Puts `members` at the front of the members the struct `owner` declares, so they lead the
/// members of the type, or returns an error when `owner` is not declared once, as a struct.
///
/// The members are text-typed attributes: they name no type, so nothing is bound.
pub(super) fn prepend_text_members(
    program: &mut Program,
    owner: &str,
    elements: &[Element],
) -> Result<(), GenerationError> {
    let id = match program.top_level(owner).as_slice() {
        [] => {
            return Err(AdditionsError::NotDeclared {
                name: owner.to_owned(),
            }
            .into())
        }
        [one] => one.clone(),
        many => return Err(ambiguous(program, owner.to_owned(), many).into()),
    };
    let added = BTreeSet::new();
    let mut typer = Typer::new(&added, &[]);
    let members = elements
        .iter()
        .map(|element| typer.member(element))
        .collect();
    place_in_struct(program, &id, members, Placement::Front).map_err(|()| {
        AdditionsError::NotExtensible {
            name: owner.to_owned(),
            added: "attributes",
            expected: "a struct",
        }
        .into()
    })
}

/// Puts `members` into the struct `id` declares, or returns `Err` when it is not written as
/// an interface or an object type or intersection.
///
/// In an intersection the members go to the first object operand for [`Placement::Front`], and
/// to the last for [`Placement::Back`], because a struct's own members are those of its object
/// operands in order.
fn place_in_struct(
    program: &mut Program,
    id: &DeclarationId,
    members: Vec<Member>,
    placement: Placement,
) -> Result<(), ()> {
    match definition_mut(program, id).ok_or(())? {
        Definition::Interface {
            generic: false,
            members: own,
            ..
        } => {
            placement.put(own, members);
            Ok(())
        }
        Definition::Alias {
            generic: false, ty, ..
        } => match &mut ty.kind {
            TsKind::Object { members: own, .. } => {
                placement.put(own, members);
                Ok(())
            }
            TsKind::Intersection(operands) => {
                let mut objects =
                    operands
                        .iter_mut()
                        .filter_map(|operand| match &mut operand.kind {
                            TsKind::Object { members, .. } => Some(members),
                            _ => None,
                        });
                let own = match placement {
                    Placement::Front => objects.next(),
                    Placement::Back => objects.last(),
                };
                match own {
                    Some(own) => placement.put(own, members),
                    None => operands.push(object(members)),
                }
                Ok(())
            }
            TsKind::Reference { args, .. } if args.is_empty() => {
                let base = ty.clone();
                ty.kind = TsKind::Intersection(vec![base, object(members)]);
                Ok(())
            }
            _ => Err(()),
        },
        _ => Err(()),
    }
}

/// Appends `values` to the enumeration `id` declares, or returns `Err` when it is not written
/// as a string literal or a union of them.
fn extend_enum(program: &mut Program, id: &DeclarationId, values: &[String]) -> Result<(), ()> {
    let Definition::Alias {
        generic: false, ty, ..
    } = definition_mut(program, id).ok_or(())?
    else {
        return Err(());
    };
    let added = values.iter().map(|value| literal(value));
    match &mut ty.kind {
        TsKind::Union(alternatives) => alternatives.extend(added),
        TsKind::StringLiteral(_) => {
            let first = ty.clone();
            ty.kind = TsKind::Union(std::iter::once(first).chain(added).collect());
        }
        _ => return Err(()),
    }
    Ok(())
}
