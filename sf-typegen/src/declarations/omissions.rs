//! The merge of [`Omissions`] into the parsed declarations of a [`Program`].
//!
//! The entries are checked against the declarations and the additions already merged, then
//! merged by the code that merges [`SchemaAdditions`](crate::schema_additions::SchemaAdditions),
//! so an omitted type, element, enumeration or value is, after the merge, indistinguishable
//! from a declared one. A correction then replaces the type of a declared element, and the
//! attributes of the omitted types are recorded in the [`Program`], which the model reads.

use super::additions::{self, enum_values, is_string_alias, mapped_scalar, struct_members};
use super::model::settings_member;
use super::resolution::{MergedInput, Program};
use super::typescript::{Member, TsKind, TsType};
use super::GenerationError;
use crate::schema_additions::{
    Element, Omissions, OmittedCorrection, OmittedDeclaredAttribute, OmittedElement, XSD_SCALARS,
    XSI_VALUE_TYPE,
};
use std::collections::{BTreeMap, BTreeSet};

/// Why [`DeclarationSources::with_omissions`](super::DeclarationSources::with_omissions) could
/// not merge its omissions. Each variant names the entry: a type by its name, an element by
/// its type and name, an enumeration by its name, and a value by its enumeration and value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OmissionsError {
    /// An entry has no `evidence`, or an empty one, and is not a correction that states a
    /// `reference`.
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
    /// An element of the entry is declared as `XsiValue` and repeats, which `XsiValue` does not
    /// hold.
    #[error("{entry} declares the element `{element}` as XsiValue and as a list, which an XsiValue field does not hold")]
    XsiValueRepeats {
        /// The entry.
        entry: String,
        /// The element.
        element: String,
    },
    /// An enumeration entry has no values.
    #[error("{entry} has no values")]
    NoValues {
        /// The entry.
        entry: String,
    },
    /// An attribute of the entry has a type that is not a scalar the generator maps to a
    /// string.
    #[error("{entry} has an attribute `{attribute}` of type `{type_name}`, which is not a scalar that maps to a string")]
    AttributeNotText {
        /// The entry.
        entry: String,
        /// The attribute.
        attribute: String,
        /// The type name.
        type_name: String,
    },
    /// An entry has attributes and a base. The attributes are generated before the elements,
    /// and the elements of a base come before the type's own, so the attributes would follow
    /// elements.
    #[error("{entry} has attributes and a base, which would put the attributes after the elements of the base")]
    AttributesWithBase {
        /// The entry.
        entry: String,
    },
    /// The name of an element, an attribute or the root element of a type is not an ASCII XML
    /// name without a colon: it does not start with an ASCII letter or `_`, has a character
    /// other than ASCII letters and digits, `_`, `.` and `-`, or begins with `xml` in any letter
    /// case, which XML reserves, as `xmlns` does. Such a name is never matched by the XML
    /// reader, is not well-formed XML, or declares a namespace.
    #[error("{entry} has the {kind} name `{name}`, which is not an XML name without a colon: it must start with a letter or `_`, hold only letters, digits, `_`, `.` and `-`, and not begin with `xml` in any letter case")]
    InvalidXmlName {
        /// The entry.
        entry: String,
        /// `element`, `attribute` or `root element`.
        kind: &'static str,
        /// The name.
        name: String,
    },
    /// A correction names an element that its type does not declare.
    #[error(
        "{entry} names an element that `{on}` does not declare, so there is nothing to correct"
    )]
    NothingToCorrect {
        /// The entry.
        entry: String,
        /// The name of the type.
        on: String,
    },
    /// A correction states a declared type that is not the one the source declares.
    #[error("{entry} says the source declares the element as `{stated}`, and it declares it as `{found}`, so the correction is no longer needed or no longer true")]
    DeclaredTypeDiffers {
        /// The entry.
        entry: String,
        /// The type the entry states.
        stated: String,
        /// The type the source declares.
        found: String,
    },
    /// A settings member names a type whose name is not a name followed by `Settings`, so
    /// the type has no member name.
    #[error("{entry} names a type whose name is not a name followed by `Settings`")]
    NotNamedSettings {
        /// The entry.
        entry: String,
    },
    /// A settings member names a type the registry does not list, which is a settings type
    /// without the entry.
    #[error("{entry} names a type the registry does not list as a type of its own, so it is a settings type without the entry: remove it from the omissions file")]
    SettingsMemberNotRegistered {
        /// The entry.
        entry: String,
    },
    /// A correction keeps the type and the list shape the source declares and makes the
    /// element optional, and the source declares the element optional: it is written with `?`,
    /// or `null` or `undefined` is an alternative of its type.
    #[error("{entry} only makes the element optional, and the source declares it optional, so the correction is no longer needed")]
    AlreadyOptional {
        /// The entry.
        entry: String,
    },
}

