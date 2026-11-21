//! [`Comparison`]: the additions a WSDL union holds over the declarations, and the
//! [`Disagreement`]s found while comparing.

use super::additions::{AddedType, Element, NumericKind, SchemaAdditions};
use super::wsdl::{Redeclared, WsdlUnion};
use crate::declarations::{DeclaredSchema, DeclaredTarget, Multiplicity, ScalarKind};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A difference between the sources that is reported and not written to the additions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disagreement {
    /// Two WSDL files declare a type's base, or the same element of a type, differently; the
    /// first file's declaration is used.
    Redeclared(Redeclared),
    /// An element both the declarations and the WSDL have, with a different type.
    ElementType {
        /// The type that holds the element.
        owner: String,
        /// The element's name.
        element: String,
        /// The declared type, in words.
        declared: String,
        /// The WSDL's type, in words.
        wsdl: String,
    },
    /// An element both the declarations and the WSDL have, the declarations holding a list or
    /// a map and the WSDL one value. An element
    /// the declarations have as one value and the WSDL as a list is not one: it goes to
    /// [`lists`](SchemaAdditions::lists).
    ElementCardinality {
        /// The type that holds the element.
        owner: String,
        /// The element's name.
        element: String,
        /// Whether the declarations have a list.
        declared_list: bool,
        /// Whether the WSDL has a list.
        wsdl_list: bool,
    },
}

impl Disagreement {
    /// Returns a short name for the kind of disagreement.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Redeclared(redeclared) => match redeclared.element {
                Some(_) => "element declared differently in two files",
                None => "complex type with a different base in two files",
            },
            Self::ElementType { .. } => "element with a different type",
            Self::ElementCardinality { .. } => "element with a different cardinality",
        }
    }
}

impl fmt::Display for Disagreement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let one_or_list = |list: bool| if list { "a list" } else { "one value" };
        match self {
            Self::Redeclared(redeclared) => {
                let what = match &redeclared.element {
                    Some(element) => format!("{}.{element}", redeclared.name),
                    None => format!("{} (base)", redeclared.name),
                };
                write!(
                    f,
                    "{what}: {:?} declares it differently from {:?}, which is kept",
                    redeclared.dropped, redeclared.kept
                )
            }
            Self::ElementType {
                owner,
                element,
                declared,
                wsdl,
            } => write!(
                f,
                "{owner}.{element}: the declarations have {declared}, the WSDL has {wsdl}"
            ),
            Self::ElementCardinality {
                owner,
                element,
                declared_list,
                wsdl_list,
            } => write!(
                f,
                "{owner}.{element}: the declarations have {}, the WSDL has {}",
                one_or_list(*declared_list),
                one_or_list(*wsdl_list)
            ),
        }
    }
}

/// What a WSDL union holds that the declarations lack, with what was not written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// The additions to write.
    pub additions: SchemaAdditions,
    /// The disagreements that were found and not written, in a fixed order.
    pub disagreements: Vec<Disagreement>,
}

impl Comparison {
    /// Compares `union` with `declared`.
    ///
    /// A complex type or enumeration that `declared` lacks goes to
    /// [`types`](SchemaAdditions::types) or [`enums`](SchemaAdditions::enums). For one it has,
    /// an element or value it lacks goes to [`elements`](SchemaAdditions::elements) or
    /// [`enum_values`](SchemaAdditions::enum_values), and an element it types as `number` goes,
    /// with the WSDL's kind, to [`numbers`](SchemaAdditions::numbers). An element it has as one
    /// value that the WSDL has as a list goes to [`lists`](SchemaAdditions::lists). An element
    /// that both have, with a different type or another difference of cardinality, is a
    /// [`Disagreement`].
    #[must_use]
    pub fn of(declared: &DeclaredSchema, union: WsdlUnion) -> Self {
        let mut additions = SchemaAdditions {
            sources: union.sources.clone(),
            ..SchemaAdditions::default()
        };
        let mut disagreements: Vec<Disagreement> = union
            .redeclared
            .iter()
            .cloned()
            .map(Disagreement::Redeclared)
            .collect();
        for (name, wsdl_type) in &union.types {
            let Some(declared_type) = declared.structs.get(name) else {
                additions.types.insert(
                    name.clone(),
                    AddedType {
                        base: wsdl_type.base.clone(),
                        elements: wsdl_type.elements.clone(),
                    },
                );
                continue;
            };
            for element in &wsdl_type.elements {
                let Some(field) = declared_type.fields.get(&element.name) else {
                    additions
                        .elements
                        .entry(name.clone())
                        .or_default()
                        .push(element.clone());
                    continue;
                };
                if !compatible(&field.target, element, &union) {
                    disagreements.push(Disagreement::ElementType {
                        owner: name.clone(),
                        element: element.name.clone(),
                        declared: describe(&field.target),
                        wsdl: wsdl_type_words(element),
                    });
                    continue;
                }
                let declared_list = field.multiplicity != Multiplicity::One;
                if field.multiplicity == Multiplicity::One && element.list {
                    additions
                        .lists
                        .entry(name.clone())
                        .or_default()
                        .insert(element.name.clone());
                } else if declared_list != element.list {
                    disagreements.push(Disagreement::ElementCardinality {
                        owner: name.clone(),
                        element: element.name.clone(),
                        declared_list,
                        wsdl_list: element.list,
                    });
                    continue;
                }
                if field.target == DeclaredTarget::Scalar(ScalarKind::Number) {
                    if let Some(kind) = NumericKind::of_scalar(&element.type_name) {
                        additions
                            .numbers
                            .entry(name.clone())
                            .or_default()
                            .insert(element.name.clone(), kind);
                    }
                }
            }
        }
        for (name, values) in &union.enums {
            match declared.enums.get(name) {
                None => {
                    additions.enums.insert(name.clone(), values.clone());
                }
                Some(declared_values) => {
                    let mut missing: Vec<String> = values
                        .iter()
                        .filter(|value| !declared_values.contains(value))
                        .cloned()
                        .collect();
                    missing.sort();
                    if !missing.is_empty() {
                        additions.enum_values.insert(name.clone(), missing);
                    }
                }
            }
        }
        additions.undeclared = undeclared(&additions, &union);
        Self {
            additions,
            disagreements,
        }
    }
}

