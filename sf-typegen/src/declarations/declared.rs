//! [`DeclaredSchema`]: the structs, fields and enumeration values the declarations state,
//! by Salesforce's names.

use super::model::{Body, Field, Model, Target};
use super::resolution::Program;
use super::{DeclarationSources, GenerationError, Multiplicity, Presence, ScalarKind};
use std::collections::BTreeMap;

/// The structs and enums the declarations of a [`DeclarationSources`] state, each by the name
/// of its TypeScript declaration.
///
/// It is read from the same model the generator writes its types from, so a struct holds the
/// fields of its bases too, and a declaration that the generator does not write as a type is
/// absent. A struct generated from an inline object type has no Salesforce name and is not
/// listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclaredSchema {
    /// Each declared struct, by name.
    pub structs: BTreeMap<String, DeclaredStruct>,
    /// Each declared enum, by name, with its wire values in declaration order.
    pub enums: BTreeMap<String, Vec<String>>,
}

/// One declared struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredStruct {
    /// The names of the structs it directly extends.
    pub bases: Vec<String>,
    /// Every field, its bases' fields included, by wire name.
    pub fields: BTreeMap<String, DeclaredField>,
}

/// One declared field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredField {
    /// Whether the field may be absent.
    pub presence: Presence,
    /// Whether the field holds one value, a list or a map.
    pub multiplicity: Multiplicity,
    /// What each value is.
    pub target: DeclaredTarget,
}

/// What each value of a [`DeclaredField`] is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredTarget {
    /// The struct of that name.
    Struct(String),
    /// The enum of that name.
    Enum(String),
    /// A struct generated from an inline object type.
    Inline,
    /// A scalar.
    Scalar(ScalarKind),
    /// A type the generator cannot write, left as `serde_json::Value`.
    Untyped,
}

impl DeclaredSchema {
    /// Reads every declaration of `sources` the generator would write as a type.
    ///
    /// # Errors
    ///
    /// Returns the [`GenerationError`] that [`DeclarationSources::generate`] returns for a file
    /// that cannot be read or parsed, or a name that does not resolve. It returns
    /// [`GenerationError::DuplicateDeclaredName`] when two generated types have one name,
    /// [`GenerationError::FieldTypeNotGenerated`] for a field that holds a type that was not
    /// generated, and [`GenerationError::BaseNotDeclared`] for a base that is not a generated
    /// type with a name.
    pub fn read(sources: &DeclarationSources) -> Result<Self, GenerationError> {
        let program = Program::read(sources)?;
        let (model, _) = sources.build_model(&program)?;
        Self::from_model(&model)
    }