/// Checks `omissions` against `program` and returns `program` with them merged. An error drops
/// the program, which may be partly merged by then.
pub(super) fn merge(
    mut program: Program,
    omissions: &Omissions,
) -> Result<Program, GenerationError> {
    check(&program, omissions)?;
    program = additions::merge(program, &omissions.to_additions(), MergedInput::Omissions)?;
    merge_checked(&mut program, omissions)?;
    Ok(program)
}

/// Merges `omissions`, which [`check`] accepted against `program`, into it.
fn merge_checked(program: &mut Program, omissions: &Omissions) -> Result<(), GenerationError> {
    program.xsi_values.extend(omissions.xsi_value_elements());
    program.settings_members.extend(
        omissions
            .settings_members
            .iter()
            .map(|entry| entry.type_name.clone()),
    );
    for entry in &omissions.types {
        if !entry.attributes.is_empty() {
            program
                .attributes
                .insert(entry.name.clone(), entry.attributes.len());
        }
    }
    let added: BTreeSet<&str> = omissions
        .types
        .iter()
        .map(|entry| entry.name.as_str())
        .chain(omissions.enums.iter().map(|entry| entry.name.as_str()))
        .collect();
    for entry in &omissions.corrections {
        if only_makes_optional(program, entry) {
            program
                .made_optional
                .insert((entry.on.clone(), entry.name.clone()));
        }
        additions::correct_element(program, &entry.on, &entry.element(), &added)?;
    }
    let mut attributes: BTreeMap<&str, Vec<Element>> = BTreeMap::new();
    for entry in &omissions.attributes {
        attributes
            .entry(entry.on.as_str())
            .or_default()
            .push(entry.element());
    }
    for (owner, elements) in attributes {
        additions::prepend_text_members(program, owner, &elements)?;
        program.attributes.insert(owner.to_owned(), elements.len());
    }
    Ok(())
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
        if mapped_scalar(type_name).is_some() || known(type_name) || type_name == XSI_VALUE_TYPE {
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
        // The name of a type is the name of the root element of a document of the type.
        check_xml_name(&label, "root element", &entry.name)?;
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
        let mut own_attributes = BTreeSet::new();
        let mut own_elements = BTreeSet::new();
        if !entry.attributes.is_empty() && entry.base.is_some() {
            return Err(OmissionsError::AttributesWithBase { entry: label });
        }
        for attribute in &entry.attributes {
            check_xml_name(&label, "attribute", &attribute.name)?;
            if !own_attributes.insert(attribute.name.as_str()) {
                return Err(OmissionsError::Repeated {
                    entry: format!("attribute `{}.{}`", entry.name, attribute.name),
                });
            }
            if !matches!(mapped_scalar(&attribute.type_name), Some(TsKind::String)) {
                return Err(OmissionsError::AttributeNotText {
                    entry: label,
                    attribute: attribute.name.clone(),
                    type_name: attribute.type_name.clone(),
                });
            }
        }
        for element in &entry.elements {
            check_xml_name(&label, "element", &element.name)?;
            if !own_elements.insert(element.name.as_str()) {
                return Err(OmissionsError::Repeated {
                    entry: format!("element `{}.{}`", entry.name, element.name),
                });
            }
            check_type_name(&label, &element.name, &element.type_name)?;
            check_not_repeated_xsi_value(&label, &element.name, &element.type_name, element.list)?;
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
    let mut corrected = BTreeSet::new();
    for entry in &omissions.corrections {
        check_correction(program, entry, &mut corrected, &check_type_name)?;
    }
    let mut attributes = BTreeSet::new();
    for entry in &omissions.attributes {
        check_declared_attribute(program, omissions, entry, &mut attributes)?;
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
    let mut members = BTreeSet::new();
    for entry in &omissions.settings_members {
        let label = entry.entry();
        if !members.insert(entry.type_name.as_str()) {
            return Err(OmissionsError::Repeated { entry: label });
        }
        if settings_member(&entry.type_name).is_none() {
            return Err(OmissionsError::NotNamedSettings { entry: label });
        }
        if !known(&entry.type_name) {
            return Err(OmissionsError::NotDeclared {
                entry: label,
                name: entry.type_name.clone(),
            });
        }
    }
    Ok(())
}

/// Checks an attribute of a declared type: a name that is an XML name, a text type, one entry
/// for each attribute, and a type that a source declares once, as a struct.
fn check_declared_attribute<'e>(
    program: &Program,
    omissions: &Omissions,
    entry: &'e OmittedDeclaredAttribute,
    seen: &mut BTreeSet<(&'e str, &'e str)>,
) -> Result<(), OmissionsError> {
    let label = entry.entry();
    check_xml_name(&label, "attribute", &entry.name)?;
    if !seen.insert((entry.on.as_str(), entry.name.as_str())) {
        return Err(OmissionsError::Repeated { entry: label });
    }
    if !matches!(mapped_scalar(&entry.type_name), Some(TsKind::String)) {
        return Err(OmissionsError::AttributeNotText {
            entry: label,
            attribute: entry.name.clone(),
            type_name: entry.type_name.clone(),
        });
    }
    if omissions
        .types
        .iter()
        .any(|omitted| omitted.name == entry.on)
    {
        return Err(OmissionsError::WrongKind {
            entry: label,
            name: entry.on.clone(),
            expected: "a type the sources declare, not an omitted one",
        });
    }
    if program.top_level(&entry.on).is_empty() {
        return Err(OmissionsError::NotDeclared {
            entry: label,
            name: entry.on.clone(),
        });
    }
    if let Some(definition) = single(program, &entry.on) {
        if struct_members(definition).is_none() {
            return Err(OmissionsError::WrongKind {
                entry: label,
                name: entry.on.clone(),
                expected: "a struct",
            });
        }
    }
    Ok(())
}

/// What the source declares of a member apart from its name.
struct DeclaredShape<'m> {
    /// Whether the member may be absent: it is written with `?`, or `null` or `undefined` is
    /// an alternative of its type.
    optional: bool,
    /// Whether the type is an array.
    list: bool,
    /// The type of one occurrence, without `null` and `undefined`. `None` when the member is
    /// a union of several other types.
    single: Option<&'m TsType>,
}

impl<'m> DeclaredShape<'m> {
    fn of(member: &'m Member) -> Self {
        let absent = |ty: &TsType| matches!(ty.kind, TsKind::Null | TsKind::Undefined);
        let (nullable, ty) = match &member.ty.kind {
            TsKind::Union(alternatives) => {
                let mut present = alternatives.iter().filter(|ty| !absent(ty));
                let first = present.next();
                let one = if present.next().is_none() {
                    first
                } else {
                    None
                };
                (alternatives.iter().any(absent), one)
            }
            _ => (false, Some(&member.ty)),
        };
        let (list, single) = match ty.map(|ty| &ty.kind) {
            Some(TsKind::Array(inner) | TsKind::Repeated(inner)) => (true, Some(&**inner)),
            _ => (false, ty),
        };
        Self {
            optional: member.optional || nullable,
            list,
            single,
        }
    }

    /// Whether `entry` gives the member the type and the list shape the source declares, so
    /// that it changes the optionality or nothing.
    fn kept_by(&self, entry: &OmittedCorrection) -> bool {
        self.list == entry.list
            && self
                .single
                .is_some_and(|ty| is_type_named(ty, &entry.type_name))
    }
}

/// Whether the declared type `ty` is the type an entry names `type_name`: the scalar that the
/// name maps to, or a reference to the type of that name without type arguments. The source
/// text of `ty` is not compared, so `number` that an addition made an `int` is `int`. No
/// declared type is [`XSI_VALUE_TYPE`].
fn is_type_named(ty: &TsType, type_name: &str) -> bool {
    if type_name == XSI_VALUE_TYPE {
        return false;
    }
    match (mapped_scalar(type_name), &ty.kind) {
        (Some(TsKind::String), TsKind::String)
        | (Some(TsKind::Boolean), TsKind::Boolean)
        | (Some(TsKind::Any), TsKind::Any) => true,
        (Some(TsKind::Numeric(named)), TsKind::Numeric(declared)) => named == *declared,
        (None, TsKind::Reference { path, args }) => {
            args.is_empty() && matches!(path.as_slice(), [name] if name == type_name)
        }
        _ => false,
    }
}

/// Whether `entry` changes nothing of the member the source declares but its optionality:
/// the source declares the member required, and the entry makes it optional with the declared
/// type and list shape. `false` when no single struct named `entry.on` declares the member.
fn only_makes_optional(program: &Program, entry: &OmittedCorrection) -> bool {
    single(program, &entry.on)
        .and_then(struct_members)
        .and_then(|members| members.into_iter().find(|member| member.name == entry.name))
        .is_some_and(|member| {
            let declared = DeclaredShape::of(member);
            entry.optional && !declared.optional && declared.kept_by(entry)
        })
}

/// Checks a correction against the declarations. The text of the declared type is compared
/// with the entry's `declared`, to detect a source that changed. The entry's `type`, `optional`
/// and `list` describe the corrected element, which replaces the declared type, optionality
/// and list shape together. An entry that keeps the declared type and list shape and makes
/// the element optional is refused when the source declares the element optional, with `?` or
/// with a `null` or `undefined` alternative: it changes nothing.
fn check_correction<'e>(
    program: &Program,
    entry: &'e OmittedCorrection,
    seen: &mut BTreeSet<(&'e str, &'e str)>,
    check_type_name: &impl Fn(&str, &str, &str) -> Result<(), OmissionsError>,
) -> Result<(), OmissionsError> {
    let label = entry.entry();
    check_xml_name(&label, "element", &entry.name)?;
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
        let Some(member) = members.iter().find(|member| member.name == entry.name) else {
            return Err(OmissionsError::NothingToCorrect {
                entry: label,
                on: entry.on.clone(),
            });
        };
        if member.ty.text != entry.declared {
            return Err(OmissionsError::DeclaredTypeDiffers {
                entry: label,
                stated: entry.declared.clone(),
                found: member.ty.text.clone(),
            });
        }
        let declared = DeclaredShape::of(member);
        if entry.optional && declared.optional && declared.kept_by(entry) {
            return Err(OmissionsError::AlreadyOptional { entry: label });
        }
    }
    check_type_name(&label, &entry.name, &entry.type_name)?;
    check_not_repeated_xsi_value(&label, &entry.name, &entry.type_name, entry.list)
}

