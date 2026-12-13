//! [`filter`]: from a raw describe to the committed, standard-only input.

use serde::{Deserialize, Serialize};

use super::{
    DescribeChildRelationship, DescribeField, DescribeFieldType, DescribeSObject, DescribeTypeName,
    SObjectApi, SObjectTarget, ORG_VALUED_PICKLISTS,
};
use crate::categories::SOBJECTS;

/// Reads the raw describe `raw` of one object of `api` and keeps only standard schema that is
/// the same in every org.
///
/// It keeps exactly the members [`DescribeSObject`] reads, so `urls` (which carry the org's
/// My Domain host), `recordTypeInfos` (which carry record type IDs), labels, layouts and
/// every `defaultValue` are dropped by construction. Then it drops, and lists in
/// [`DroppedMembers`]:
///
/// | Dropped | Why |
/// |---|---|
/// | a field whose `custom` is `true` or whose name contains `__` | the org's own schema |
/// | a `referenceTo` target that contains `__` | a custom object of the org |
/// | a child relationship without a name, or whose `childSObject` or `field` contains `__` | not followable in SOQL, or the org's schema |
/// | the `picklistValues` of an unrestricted picklist or of one in [`ORG_VALUED_PICKLISTS`](super::ORG_VALUED_PICKLISTS) | the org's values |
///
/// With [`SObjectTarget::DependentCrate`] the custom and namespaced fields, targets and
/// children are kept, because the records are the user's own; everything else is the same.
///
/// # Errors
///
/// It refuses, rather than drops, what would put an org's data or an unknown shape in the
/// generated code. The checks run in this order, and the first that fails is the one
/// returned:
///
/// | Order | Variant | Cause |
/// |---|---|---|
/// | 1 | [`Parse`](FilterError::Parse) | `raw` is not JSON, or not of the shape [`DescribeSObject`] reads, each field's `type` read as text |
/// | 2 | [`UnknownFieldType`](FilterError::UnknownFieldType) | a field's `type` is not one of the 26 [`DescribeFieldType`](super::DescribeFieldType)s; the first such field in `fields` order |
/// | 3 | [`CustomObject`](FilterError::CustomObject) | for [`SObjectTarget::BusbarSfTypes`], the object's `custom` is `true` or its name contains `__` |
/// | 4 | [`Unlisted`](FilterError::Unlisted) | for [`SObjectTarget::BusbarSfTypes`], the object of `api` is not in [`SOBJECTS`](crate::categories::SOBJECTS) |
/// | 5 | [`HostInValue`](FilterError::HostInValue) | a kept text contains `://`, or a name ending in `.salesforce.com`, `.force.com`, `.salesforce-sites.com` or `.site.com` |
/// | 5 | [`RecordIdInValue`](FilterError::RecordIdInValue) | a kept text is a 15- or 18-character record ID with a valid checksum and at least five digits |
/// | 5 | [`NamespacedName`](FilterError::NamespacedName) | for [`SObjectTarget::BusbarSfTypes`], a kept name or picklist value contains `__` |
///
/// Step 5 runs after the drops. It visits the kept texts in the order they appear in `raw`
/// and runs the three checks on each in the table's order, so the refusal names the first
/// text that fails any of them, by the first check it fails.
///
/// # Member paths
///
/// A refusal names the member that holds the refused text by its path in `raw`: the
/// describe's member names joined by `.`, and an array element by its index in brackets.
/// The index is the element's position in the describe's own array, zero-based, **before**
/// filtering, so the path finds the member in the raw file even when earlier elements were
/// dropped. For example `fields[12].picklistValues[3].value`, `fields[4].referenceTo[1]`,
/// `childRelationships[0].childSObject`, or `associateParentEntity`.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::sobjects::{filter, SObjectApi, SObjectTarget};
///
/// let raw = std::fs::read_to_string("PermissionSetAssignment.json")?;
/// let filtered = filter(&raw, SObjectApi::Rest, SObjectTarget::BusbarSfTypes)?;
/// std::fs::write(
///     "sf-typegen/describe/rest/PermissionSetAssignment.json",
///     serde_json::to_string_pretty(&filtered.describe)?,
/// )?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn filter(
    raw: &str,
    api: SObjectApi,
    target: SObjectTarget,
) -> Result<FilteredDescribe, FilterError> {
    let describe = parse(raw)?;
    check_object(&describe, api, target)?;
    let object = describe.name.clone();
    let rules = Rules::dropping(&object, target);
    scan(&describe, &rules)?;
    let (describe, dropped) = rules.drop_from(describe);
    Ok(FilteredDescribe {
        api,
        describe,
        dropped,
    })
}

