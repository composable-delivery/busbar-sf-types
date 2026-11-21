//! The merge of [`Omissions`] into the parsed declarations of a [`Program`].
//!
//! The entries are checked against the declarations and the additions already merged, then
//! merged by the code that merges [`SchemaAdditions`](crate::schema_additions::SchemaAdditions),
//! so an omitted type, element, enumeration or value is, after the merge, indistinguishable
//! from a declared one.

use super::additions::{self, enum_values, is_string_alias, mapped_scalar, struct_members};
use super::resolution::Program;
use super::GenerationError;
use crate::schema_additions::{Omissions, OmittedElement, XSD_SCALARS};
use std::collections::BTreeSet;

/// Why [`DeclarationSources::with_omissions`](super::DeclarationSources::with_omissions) could
/// not merge its omissions. Each variant names the entry: a type by its name, an element by
/// its type and name, an enumeration by its name, and a value by its enumeration and value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OmissionsError {
    /// An entry has no `evidence`, or an empty one.
    #[error("{entry} has no evidence")]
    NoEvidence {
        /// The entry.
        entry: String,
    },
    /// The declarations or the additions already declare what the entry declares.
    #[error("{entry} is no longer an omission: it is declared already, so remove it from the omissions file")]
    NoLongerAnOmission {
        /// The entry.
        entry: String,
    },
    /// Two entries declare the same thing.
    #[error("{entry} is declared by more than one entry")]
    Repeated {
        /// The entry.
        entry: String,
    },
    /// The entry names a type or an enumeration that nothing declares.
    #[error("{entry} names `{name}`, which no declaration or addition declares")]
    NotDeclared {
        /// The entry.
        entry: String,
        /// The name.
        name: String,
    },
    /// The entry adds to a declaration that is not written as the kind it adds to.
    #[error("{entry} names `{name}`, which is not {expected}")]
    WrongKind {
        /// The entry.
        entry: String,
        /// The name.
        name: String,
        /// What the declaration would have to be: `a struct`, `an enumeration` or `an alias of string`.
        expected: &'static str,
    },
    /// An element of the entry has a type that nothing declares and that is not an XML Schema
    /// scalar.
    #[error("{entry} has an element `{element}` of type `{type_name}`, which nothing declares")]
    UnknownTypeName {
        /// The entry.
        entry: String,
        /// The element.
        element: String,
        /// The type name.
        type_name: String,
    },
    /// An element of the entry has an XML Schema scalar as its type that the generator has no
    /// mapping for.
    #[error("{entry} has an element `{element}` of type `{type_name}`, a scalar with no mapping")]
    UnsupportedScalar {
        /// The entry.
        entry: String,
        /// The element.
        element: String,
        /// The scalar.
        type_name: String,
    },
    /// An enumeration entry has no values.
    #[error("{entry} has no values")]
    NoValues {
        /// The entry.
        entry: String,
    },
}

/// Checks `omissions` against `program` and merges them into it.
pub(super) fn merge(program: &mut Program, omissions: &Omissions) -> Result<(), GenerationError> {
    check(program, omissions)?;
    additions::merge(program, &omissions.to_additions())
}

/// Whether a declaration of `name` is written as a type or an enumeration.
fn written(program: &Program, name: &str) -> bool {
    program
        .top_level(name)
        .iter()
        .any(|id| program.definition(id).is_some_and(additions::writes_a_type))
}

/// The one definition of `name`, when a single declaration has the name.
fn single<'p>(program: &'p Program, name: &str) -> Option<&'p super::typescript::Definition> {
    match program.top_level(name).as_slice() {
        [id] => program.definition(id),
        _ => None,
    }
}