/// Every type name that an element of `additions` has as its type and that `union` does not
/// declare, in ascending order.
fn undeclared(additions: &SchemaAdditions, union: &WsdlUnion) -> Vec<String> {
    let elements = additions
        .types
        .values()
        .flat_map(|added| &added.elements)
        .chain(additions.elements.values().flatten());
    elements
        .filter(|element| {
            !element.is_scalar()
                && !union.types.contains_key(&element.type_name)
                && !union.enums.contains_key(&element.type_name)
        })
        .map(|element| element.type_name.clone())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

/// Returns whether the declared `target` can hold what the WSDL says `element` is.
fn compatible(target: &DeclaredTarget, element: &Element, union: &WsdlUnion) -> bool {
    let name = element.type_name.as_str();
    let scalar = element.is_scalar();
    match target {
        DeclaredTarget::Untyped | DeclaredTarget::Scalar(ScalarKind::XsiValue) => true,
        DeclaredTarget::Scalar(ScalarKind::Number) => {
            scalar && NumericKind::of_scalar(name).is_some()
        }
        DeclaredTarget::Scalar(ScalarKind::Int) => scalar && name == "int",
        DeclaredTarget::Scalar(ScalarKind::Long) => scalar && name == "long",
        DeclaredTarget::Scalar(ScalarKind::Decimal) => scalar && name == "double",
        DeclaredTarget::Scalar(ScalarKind::Boolean) => scalar && name == "boolean",
        DeclaredTarget::Scalar(ScalarKind::String) => {
            if scalar {
                matches!(
                    name,
                    "string" | "base64Binary" | "anyURI" | "date" | "dateTime" | "time"
                )
            } else {
                !union.types.contains_key(name)
            }
        }
        DeclaredTarget::Scalar(ScalarKind::DateOrTimestamp) => {
            scalar && matches!(name, "date" | "dateTime" | "time" | "string")
        }
        DeclaredTarget::Struct(declared) | DeclaredTarget::Enum(declared) => {
            !scalar && name == declared
        }
        DeclaredTarget::Inline => !scalar,
    }
}

fn describe(target: &DeclaredTarget) -> String {
    match target {
        DeclaredTarget::Struct(name) => format!("the type {name}"),
        DeclaredTarget::Enum(name) => format!("the enumeration {name}"),
        DeclaredTarget::Inline => "an inline object type".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::String) => "string".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::Boolean) => "boolean".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::Number) => "number".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::Int) => "number of kind int".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::Long) => "number of kind long".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::Decimal) => "number of kind double".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::DateOrTimestamp) => "Date".to_owned(),
        DeclaredTarget::Scalar(ScalarKind::XsiValue) => "an xsi value".to_owned(),
        DeclaredTarget::Untyped => "an untyped value".to_owned(),
    }
}

fn wsdl_type_words(element: &Element) -> String {
    if element.is_scalar() {
        format!("xsd:{}", element.type_name)
    } else {
        format!("the type {}", element.type_name)
    }
}

impl fmt::Display for Comparison {
    /// Writes the count of each section, then each disagreement on one line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let additions = &self.additions;
        writeln!(f, "sources: {}", additions.sources.len())?;
        writeln!(
            f,
            "types: {} ({} elements)",
            additions.types.len(),
            additions
                .types
                .values()
                .map(|added| added.elements.len())
                .sum::<usize>()
        )?;
        writeln!(
            f,
            "elements: {} types, {} elements",
            additions.elements.len(),
            additions.elements.values().map(Vec::len).sum::<usize>()
        )?;
        writeln!(
            f,
            "enums: {} ({} values)",
            additions.enums.len(),
            additions.enums.values().map(Vec::len).sum::<usize>()
        )?;
        writeln!(
            f,
            "enum_values: {} enumerations, {} values",
            additions.enum_values.len(),
            additions.enum_values.values().map(Vec::len).sum::<usize>()
        )?;
        let mut kinds: BTreeMap<NumericKind, usize> = BTreeMap::new();
        for kind in additions.numbers.values().flat_map(BTreeMap::values) {
            *kinds.entry(*kind).or_default() += 1;
        }
        writeln!(
            f,
            "numbers: {} types, {} elements (int {}, long {}, double {})",
            additions.numbers.len(),
            kinds.values().sum::<usize>(),
            kinds.get(&NumericKind::Int).unwrap_or(&0),
            kinds.get(&NumericKind::Long).unwrap_or(&0),
            kinds.get(&NumericKind::Double).unwrap_or(&0)
        )?;
        writeln!(
            f,
            "lists: {} types, {} elements",
            additions.lists.len(),
            additions.lists.values().map(BTreeSet::len).sum::<usize>()
        )?;
        writeln!(
            f,
            "undeclared: {} ({})",
            additions.undeclared.len(),
            additions.undeclared.join(", ")
        )?;
        writeln!(f, "disagreements not written: {}", self.disagreements.len())?;
        for disagreement in &self.disagreements {
            writeln!(f, "  {}: {disagreement}", disagreement.kind())?;
        }
        Ok(())
    }
}