/// Checks a committed describe with the rules of [`filter`], refusing what the filter would
/// drop or refuse instead of dropping it: every member is a kept text.
pub(super) fn check_committed(
    describe: &DescribeSObject,
    api: SObjectApi,
    target: SObjectTarget,
) -> Result<(), FilterError> {
    check_object(describe, api, target)?;
    scan(describe, &Rules::keeping(&describe.name, target))
}

/// Steps 1 and 2: reads `raw` as a describe whose field types are all known.
fn parse(raw: &str) -> Result<DescribeSObject, FilterError> {
    let parse_error = |error: serde_json::Error| FilterError::Parse {
        line: error.line(),
        column: error.column(),
        category: error.classify().into(),
    };
    let mut value: serde_json::Value = serde_json::from_str(raw).map_err(parse_error)?;
    let unknown = unknown_field_types(&mut value);
    let Some(first) = unknown else {
        return serde_json::from_str(raw).map_err(parse_error);
    };
    // With every unknown type read as `string`, the rest of the shape is checked first, so a
    // describe that is malformed elsewhere is a `Parse` error, which comes before step 2.
    match serde_json::from_value::<DescribeSObject>(value) {
        Ok(describe) => Err(FilterError::UnknownFieldType {
            object: describe.name,
            member: format!("fields[{}].type", first.index),
            type_name: first.type_name.parse().ok(),
        }),
        Err(_) => Err(serde_json::from_str::<DescribeSObject>(raw).err().map_or(
            FilterError::Parse {
                line: 1,
                column: 1,
                category: ParseErrorCategory::Data,
            },
            parse_error,
        )),
    }
}

/// The first field whose `type` is text that is not one of the 26 describe types.
struct UnknownType {
    index: usize,
    type_name: String,
}

/// Replaces each unknown field type of `value` with `string`, and returns the first.
fn unknown_field_types(value: &mut serde_json::Value) -> Option<UnknownType> {
    let fields = value.get_mut("fields")?.as_array_mut()?;
    let mut first = None;
    for (index, field) in fields.iter_mut().enumerate() {
        let Some(type_member) = field.get_mut("type") else {
            continue;
        };
        let Some(text) = type_member.as_str() else {
            continue;
        };
        let known =
            serde_json::from_value::<DescribeFieldType>(serde_json::Value::from(text)).is_ok();
        if !known {
            if first.is_none() {
                first = Some(UnknownType {
                    index,
                    type_name: text.to_owned(),
                });
            }
            *type_member = serde_json::Value::from("string");
        }
    }
    first
}

/// Steps 3 and 4: the object itself may be generated for `target`.
fn check_object(
    describe: &DescribeSObject,
    api: SObjectApi,
    target: SObjectTarget,
) -> Result<(), FilterError> {
    if target == SObjectTarget::DependentCrate {
        return Ok(());
    }
    if describe.custom || describe.name.contains("__") {
        return Err(FilterError::CustomObject {
            object: describe.name.clone(),
        });
    }
    let listed = SOBJECTS
        .iter()
        .any(|listed| listed.api == api && listed.api_name == describe.name);
    if !listed {
        return Err(FilterError::Unlisted {
            object: describe.name.clone(),
            api,
        });
    }
    Ok(())
}