fn check(program: &Program, omissions: &Omissions) -> Result<(), OmissionsError> {
    if let Some(entry) = omissions.entry_without_evidence() {
        return Err(OmissionsError::NoEvidence { entry });
    }
    let added: BTreeSet<&str> = omissions
        .types
        .iter()
        .map(|entry| entry.name.as_str())
        .chain(omissions.enums.iter().map(|entry| entry.name.as_str()))
        .collect();
    let known = |name: &str| !program.top_level(name).is_empty() || added.contains(name);
    let check_type_name = |entry: &str, element: &str, type_name: &str| {
        if mapped_scalar(type_name).is_some() || known(type_name) {
            Ok(())
        } else if XSD_SCALARS.contains(&type_name) {
            Err(OmissionsError::UnsupportedScalar {
                entry: entry.to_owned(),
                element: element.to_owned(),
                type_name: type_name.to_owned(),
            })
        } else {
            Err(OmissionsError::UnknownTypeName {
                entry: entry.to_owned(),
                element: element.to_owned(),
                type_name: type_name.to_owned(),
            })
        }
    };

    let mut names = BTreeSet::new();
    for entry in &omissions.types {
        let label = entry.entry();
        if !names.insert(entry.name.as_str()) {
            return Err(OmissionsError::Repeated { entry: label });
        }
        if written(program, &entry.name) {
            return Err(OmissionsError::NoLongerAnOmission { entry: label });
        }
        if let Some(base) = &entry.base {
            if !known(base) {
                return Err(OmissionsError::NotDeclared {
                    entry: label,
                    name: base.clone(),
                });
            }
        }
        let mut own = BTreeSet::new();
        for element in &entry.elements {
            if !own.insert(element.name.as_str()) {
                return Err(OmissionsError::Repeated {
                    entry: format!("element `{}.{}`", entry.name, element.name),
                });
            }
            check_type_name(&label, &element.name, &element.type_name)?;
        }
    }
    for entry in &omissions.enums {
        let label = entry.entry();
        if !names.insert(entry.name.as_str()) {
            return Err(OmissionsError::Repeated { entry: label });
        }
        if entry.values.is_empty() {
            return Err(OmissionsError::NoValues { entry: label });
        }
        if written(program, &entry.name) {
            return Err(OmissionsError::NoLongerAnOmission { entry: label });
        }
        if let Some(definition) = single(program, &entry.name) {
            if !is_string_alias(definition) {
                return Err(OmissionsError::WrongKind {
                    entry: label,
                    name: entry.name.clone(),
                    expected: "an alias of string",
                });
            }
        }
    }
    let mut elements = BTreeSet::new();
    for entry in &omissions.elements {
        check_element(program, entry, &mut elements, &check_type_name)?;
    }
    let mut values = BTreeSet::new();
    for entry in &omissions.enum_values {
        let label = entry.entry();
        if !values.insert((entry.enum_name.as_str(), entry.value.as_str())) {
            return Err(OmissionsError::Repeated { entry: label });
        }
        if program.top_level(&entry.enum_name).is_empty() {
            return Err(OmissionsError::NotDeclared {
                entry: label,
                name: entry.enum_name.clone(),
            });
        }
        if let Some(definition) = single(program, &entry.enum_name) {
            let Some(declared) = enum_values(definition) else {
                return Err(OmissionsError::WrongKind {
                    entry: label,
                    name: entry.enum_name.clone(),
                    expected: "an enumeration",
                });
            };
            if declared.contains(&entry.value.as_str()) {
                return Err(OmissionsError::NoLongerAnOmission { entry: label });
            }
        }
    }
    Ok(())
}

fn check_element<'e>(
    program: &Program,
    entry: &'e OmittedElement,
    seen: &mut BTreeSet<(&'e str, &'e str)>,
    check_type_name: &impl Fn(&str, &str, &str) -> Result<(), OmissionsError>,
) -> Result<(), OmissionsError> {
    let label = entry.entry();
    if !seen.insert((entry.on.as_str(), entry.name.as_str())) {
        return Err(OmissionsError::Repeated { entry: label });
    }
    if program.top_level(&entry.on).is_empty() {
        return Err(OmissionsError::NotDeclared {
            entry: label,
            name: entry.on.clone(),
        });
    }
    if let Some(definition) = single(program, &entry.on) {
        let Some(members) = struct_members(definition) else {
            return Err(OmissionsError::WrongKind {
                entry: label,
                name: entry.on.clone(),
                expected: "a struct",
            });
        };
        if members.iter().any(|member| member.name == entry.name) {
            return Err(OmissionsError::NoLongerAnOmission { entry: label });
        }
    }
    check_type_name(&label, &entry.name, &entry.type_name)
}
