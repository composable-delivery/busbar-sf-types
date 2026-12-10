//! The child types of a registry that source format writes as documents of their own, and the
//! generated type each one is parsed into.

use super::model::{Body, Model, Target, TypeId};
use super::{ScalarKind, TypeKind, TypePath, UnparsedChild, UnparsedReason};
use crate::registry::raw::{RegistryFile, RegistryType};
use std::collections::{BTreeMap, BTreeSet};

/// The registry type that makes a generated type a document type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Document {
    /// The child type's name, which is the document's root element.
    pub name: String,
    /// The name of the registry type that holds the child.
    pub parent: String,
    /// The child's `uniqueIdElement`.
    pub unique_id_element: Option<String>,
}

/// What [`resolve`] decided for every child type of a registry.
#[derive(Debug, Default)]
pub(super) struct Documents {
    /// The document type each generated type becomes.
    pub types: BTreeMap<TypeId, Document>,
    /// Every child type left out, with the reason, in registry order.
    pub unparsed: Vec<UnparsedChild>,
}

/// A child type whose generated type was found.
struct Candidate {
    document: Document,
    type_id: TypeId,
}

/// Decides which generated type each child type of `registry` makes a document type.
///
/// The rule is the one on [`DeclarationSources::with_registry`](super::DeclarationSources::with_registry).
pub(super) fn resolve(model: &Model, registry: &RegistryFile) -> Documents {
    let mut found = Resolver {
        model,
        candidates: Vec::new(),
        unparsed: Vec::new(),
    };
    for parent in registry.types.values() {
        if let Some(children) = &parent.children {
            let parent_type = found.component_named(&parent.name);
            found.visit(parent, parent_type, children.types.values());
        }
    }
    found.finish()
}

struct Resolver<'m> {
    model: &'m Model,
    candidates: Vec<Candidate>,
    unparsed: Vec<UnparsedChild>,
}