/// What the filter keeps of one describe.
struct Rules<'a> {
    object: &'a str,
    target: SObjectTarget,
    /// Whether every member is kept, as for a committed describe that is checked, not
    /// filtered.
    keep_all: bool,
}

impl<'a> Rules<'a> {
    fn dropping(object: &'a str, target: SObjectTarget) -> Self {
        Self {
            object,
            target,
            keep_all: false,
        }
    }

    fn keeping(object: &'a str, target: SObjectTarget) -> Self {
        Self {
            object,
            target,
            keep_all: true,
        }
    }

    fn standard_only(&self) -> bool {
        !self.keep_all && self.target == SObjectTarget::BusbarSfTypes
    }

    fn keeps_field(&self, field: &DescribeField) -> bool {
        !self.standard_only() || !(field.custom || field.name.contains("__"))
    }

    fn keeps_target(&self, target: &str) -> bool {
        !self.standard_only() || !target.contains("__")
    }

    fn keeps_child(&self, child: &DescribeChildRelationship) -> bool {
        self.keep_all
            || (child.relationship_name.is_some()
                && (self.target == SObjectTarget::DependentCrate
                    || !(child.child_sobject.contains("__") || child.field.contains("__"))))
    }

    fn keeps_values(&self, field: &DescribeField) -> bool {
        self.keep_all
            || (field.restricted_picklist
                && !ORG_VALUED_PICKLISTS
                    .iter()
                    .any(|picklist| picklist.object == self.object && picklist.field == field.name))
    }

    /// Drops what these rules do not keep, and lists it.
    fn drop_from(&self, mut describe: DescribeSObject) -> (DescribeSObject, DroppedMembers) {
        let mut dropped = DroppedMembers::default();
        let fields = std::mem::take(&mut describe.fields);
        for mut field in fields {
            if !self.keeps_field(&field) {
                dropped.fields.push(field.name);
                continue;
            }
            let targets = std::mem::take(&mut field.reference_to);
            for target in targets {
                if self.keeps_target(&target) {
                    field.reference_to.push(target);
                } else {
                    dropped.reference_targets.push((field.name.clone(), target));
                }
            }
            if !self.keeps_values(&field) && !field.picklist_values.is_empty() {
                field.picklist_values.clear();
                dropped.emptied_picklists.push(field.name.clone());
            }
            describe.fields.push(field);
        }
        let children = std::mem::take(&mut describe.child_relationships);
        for child in children {
            if self.keeps_child(&child) {
                describe.child_relationships.push(child);
            } else if child.relationship_name.is_none() {
                dropped.unnamed_child_relationships += 1;
            } else {
                dropped
                    .custom_child_relationships
                    .push(format!("{}.{}", child.child_sobject, child.field));
            }
        }
        (describe, dropped)
    }
}

