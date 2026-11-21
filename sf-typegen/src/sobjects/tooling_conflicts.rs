//! [`tooling_conflicts`]: where a Tooling object's describe and its declared type differ.

use serde::{Deserialize, Serialize};

use super::{DescribeFieldType, DescribeSObject, RustType};
use crate::declarations::{
    FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
};

/// Returns every difference between the describe of a Tooling object and the type
/// `busbar-sf-types` already declares for it, such as `PackageInstallRequest`, ordered by
/// field API name.
///
/// There is one type per Salesforce object: the describe adds its facts, a descriptor and
/// the `Record` implementation to the declared type instead of generating a second one.
/// Each difference is settled by one rule:
///
/// | [`ConflictKind`] | Settled by | Seen at API 68.0 |
/// |---|---|---|
/// | [`OnlyInDescribe`](ConflictKind::OnlyInDescribe) | the field is added from the describe | none |
/// | [`OnlyInDeclaration`](ConflictKind::OnlyInDeclaration) | kept: it is not a field, such as the REST envelope `attributes` | `PackageInstallRequest.attributes` |
/// | [`TypeDiffers`](ConflictKind::TypeDiffers), describe type not `complexvalue` or `picklist` | the describe's type | `PackageInstallRequest`: 3 datetimes and 3 IDs as `String`; `Password`, `UpgradeType`, `ApexCompileType`, `SkipHandlers` as `serde_json::Value`. `SubscriberPackageVersion`: 4 `int`s as `f64`, 2 IDs as `String` |
/// | [`TypeDiffers`](ConflictKind::TypeDiffers), a restricted `picklist` | the declared enum when its values are the describe's, the describe's value enum otherwise | `PackageInstallSource`, `ReleaseState` declared as `String`; `Package2ContainerOptions`, `InstallValidationStatus` declared as shared enums |
/// | [`TypeDiffers`](ConflictKind::TypeDiffers), describe type `complexvalue` | the declared type, which names the structure the describe does not | `SubscriberPackageVersion.RemoteSiteSettings` and 3 more |
/// | [`PresenceDiffers`](ConflictKind::PresenceDiffers) | an `Option`, as every record field is | every field of `PackageInstallRequest`, declared as a value with `#[serde(default)]` |
///
/// Taking the describe's type changes the declared type's public fields, which the changes
/// report of the declarations records as breaking.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::sobjects::{tooling_conflicts, ConflictKind, DescribeSObject};
///
/// # fn declared() -> sf_typegen::declarations::TypeDescriptor { unimplemented!() }
/// let describe: DescribeSObject = serde_json::from_str(&std::fs::read_to_string(
///     "sf-typegen/describe/tooling/PackageInstallRequest.json",
/// )?)?;
/// for conflict in tooling_conflicts(&describe, &declared()) {
///     println!("{}: {:?}", conflict.field, conflict.kind);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn tooling_conflicts(
    describe: &DescribeSObject,
    declared: &TypeDescriptor,
) -> Vec<ToolingConflict> {
    let mut found: Vec<(String, u8, ConflictKind)> = Vec::new();
    for field in &describe.fields {
        let Some(member) = declared
            .fields
            .iter()
            .find(|member| member.wire_name == field.name)
        else {
            found.push((field.name.clone(), 0, ConflictKind::OnlyInDescribe));
            continue;
        };
        let declared_type = declared_rust_type(member);
        if declared_type != describe_rust_type(describe, field) {
            found.push((
                field.name.clone(),
                1,
                ConflictKind::TypeDiffers {
                    describe: field.field_type,
                    declared: declared_type,
                },
            ));
        }
        if member.presence == Presence::Required {
            found.push((field.name.clone(), 2, ConflictKind::PresenceDiffers));
        }
    }
    for member in &declared.fields {
        if !describe
            .fields
            .iter()
            .any(|field| field.name == member.wire_name)
        {
            found.push((member.wire_name.clone(), 0, ConflictKind::OnlyInDeclaration));
        }
    }
    found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    found
        .into_iter()
        .map(|(field, _, kind)| ToolingConflict {
            object: describe.name.clone(),
            field,
            kind,
        })
        .collect()
}

/// The Rust type a declared member is written as, such as `String` or
/// `Option<PackageInstallRequestStatus>` without its `Option`.
fn declared_rust_type(member: &FieldDescriptor) -> String {
    let one = match &member.target {
        FieldTarget::Type(path) => path.rust_name.clone(),
        FieldTarget::Scalar(ScalarKind::String) => "String".to_owned(),
        FieldTarget::Scalar(ScalarKind::Boolean) => "bool".to_owned(),
        FieldTarget::Scalar(ScalarKind::Number) => "f64".to_owned(),
        FieldTarget::Scalar(ScalarKind::Int) => "i32".to_owned(),
        FieldTarget::Scalar(ScalarKind::Long) => "i64".to_owned(),
        FieldTarget::Scalar(ScalarKind::Decimal) => "rust_decimal::Decimal".to_owned(),
        FieldTarget::Scalar(ScalarKind::DateOrTimestamp) => "DateOrTimestamp".to_owned(),
        FieldTarget::Scalar(ScalarKind::XsiValue) => "XsiValue".to_owned(),
        FieldTarget::Untyped => "serde_json::Value".to_owned(),
    };
    match member.multiplicity {
        Multiplicity::One => one,
        Multiplicity::List => format!("Vec<{one}>"),
        Multiplicity::Map => format!("BTreeMap<String, {one}>"),
    }
}

/// The Rust type the record rule gives `field` of `describe`, as written in a record.
fn describe_rust_type(describe: &DescribeSObject, field: &super::DescribeField) -> String {
    if super::changes::is_secret(&describe.name, field) {
        return "secrecy::SecretString".to_owned();
    }
    match field.field_type {
        DescribeFieldType::Picklist | DescribeFieldType::MultiPicklist
            if field.restricted_picklist && !field.picklist_values.is_empty() =>
        {
            format!("{}{}Value", describe.name, field.name)
        }
        _ => match field.field_type.rust_type() {
            RustType::RecordId => "RecordId",
            RustType::Bool => "bool",
            RustType::String | RustType::Picklist => "String",
            RustType::MultiPicklist => "Vec<String>",
            RustType::I32 => "i32",
            RustType::I64 => "i64",
            RustType::F64 => "f64",
            RustType::Decimal => "rust_decimal::Decimal",
            RustType::Date => "jiff::civil::Date",
            RustType::DateTime => "DateTime",
            RustType::Time => "TimeOfDay",
            RustType::Secret => "secrecy::SecretString",
            RustType::Address => "Address",
            RustType::Location => "Location",
            RustType::Json | RustType::ComplexValue => "serde_json::Value",
        }
        .to_owned(),
    }
}

/// One difference between a Tooling object's describe and its declared type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolingConflict {
    /// The object's API name.
    pub object: String,
    /// The field's wire name.
    pub field: String,
    /// The difference.
    pub kind: ConflictKind,
}

/// How a field of a describe and of a declared type differ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictKind {
    /// The describe has the field and the declaration does not.
    OnlyInDescribe,
    /// The declaration has the member and the describe does not.
    OnlyInDeclaration,
    /// The two give the field different types.
    TypeDiffers {
        /// The describe's type.
        describe: DescribeFieldType,
        /// The declared Rust type, as written in the generated code.
        declared: String,
    },
    /// The declaration holds a value where the record rule holds an `Option`.
    PresenceDiffers,
}