impl Resolver<'_> {
    /// Whether `kind` is parsed by name without a registry.
    fn is_component(kind: TypeKind) -> bool {
        matches!(kind, TypeKind::MetadataComponent | TypeKind::Settings)
    }

    /// The name under which a component or settings type is parsed.
    fn parsed_name(&self, id: TypeId) -> &str {
        let t = &self.model.types[id];
        t.salesforce_name.as_deref().unwrap_or(&t.rust_name)
    }

    /// The one metadata component or settings type that `name` names.
    fn component_named(&self, name: &str) -> Result<TypeId, UnparsedReason> {
        let mut named = self
            .model
            .types
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                Self::is_component(t.kind) && t.salesforce_name.as_deref() == Some(name)
            })
            .map(|(id, _)| id);
        match (named.next(), named.next()) {
            (Some(id), None) => Ok(id),
            (None, _) => Err(UnparsedReason::ParentHasNoType),
            (Some(_), Some(_)) => Err(UnparsedReason::ParentHasSeveralTypes),
        }
    }

    /// Records each of `children` of `parent`, whose generated type is `parent_type`.
    fn visit<'r>(
        &mut self,
        parent: &RegistryType,
        parent_type: Result<TypeId, UnparsedReason>,
        children: impl Iterator<Item = &'r RegistryType>,
    ) {
        for child in children {
            let found = parent_type
                .clone()
                .and_then(|parent_type| self.child_type(parent_type, child));
            match &found {
                Ok(type_id) => self.candidates.push(Candidate {
                    document: Document {
                        name: child.name.clone(),
                        parent: parent.name.clone(),
                        unique_id_element: child.unique_id_element.clone(),
                    },
                    type_id: *type_id,
                }),
                Err(reason) => self.unparsed.push(UnparsedChild {
                    name: child.name.clone(),
                    parent: parent.name.clone(),
                    reason: reason.clone(),
                }),
            }
            if let Some(grandchildren) = &child.children {
                let child_type = self.component_named(&child.name).or_else(|_| {
                    found.clone().map_err(|_| UnparsedReason::ParentLeftOut {
                        parent: child.name.clone(),
                    })
                });
                self.visit(child, child_type, grandchildren.types.values());
            }
        }
    }

    /// The generated type that the field of `parent_type` for `child` holds.
    fn child_type(
        &self,
        parent_type: TypeId,
        child: &RegistryType,
    ) -> Result<TypeId, UnparsedReason> {
        let element = child
            .xml_element_name
            .as_deref()
            .unwrap_or(&child.directory_name);
        let field = self
            .model
            .fields(parent_type)
            .iter()
            .find(|field| field.wire_name == element && !field.attribute)
            .ok_or_else(|| UnparsedReason::NoFieldForElement {
                element: element.to_owned(),
            })?;
        let Target::Type(type_id) = field.target else {
            return Err(UnparsedReason::FieldIsNotAType {
                element: element.to_owned(),
            });
        };
        match self.model.types[type_id].body {
            Body::Struct(_) => Ok(type_id),
            Body::Enum(_) => Err(UnparsedReason::TypeIsAnEnum),
        }
    }

    /// Groups the candidates by generated type and applies the rules that leave a child out.
    fn finish(self) -> Documents {
        let parsed_names: BTreeSet<&str> = (0..self.model.types.len())
            .filter(|id| Self::is_component(self.model.types[*id].kind))
            .map(|id| self.parsed_name(id))
            .collect();
        let mut by_type: BTreeMap<TypeId, Vec<Document>> = BTreeMap::new();
        for candidate in &self.candidates {
            by_type
                .entry(candidate.type_id)
                .or_default()
                .push(candidate.document.clone());
        }
        let mut types = BTreeMap::new();
        let mut unparsed = Vec::new();
        for (type_id, documents) in by_type {
            let kind = self.model.types[type_id].kind;
            let own_name = Self::is_component(kind).then(|| self.parsed_name(type_id));
            let left_out = |document: &Document, reason: UnparsedReason| UnparsedChild {
                name: document.name.clone(),
                parent: document.parent.clone(),
                reason,
            };
            match (own_name, documents.as_slice()) {
                (Some(own_name), _) => {
                    for document in documents.iter().filter(|d| d.name != own_name) {
                        unparsed.push(left_out(
                            document,
                            UnparsedReason::TypeHasAnotherName {
                                name: own_name.to_owned(),
                            },
                        ));
                    }
                }
                (None, [document]) if parsed_names.contains(document.name.as_str()) => {
                    unparsed.push(left_out(document, UnparsedReason::NameTaken));
                }
                (None, [document]) => {
                    types.insert(type_id, document.clone());
                }
                (None, several) => {
                    let names: Vec<String> = several.iter().map(|d| d.name.clone()).collect();
                    for document in several {
                        unparsed.push(left_out(
                            document,
                            UnparsedReason::TypeNamedTwice {
                                names: names.clone(),
                            },
                        ));
                    }
                }
            }
        }
        let mut taken: BTreeMap<&str, usize> = BTreeMap::new();
        for document in types.values() {
            *taken.entry(document.name.as_str()).or_default() += 1;
        }
        let shared: BTreeSet<String> = taken
            .into_iter()
            .filter(|(_, count)| *count > 1)
            .map(|(name, _)| name.to_owned())
            .collect();
        types.retain(|_, document| {
            if !shared.contains(&document.name) {
                return true;
            }
            unparsed.push(UnparsedChild {
                name: document.name.clone(),
                parent: document.parent.clone(),
                reason: UnparsedReason::NameTakenByAnotherDocument,
            });
            false
        });
        unparsed.extend(self.unparsed.iter().cloned());
        unparsed.sort_by(|a, b| (&a.parent, &a.name).cmp(&(&b.parent, &b.name)));
        Documents { types, unparsed }
    }
}

impl Documents {
    /// The facts about each document type, in the order of the document names.
    pub fn facts(&self, model: &Model) -> Vec<super::DocumentType> {
        let mut facts: Vec<super::DocumentType> = self
            .types
            .iter()
            .map(|(id, document)| {
                let t = &model.types[*id];
                super::DocumentType {
                    name: document.name.clone(),
                    parent: document.parent.clone(),
                    rust_type: TypePath {
                        module: t.module.clone(),
                        rust_name: t.rust_name.clone(),
                    },
                }
            })
            .collect();
        facts.sort_by(|a, b| a.name.cmp(&b.name));
        facts
    }
}

/// The field of `fields` whose wire name is `element`, when it holds one string.
pub(super) fn string_field<'f>(
    fields: &'f [super::model::Field],
    element: &str,
) -> Option<&'f super::model::Field> {
    fields.iter().find(|field| {
        field.wire_name == element
            && !field.attribute
            && field.multiplicity == super::Multiplicity::One
            && !field.boxed
            && field.target == Target::Scalar(ScalarKind::String)
    })
}