/// Step 5: checks every text `rules` keeps, in the order of `raw`, whose members are
/// ordered by name.
fn scan(describe: &DescribeSObject, rules: &Rules<'_>) -> Result<(), FilterError> {
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut text = |member: String, value: Option<&str>| {
        if let Some(value) = value {
            texts.push((member, value.to_owned()));
        }
    };
    text(
        "associateEntityType".to_owned(),
        describe.associate_entity_type.as_deref(),
    );
    text(
        "associateParentEntity".to_owned(),
        describe.associate_parent_entity.as_deref(),
    );
    for (index, child) in describe.child_relationships.iter().enumerate() {
        if !rules.keeps_child(child) {
            continue;
        }
        let at = format!("childRelationships[{index}]");
        text(format!("{at}.childSObject"), Some(&child.child_sobject));
        text(format!("{at}.field"), Some(&child.field));
        text(
            format!("{at}.relationshipName"),
            child.relationship_name.as_deref(),
        );
    }
    for (index, field) in describe.fields.iter().enumerate() {
        if !rules.keeps_field(field) {
            continue;
        }
        let at = format!("fields[{index}]");
        text(
            format!("{at}.compoundFieldName"),
            field.compound_field_name.as_deref(),
        );
        text(
            format!("{at}.extraTypeInfo"),
            field.extra_type_info.as_deref(),
        );
        text(format!("{at}.name"), Some(&field.name));
        if rules.keeps_values(field) {
            for (value_index, value) in field.picklist_values.iter().enumerate() {
                text(
                    format!("{at}.picklistValues[{value_index}].value"),
                    Some(&value.value),
                );
            }
        }
        for (target_index, target) in field.reference_to.iter().enumerate() {
            if rules.keeps_target(target) {
                text(format!("{at}.referenceTo[{target_index}]"), Some(target));
            }
        }
        text(
            format!("{at}.relationshipName"),
            field.relationship_name.as_deref(),
        );
        text(format!("{at}.soapType"), Some(&field.soap_type));
    }
    text("keyPrefix".to_owned(), describe.key_prefix.as_deref());
    text("name".to_owned(), Some(&describe.name));

    let object = || describe.name.clone();
    for (member, value) in texts {
        let value = value.as_str();
        if names_host(value) {
            return Err(FilterError::HostInValue {
                object: object(),
                member,
            });
        }
        if is_record_id(value) {
            return Err(FilterError::RecordIdInValue {
                object: object(),
                member,
            });
        }
        if rules.target == SObjectTarget::BusbarSfTypes && value.contains("__") {
            return Err(FilterError::NamespacedName {
                object: object(),
                member,
            });
        }
    }
    Ok(())
}

/// The host names a kept text may not end in, compared without case.
const HOST_SUFFIXES: [&str; 4] = [
    ".salesforce.com",
    ".force.com",
    ".salesforce-sites.com",
    ".site.com",
];

/// Whether `text` contains `://`, or a name, a run of ASCII letters, digits, `.` and `-`,
/// that ends in one of [`HOST_SUFFIXES`].
pub(super) fn names_host(text: &str) -> bool {
    text.contains("://")
        || text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
            .any(|word| {
                let word = word.to_ascii_lowercase();
                HOST_SUFFIXES.iter().any(|suffix| word.ends_with(suffix))
            })
}

/// Whether `text` is a record ID: 15 or 18 ASCII letters and digits, at least five of them
/// digits, and for 18 the checksum of the first 15.
pub(super) fn is_record_id(text: &str) -> bool {
    const CASE_SENSITIVE_LENGTH: usize = 15;
    const CHECKSUM_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";
    let bytes = text.as_bytes();
    let shaped = (bytes.len() == CASE_SENSITIVE_LENGTH || bytes.len() == 18)
        && bytes.iter().all(u8::is_ascii_alphanumeric)
        && bytes.iter().filter(|byte| byte.is_ascii_digit()).count() >= 5;
    if !shaped {
        return false;
    }
    let (case_sensitive, given) = bytes.split_at(CASE_SENSITIVE_LENGTH);
    given.is_empty()
        || case_sensitive
            .chunks(5)
            .zip(given)
            .all(|(group, checksum)| {
                let index: usize = group
                    .iter()
                    .enumerate()
                    .filter(|(_, byte)| byte.is_ascii_uppercase())
                    .map(|(position, _)| 1 << position)
                    .sum();
                CHECKSUM_ALPHABET.get(index) == Some(checksum)
            })
}

/// The result of [`filter`]: the describe to commit and what was dropped from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilteredDescribe {
    /// The API the describe is of.
    pub api: SObjectApi,
    /// The describe to commit, serialized as it is.
    pub describe: DescribeSObject,
    /// What the filter dropped, for the generation report.
    pub dropped: DroppedMembers,
}

