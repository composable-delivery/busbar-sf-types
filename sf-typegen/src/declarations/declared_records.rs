//! [`declared_records`]: the declared types of the objects of `ListedSObject::declared_type`,
//! with the field types their declaration decides.

use super::model::{Body, Field, Model, Target, TypeId};
use super::{Multiplicity, Presence, ScalarKind};
use crate::categories::SOBJECTS;
use crate::sobjects::declared_record::{DeclaredRecord, ExtraMember};
use crate::sobjects::{
    DescribeFieldType, DescribeSObject, Equality, SObjectApi, ORG_VALUED_PICKLISTS,
};
use std::collections::{BTreeMap, BTreeSet};

/// Each listed object of `describes` whose `declared_type` is a type of `model`, with that
/// type's id.
///
/// The declaration decides the type of a `complexvalue` field (its declared type) and of a
/// restricted picklist whose declared enum lists exactly the describe's values (that enum);
/// the describe decides every other field. A declared member the describe does not have is
/// kept as declared.
pub(super) fn declared_records(
    model: &Model,
    describes: &[(SObjectApi, &DescribeSObject)],
) -> Vec<(TypeId, DeclaredRecord)> {
    let mut found = Vec::new();
    for listed in SOBJECTS {
        let Some((path, feature)) = listed.declared_type else {
            continue;
        };
        let Some((module, rust_name)) = path.rsplit_once("::") else {
            continue;
        };
        let Some((_, describe)) = describes
            .iter()
            .find(|(api, describe)| *api == listed.api && describe.name == listed.api_name)
        else {
            continue;
        };
        let Some(id) = model
            .types
            .iter()
            .position(|t| t.module == module && t.rust_name == rust_name)
        else {
            continue;
        };
        found.push((
            id,
            declared_record(model, id, describe, module, rust_name, feature),
        ));
    }
    found
}

fn declared_record(
    model: &Model,
    id: TypeId,
    describe: &DescribeSObject,
    module: &str,
    rust_name: &str,
    feature: &str,
) -> DeclaredRecord {
    let members = model.fields(id);
    let mut field_types = BTreeMap::new();
    let mut field_equalities = BTreeMap::new();
    for field in &describe.fields {
        let Some(member) = members.iter().find(|m| m.wire_name == field.name) else {
            continue;
        };
        match field.field_type {
            DescribeFieldType::ComplexValue => {
                field_types.insert(field.name.clone(), member_type(model, member));
                field_equalities.insert(field.name.clone(), member_equality(model, member));
            }
            DescribeFieldType::Picklist if is_value_enum(describe, field) => {
                let Target::Type(target) = member.target else {
                    continue;
                };
                let Some(declared) = model.types.get(target) else {
                    continue;
                };
                let Body::Enum(variants) = &declared.body else {
                    continue;
                };
                let declared_values: BTreeSet<&str> =
                    variants.iter().map(|(_, wire)| wire.as_str()).collect();
                let described: BTreeSet<&str> = field
                    .picklist_values
                    .iter()
                    .map(|value| value.value.as_str())
                    .collect();
                if member.multiplicity == Multiplicity::One && declared_values == described {
                    field_types.insert(field.name.clone(), member_type(model, member));
                    field_equalities.insert(field.name.clone(), member_equality(model, member));
                }
            }
            _ => {}
        }
    }
    let extra_members = members
        .iter()
        .filter(|member| {
            !describe
                .fields
                .iter()
                .any(|field| field.name == member.wire_name)
        })
        .map(|member| {
            let inner = member_type(model, member);
            let optional = member.presence == Presence::Optional;
            ExtraMember {
                ident: member.rust_name.clone(),
                wire_name: member.wire_name.clone(),
                rust_type: if optional {
                    format!("Option<{inner}>")
                } else {
                    inner
                },
                optional,
                equality: member_equality(model, member),
            }
        })
        .collect();
    DeclaredRecord {
        api_name: describe.name.clone(),
        module: module.to_owned(),
        rust_name: rust_name.to_owned(),
        feature: feature.to_owned(),
        field_types,
        field_equalities,
        extra_members,
    }
}

/// The comparison traits of [`member_type`]'s type: the declarations generator derives
/// `PartialEq, Eq, Hash` on an enum and `PartialEq` alone on a struct.
fn member_equality(model: &Model, member: &Field) -> Equality {
    match &member.target {
        Target::Type(target) => match model.types.get(*target).map(|t| &t.body) {
            Some(Body::Enum(_)) => Equality::EqAndHash,
            Some(Body::Struct(_)) => Equality::PartialEqOnly,
            None => Equality::EqOnly,
        },
        Target::Scalar(
            ScalarKind::String
            | ScalarKind::Boolean
            | ScalarKind::Int
            | ScalarKind::Long
            | ScalarKind::Decimal
            | ScalarKind::TemporalValue
            | ScalarKind::XsiValue,
        ) => Equality::EqAndHash,
        Target::Scalar(ScalarKind::Number) => Equality::PartialEqOnly,
        Target::Untyped(..) => Equality::EqOnly,
    }
}

/// Whether the record rule gives `field` of `describe` a value enum: a restricted picklist
/// with listed values whose values are not the org's own.
fn is_value_enum(describe: &DescribeSObject, field: &crate::sobjects::DescribeField) -> bool {
    field.restricted_picklist
        && !field.picklist_values.is_empty()
        && !ORG_VALUED_PICKLISTS
            .iter()
            .any(|picklist| picklist.object == describe.name && picklist.field == field.name)
}

/// The Rust type of `member` without its `Option`, by `crate::` paths.
fn member_type(model: &Model, member: &Field) -> String {
    let mut one = match &member.target {
        Target::Type(target) => model.types.get(*target).map_or_else(
            || "serde_json::Value".to_owned(),
            |t| format!("crate::{}::{}", t.module, t.rust_name),
        ),
        Target::Scalar(ScalarKind::String) => member.text_kind.map_or_else(
            || "String".to_owned(),
            |kind| format!("crate::text::{}", kind.type_name()),
        ),
        Target::Scalar(ScalarKind::Boolean) => "bool".to_owned(),
        Target::Scalar(ScalarKind::Number) => "f64".to_owned(),
        Target::Scalar(ScalarKind::Int) => "i32".to_owned(),
        Target::Scalar(ScalarKind::Long) => "i64".to_owned(),
        Target::Scalar(ScalarKind::Decimal) => "crate::Decimal".to_owned(),
        Target::Scalar(ScalarKind::TemporalValue) => {
            "crate::temporal_value::TemporalValue".to_owned()
        }
        Target::Scalar(ScalarKind::XsiValue) => "crate::xsi_value::XsiValue".to_owned(),
        Target::Untyped(..) => "serde_json::Value".to_owned(),
    };
    if member.boxed {
        one = format!("Box<{one}>");
    }
    match member.multiplicity {
        Multiplicity::One => one,
        Multiplicity::List => format!("Vec<{one}>"),
        Multiplicity::Map => format!("std::collections::BTreeMap<String, {one}>"),
    }
}
