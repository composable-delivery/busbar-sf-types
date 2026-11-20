//! The merge of [`SchemaAdditions`] into the parsed declarations of a [`Program`].
//!
//! The added types and enumerations become declarations of a global script of their own, which
//! every file resolves a name against last; the added elements and enumeration values become
//! members and alternatives of the declarations they extend. Nothing after the merge tells an
//! addition from a declaration.

use super::resolution::{DeclarationId, InputFile, Program};
use super::typescript::{Declared, Definition, Member, ParsedFile, Scope, TsKind, TsType};
use super::GenerationError;
use crate::schema_additions::{AddedType, Element, SchemaAdditions};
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
    /// of a scalar is not such a declaration: an added enumeration of its name is skipped, and
    /// an added type of its name is its own.
    #[error("the additions declare `{name}`, which an input file already declares")]
    AlreadyDeclared {
        /// The name.
        name: String,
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

/// Merges `additions` into `program` and returns the added enumerations that were skipped
/// because a declaration gives their name to an alias of a scalar, in ascending order.
pub(super) fn merge(
    program: &mut Program,
    additions: &SchemaAdditions,
) -> Result<Vec<String>, GenerationError> {
    let skipped: Vec<String> = additions
        .enums
        .keys()
        .filter(|name| {
            let declared = program.top_level(name);
            !declared.is_empty()
                && !declared
                    .iter()
                    .any(|id| program.definition(id).is_some_and(writes_a_type))
        })
        .cloned()
        .collect();
    let added: BTreeSet<&str> = additions
        .types
        .keys()
        .chain(
            additions
                .enums
                .keys()
                .filter(|name| !skipped.contains(name)),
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
        if !skipped.contains(name) {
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
    });
    Ok(skipped)
}

/// Whether the generator writes `definition` as a struct or an enumeration: an alias of a
/// scalar, such as `type ActionPlanTemplateType = string`, is not one.
fn writes_a_type(definition: &Definition) -> bool {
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
        let kind = match name {
            "boolean" => TsKind::Boolean,
            "int" | "long" | "double" => TsKind::Number,
            "string" | "anyURI" | "base64Binary" | "date" | "dateTime" | "time" => TsKind::String,
            "anyType" => TsKind::Any,
            _ if element.is_scalar() => {
                self.unsupported.insert(name.to_owned());
                TsKind::Any
            }
            _ if self.undeclared.contains(name) => TsKind::Any,
            _ => {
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

/// The declaration of every type and enumeration that the additions extend.
fn targets<'a>(
    program: &Program,
    additions: &'a SchemaAdditions,
) -> Result<BTreeMap<&'a str, DeclarationId>, AdditionsError> {
    let names = additions
        .elements
        .keys()
        .chain(additions.enum_values.keys())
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
            ty: TsType {
                kind: TsKind::Union(values.iter().map(|value| literal(value)).collect()),
                text: values
                    .iter()
                    .map(|value| format!("'{value}'"))
                    .collect::<Vec<_>>()
                    .join(" | "),
            },
        },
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

/// Appends `members` to the struct `id` declares, or returns `Err` when it is not written as
/// an interface or an object type or intersection.
fn extend_struct(
    program: &mut Program,
    id: &DeclarationId,
    members: Vec<Member>,
) -> Result<(), ()> {
    match definition_mut(program, id).ok_or(())? {
        Definition::Interface {
            generic: false,
            members: own,
            ..
        } => {
            own.extend(members);
            Ok(())
        }
        Definition::Alias {
            generic: false, ty, ..
        } => match &mut ty.kind {
            TsKind::Object { members: own, .. } => {
                own.extend(members);
                Ok(())
            }
            TsKind::Intersection(operands) => {
                let own = operands
                    .iter_mut()
                    .rev()
                    .find_map(|operand| match &mut operand.kind {
                        TsKind::Object { members, .. } => Some(members),
                        _ => None,
                    });
                match own {
                    Some(own) => own.extend(members),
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