/// What [`filter`] dropped from one describe, beside the members [`DescribeSObject`] does not
/// read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DroppedMembers {
    /// The custom or namespaced fields, by API name.
    pub fields: Vec<String>,
    /// The custom reference targets, as `(field, target)`.
    pub reference_targets: Vec<(String, String)>,
    /// The child relationships without a name.
    pub unnamed_child_relationships: usize,
    /// The child relationships to custom objects or through custom fields, by
    /// `childSObject.field`.
    pub custom_child_relationships: Vec<String>,
    /// The picklists whose values were emptied, by field API name.
    pub emptied_picklists: Vec<String>,
}

/// Why [`filter`] refused a describe.
///
/// No variant holds text taken from a describe's values, so what an org put in a describe
/// never reaches a log. What a variant holds instead:
///
/// | Held | Where it comes from |
/// |---|---|
/// | `object` | the object's `name`, once the object passed [`Parse`](Self::Parse) |
/// | `member` | a [member path](filter#member-paths): describe member names and indexes |
/// | `line`, `column`, [`ParseErrorCategory`] | the position and kind of a parse error, never its message, which can quote the text |
/// | [`DescribeTypeName`] | a field's `type`, only when it is 1 to 32 ASCII letters |
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FilterError {
    /// The text is not JSON, or not of the shape [`DescribeSObject`] reads.
    #[error("the describe does not parse: {category:?} error at line {line}, column {column}")]
    Parse {
        /// The line of the error, one-based, as `serde_json` counts it.
        line: usize,
        /// The column of the error, one-based, as `serde_json` counts it.
        column: usize,
        /// The kind of error.
        category: ParseErrorCategory,
    },
    /// A field's `type` is not one of the 26
    /// [`DescribeFieldType`](super::DescribeFieldType)s, so the generator has no Rust type
    /// for it; it is refused, never mapped to text.
    #[error("{object}: {member} is a field type the generator does not know")]
    UnknownFieldType {
        /// The object's API name.
        object: String,
        /// The path of the field's `type`, such as `fields[7].type`.
        member: String,
        /// The type's name, or `None` when the text is not a [`DescribeTypeName`], so it is
        /// not held.
        type_name: Option<DescribeTypeName>,
    },
    /// The object is not in [`SOBJECTS`](crate::categories::SOBJECTS) for its API.
    #[error("{object} ({api:?}) is not a listed object")]
    Unlisted {
        /// The object's API name.
        object: String,
        /// The API of the describe.
        api: SObjectApi,
    },
    /// The object is custom, or its name contains `__`.
    #[error("{object} is a custom object")]
    CustomObject {
        /// The object's API name.
        object: String,
    },
    /// A kept text names a host.
    #[error("{object}: {member} names a host")]
    HostInValue {
        /// The object's API name.
        object: String,
        /// The member's path, such as `fields[12].picklistValues[3].value`.
        member: String,
    },
    /// A kept text is a record ID.
    #[error("{object}: {member} is a record ID")]
    RecordIdInValue {
        /// The object's API name.
        object: String,
        /// The member's path.
        member: String,
    },
    /// A kept name or picklist value contains `__`.
    #[error("{object}: {member} contains a namespace or custom suffix")]
    NamespacedName {
        /// The object's API name.
        object: String,
        /// The member's path.
        member: String,
    },
}

/// The kind of a [`FilterError::Parse`], one variant per `serde_json::error::Category`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ParseErrorCategory {
    /// The text could not be read.
    Io,
    /// The text is not JSON.
    Syntax,
    /// The text is JSON, but not of the shape [`DescribeSObject`] reads.
    Data,
    /// The text ends before the JSON does.
    Eof,
}

impl From<serde_json::error::Category> for ParseErrorCategory {
    fn from(category: serde_json::error::Category) -> Self {
        match category {
            serde_json::error::Category::Io => Self::Io,
            serde_json::error::Category::Syntax => Self::Syntax,
            serde_json::error::Category::Data => Self::Data,
            serde_json::error::Category::Eof => Self::Eof,
        }
    }
}
