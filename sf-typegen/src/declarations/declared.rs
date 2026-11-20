//! [`DeclaredSchema`]: the structs, fields and enumeration values the declarations state,
//! by Salesforce's names.

use super::model::{Body, Model, Target};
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
    /// that cannot be read or parsed, or a name that does not resolve.
    pub fn read(sources: &DeclarationSources) -> Result<Self, GenerationError> {
        let program = Program::read(sources)?;
        let model = Model::build(&program)?;
        let mut schema = Self::default();
        for generated in &model.types {
            let Some(name) = &generated.salesforce_name else {
                continue;
            };
            match &generated.body {
                Body::Enum(variants) => {
                    let values = variants.iter().map(|(_, wire)| wire.clone()).collect();
                    schema.enums.insert(name.clone(), values);
                }
                Body::Struct(fields) => {
                    let bases = generated
                        .bases
                        .iter()
                        .filter_map(|base| model.types.get(*base)?.salesforce_name.clone())
                        .collect();
                    let fields = fields
                        .iter()
                        .map(|field| {
                            let target = match &field.target {
                                Target::Scalar(kind) => DeclaredTarget::Scalar(*kind),
                                Target::Untyped(..) => DeclaredTarget::Untyped,
                                Target::Type(id) => match model.types.get(*id) {
                                    Some(target) => match (&target.salesforce_name, &target.body) {
                                        (Some(name), Body::Enum(_)) => {
                                            DeclaredTarget::Enum(name.clone())
                                        }
                                        (Some(name), Body::Struct(_)) => {
                                            DeclaredTarget::Struct(name.clone())
                                        }
                                        (None, _) => DeclaredTarget::Inline,
                                    },
                                    None => DeclaredTarget::Untyped,
                                },
                            };
                            let declared = DeclaredField {
                                presence: field.presence,
                                multiplicity: field.multiplicity,
                                target,
                            };
                            (field.wire_name.clone(), declared)
                        })
                        .collect();
                    schema
                        .structs
                        .insert(name.clone(), DeclaredStruct { bases, fields });
                }
            }
        }
        Ok(schema)
    }
}