/// Refuses a `name` of an element, an attribute or a root element, as `kind`, that is not an XML
/// name without a colon: the first character is an ASCII letter or `_`, each other one is an
/// ASCII letter or digit, `_`, `.` or `-`, and the name does not begin with `xml` in any letter
/// case, which XML reserves.
fn check_xml_name(entry: &str, kind: &'static str, name: &str) -> Result<(), OmissionsError> {
    let mut characters = name.chars();
    let starts_well = characters
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    let reserved = name
        .get(..3)
        .is_some_and(|start| start.eq_ignore_ascii_case("xml"));
    if starts_well
        && !reserved
        && characters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    {
        Ok(())
    } else {
        Err(OmissionsError::InvalidXmlName {
            entry: entry.to_owned(),
            kind,
            name: name.to_owned(),
        })
    }
}

/// Refuses an element that is declared as `XsiValue` and repeats.
fn check_not_repeated_xsi_value(
    entry: &str,
    element: &str,
    type_name: &str,
    list: bool,
) -> Result<(), OmissionsError> {
    if list && type_name == XSI_VALUE_TYPE {
        return Err(OmissionsError::XsiValueRepeats {
            entry: entry.to_owned(),
            element: element.to_owned(),
        });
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
    check_xml_name(&label, "element", &entry.name)?;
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
    check_type_name(&label, &entry.name, &entry.type_name)?;
    check_not_repeated_xsi_value(&label, &entry.name, &entry.type_name, entry.list)
}