    fn from_model(model: &Model) -> Result<Self, GenerationError> {
        let mut schema = Self::default();
        for generated in &model.types {
            let Some(name) = &generated.salesforce_name else {
                continue;
            };
            if schema.structs.contains_key(name) || schema.enums.contains_key(name) {
                return Err(GenerationError::DuplicateDeclaredName { name: name.clone() });
            }
            match &generated.body {
                Body::Enum(variants) => {
                    let values = variants.iter().map(|(_, wire)| wire.clone()).collect();
                    schema.enums.insert(name.clone(), values);
                }
                Body::Struct(fields) => {
                    let bases = generated
                        .bases
                        .iter()
                        .map(|base| {
                            model
                                .types
                                .get(*base)
                                .and_then(|base| base.salesforce_name.clone())
                                .ok_or_else(|| GenerationError::BaseNotDeclared {
                                    owner: name.clone(),
                                })
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let fields = fields
                        .iter()
                        .map(|field| {
                            let declared = DeclaredField {
                                presence: field.presence,
                                multiplicity: field.multiplicity,
                                target: declared_target(model, name, field)?,
                            };
                            Ok((field.wire_name.clone(), declared))
                        })
                        .collect::<Result<BTreeMap<_, _>, GenerationError>>()?;
                    schema
                        .structs
                        .insert(name.clone(), DeclaredStruct { bases, fields });
                }
            }
        }
        Ok(schema)
    }
}

/// What `field` of the type named `owner` holds.
fn declared_target(
    model: &Model,
    owner: &str,
    field: &Field,
) -> Result<DeclaredTarget, GenerationError> {
    match &field.target {
        Target::Scalar(kind) => Ok(DeclaredTarget::Scalar(*kind)),
        Target::Untyped(..) => Ok(DeclaredTarget::Untyped),
        Target::Type(id) => {
            let target =
                model
                    .types
                    .get(*id)
                    .ok_or_else(|| GenerationError::FieldTypeNotGenerated {
                        owner: owner.to_owned(),
                        field: field.wire_name.clone(),
                    })?;
            Ok(match (&target.salesforce_name, &target.body) {
                (Some(name), Body::Enum(_)) => DeclaredTarget::Enum(name.clone()),
                (Some(name), Body::Struct(_)) => DeclaredTarget::Struct(name.clone()),
                (None, _) => DeclaredTarget::Inline,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categorizer::Categorizer;
    use crate::declarations::model::GenType;
    use crate::declarations::TypeKind;

    fn struct_type(name: Option<&str>, bases: Vec<usize>, fields: Vec<Field>) -> GenType {
        GenType {
            rust_name: name.unwrap_or("Inline").to_owned(),
            salesforce_name: name.map(str::to_owned),
            feature: "uncategorized".to_owned(),
            module: "uncategorized".to_owned(),
            kind: TypeKind::NestedValue,
            bases,
            body: Body::Struct(fields),
            default: true,
            with_content: false,
            origin: crate::declarations::model::Origin::Generator,
        }
    }

    fn field_of(target: Target) -> Field {
        Field {
            rust_name: "held".to_owned(),
            wire_name: "held".to_owned(),
            attribute: false,
            presence: Presence::Optional,
            multiplicity: Multiplicity::One,
            target,
            boxed: false,
            xsi_always: false,
            text_kind: None,
        }
    }

    fn read(types: Vec<GenType>) -> Result<DeclaredSchema, GenerationError> {
        DeclaredSchema::from_model(&Model {
            types,
            categorizer: Categorizer::default(),
            registered: std::collections::BTreeSet::new(),
            list_semantics: std::collections::BTreeMap::new(),
        })
    }

    #[test]
    fn a_field_that_holds_a_type_outside_the_model_is_an_error_naming_the_field() {
        let error = read(vec![struct_type(
            Some("Owner"),
            Vec::new(),
            vec![field_of(Target::Type(7))],
        )])
        .expect_err("the field's type is not in the model");
        assert!(
            matches!(
                &error,
                GenerationError::FieldTypeNotGenerated { owner, field }
                    if owner == "Owner" && field == "held"
            ),
            "{error}"
        );
    }

    #[test]
    fn a_base_outside_the_model_is_an_error_naming_the_type() {
        let error = read(vec![struct_type(Some("Owner"), vec![7], Vec::new())])
            .expect_err("the base is not in the model");
        assert!(
            matches!(&error, GenerationError::BaseNotDeclared { owner } if owner == "Owner"),
            "{error}"
        );
    }

    #[test]
    fn a_base_without_a_name_is_an_error_naming_the_type() {
        let error = read(vec![
            struct_type(None, Vec::new(), Vec::new()),
            struct_type(Some("Owner"), vec![0], Vec::new()),
        ])
        .expect_err("the base has no name");
        assert!(
            matches!(&error, GenerationError::BaseNotDeclared { owner } if owner == "Owner"),
            "{error}"
        );
    }

    #[test]
    fn two_types_with_one_name_are_an_error_naming_it() {
        let error = read(vec![
            struct_type(Some("Twin"), Vec::new(), Vec::new()),
            struct_type(Some("Twin"), Vec::new(), Vec::new()),
        ])
        .expect_err("the name is held twice");
        assert!(
            matches!(&error, GenerationError::DuplicateDeclaredName { name } if name == "Twin"),
            "{error}"
        );
    }
}
