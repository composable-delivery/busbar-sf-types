//! [`SObjectChanges`]: what a newer describe snapshot changes in the generated records.

use serde::{Deserialize, Serialize};

use super::{DescribeField, DescribeFieldType, DescribeSObject, SObjectApi, SECRET_FIELDS};

/// The differences between two snapshots of the listed objects' describes, such as API
/// versions 68.0 and 69.0, and whether each breaks a caller of the generated records.
///
/// [`to_markdown`](Self::to_markdown) writes it as `CHANGES-sobjects-<old>-<new>.md`, in the
/// form of the crate's `CHANGES-0.0.2.md`.
///
/// # Examples
///
/// ```no_run
/// use sf_typegen::sobjects::{DescribeSObject, SObjectApi, SObjectChanges};
///
/// # fn snapshot(_: &str) -> Vec<(SObjectApi, DescribeSObject)> { Vec::new() }
/// let changes = SObjectChanges::compare(&snapshot("68.0"), &snapshot("69.0"));
/// std::fs::write("CHANGES-sobjects-68.0-69.0.md", changes.to_markdown("68.0", "69.0"))?;
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SObjectChanges {
    /// The objects the newer snapshot has and the older does not.
    pub added_objects: Vec<(SObjectApi, String)>,
    /// The objects the older snapshot has and the newer does not; each is breaking.
    pub removed_objects: Vec<(SObjectApi, String)>,
    /// The changes to each object both snapshots have, ordered by API, then API name; an
    /// object with no change is left out.
    pub objects: Vec<ObjectChanges>,
}

impl SObjectChanges {
    /// Compares the snapshot `old` with `new`.
    #[must_use]
    pub fn compare(
        old: &[(SObjectApi, DescribeSObject)],
        new: &[(SObjectApi, DescribeSObject)],
    ) -> Self {
        fn find<'s>(
            snapshot: &'s [(SObjectApi, DescribeSObject)],
            api: SObjectApi,
            name: &str,
        ) -> Option<&'s DescribeSObject> {
            snapshot
                .iter()
                .find(|(other_api, describe)| *other_api == api && describe.name == name)
                .map(|(_, describe)| describe)
        }
        let mut changes = Self::default();
        let mut old_names: Vec<(SObjectApi, &str)> =
            old.iter().map(|(api, d)| (*api, d.name.as_str())).collect();
        old_names.sort_unstable();
        old_names.dedup();
        let mut new_names: Vec<(SObjectApi, &str)> =
            new.iter().map(|(api, d)| (*api, d.name.as_str())).collect();
        new_names.sort_unstable();
        new_names.dedup();
        for (api, name) in &new_names {
            if !old_names.contains(&(*api, name)) {
                changes.added_objects.push((*api, (*name).to_owned()));
            }
        }
        for (api, name) in &old_names {
            let (Some(before), after) = (find(old, *api, name), find(new, *api, name)) else {
                continue;
            };
            let Some(after) = after else {
                changes.removed_objects.push((*api, (*name).to_owned()));
                continue;
            };
            let object_changes = object_changes(before, after);
            if !object_changes.is_empty() {
                changes.objects.push(ObjectChanges {
                    api: *api,
                    api_name: (*name).to_owned(),
                    changes: object_changes,
                });
            }
        }
        changes
    }

    /// Returns whether [`removed_objects`](Self::removed_objects) is not empty or any change
    /// is [`Compatibility::Breaking`]. An added object is additive.
    #[must_use]
    pub fn is_breaking(&self) -> bool {
        !self.removed_objects.is_empty()
            || self
                .objects
                .iter()
                .flat_map(|object| &object.changes)
                .any(|change| change.compatibility() == Compatibility::Breaking)
    }

    /// Writes the report as Markdown, `\n`-separated, with one blank line between blocks:
    ///
    /// | Block | Text |
    /// |---|---|
    /// | title | `# sObject changes, API <old_version> to <new_version>` |
    /// | verdict | `Breaking: yes` or `Breaking: no`, as [`is_breaking`](Self::is_breaking) |
    /// | added objects, when any | `## Added objects`, then `- <api> <Name>` per object |
    /// | removed objects, when any | `## Removed objects`, then `- **breaking** <api> <Name>` per object |
    /// | each of [`objects`](Self::objects) | `## <api> <Name>`, then one `- <mark> <change>` line per change, in order |
    ///
    /// `<api>` is `rest` or `tooling`; `<mark>` is `**breaking**` or `additive`, as
    /// [`FieldChange::compatibility`]; `<change>` is the change's [`Display`](std::fmt::Display)
    /// text. With no change at all the report is the title and `Breaking: no`. The report ends
    /// without a trailing newline.
    #[must_use]
    pub fn to_markdown(&self, old_version: &str, new_version: &str) -> String {
        let verdict = if self.is_breaking() { "yes" } else { "no" };
        let mut blocks = vec![
            format!("# sObject changes, API {old_version} to {new_version}"),
            format!("Breaking: {verdict}"),
        ];
        if !self.added_objects.is_empty() {
            let mut block = vec!["## Added objects".to_owned()];
            block.extend(
                self.added_objects
                    .iter()
                    .map(|(api, name)| format!("- {} {name}", api_word(*api))),
            );
            blocks.push(block.join("\n"));
        }
        if !self.removed_objects.is_empty() {
            let mut block = vec!["## Removed objects".to_owned()];
            block.extend(
                self.removed_objects
                    .iter()
                    .map(|(api, name)| format!("- **breaking** {} {name}", api_word(*api))),
            );
            blocks.push(block.join("\n"));
        }
        for object in &self.objects {
            let mut block = vec![format!("## {} {}", api_word(object.api), object.api_name)];
            block.extend(object.changes.iter().map(|change| {
                let mark = match change.compatibility() {
                    Compatibility::Breaking => "**breaking**",
                    Compatibility::Additive => "additive",
                };
                format!("- {mark} {change}")
            }));
            blocks.push(block.join("\n"));
        }
        blocks.join("\n\n")
    }
}

/// The changes to one object between two snapshots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectChanges {
    /// The API the object is of.
    pub api: SObjectApi,
    /// The object's API name.
    pub api_name: String,
    /// The changes, ordered by field API name, then kind.
    pub changes: Vec<FieldChange>,
}

/// One change to one field, or to the object's child relationships.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldChange {
    /// A field was added. Additive: records and field enums are `#[non_exhaustive]`.
    FieldAdded {
        /// The field's API name.
        field: String,
    },
    /// A field was removed. Breaking.
    FieldRemoved {
        /// The field's API name.
        field: String,
    },
    /// A field's describe type changed. Breaking: its Rust type changes.
    TypeChanged {
        /// The field's API name.
        field: String,
        /// The older type.
        from: DescribeFieldType,
        /// The newer type.
        to: DescribeFieldType,
    },
    /// One [`FieldFlag`] changed.
    ///
    /// Breaking exactly when the field's [`NewFieldRole`] changed other than from
    /// [`Absent`](NewFieldRole::Absent) to [`Optional`](NewFieldRole::Optional): a field
    /// that leaves `New<Object>`, becomes required (the `new` constructor gains a parameter),
    /// or stops being required (its type becomes an `Option`). Every `FlagChanged` of one
    /// field carries the same two roles, those of the whole older and newer describe.
    FlagChanged {
        /// The field's API name.
        field: String,
        /// The describe member that changed.
        flag: FieldFlag,
        /// Its newer value.
        now: bool,
        /// The field's role in the older `New<Object>`.
        new_before: NewFieldRole,
        /// The field's role in the newer `New<Object>`.
        new_after: NewFieldRole,
    },
    /// A restricted picklist gained a value. Additive: the enum is `#[non_exhaustive]`, and an
    /// older crate reads the value as `Unrecognized`.
    PicklistValueAdded {
        /// The field's API name.
        field: String,
        /// The value.
        value: String,
    },
    /// A restricted picklist lost a value. Breaking: its variant is removed.
    PicklistValueRemoved {
        /// The field's API name.
        field: String,
        /// The value.
        value: String,
    },
    /// A reference gained a target object. Additive.
    ReferenceTargetAdded {
        /// The field's API name.
        field: String,
        /// The target object.
        target: String,
    },
    /// A reference lost a target object. Additive for the types; listed because a policy
    /// over targets changes.
    ReferenceTargetRemoved {
        /// The field's API name.
        field: String,
        /// The target object.
        target: String,
    },
    /// A named child relationship was added. Additive.
    ChildRelationshipAdded {
        /// The relationship name.
        relationship_name: String,
    },
    /// A named child relationship was removed. Breaking for a query that follows it.
    ChildRelationshipRemoved {
        /// The relationship name.
        relationship_name: String,
    },
}

impl FieldChange {
    /// Returns whether the change can break a caller of the generated records, as each
    /// variant's documentation states; it reads only the variant's own facts.
    ///
    /// | Variant | Compatibility |
    /// |---|---|
    /// | `FieldAdded`, `PicklistValueAdded`, `ReferenceTargetAdded`, `ReferenceTargetRemoved`, `ChildRelationshipAdded` | additive |
    /// | `FieldRemoved`, `TypeChanged`, `PicklistValueRemoved`, `ChildRelationshipRemoved` | breaking |
    /// | `FlagChanged` | breaking when `new_before != new_after`, unless they are `Absent` then `Optional` |
    #[must_use]
    pub fn compatibility(&self) -> Compatibility {
        match self {
            Self::FieldAdded { .. }
            | Self::PicklistValueAdded { .. }
            | Self::ReferenceTargetAdded { .. }
            | Self::ReferenceTargetRemoved { .. }
            | Self::ChildRelationshipAdded { .. } => Compatibility::Additive,
            Self::FieldRemoved { .. }
            | Self::TypeChanged { .. }
            | Self::PicklistValueRemoved { .. }
            | Self::ChildRelationshipRemoved { .. } => Compatibility::Breaking,
            Self::FlagChanged {
                new_before,
                new_after,
                ..
            } => {
                let unchanged = new_before == new_after;
                let now_optional =
                    *new_before == NewFieldRole::Absent && *new_after == NewFieldRole::Optional;
                if unchanged || now_optional {
                    Compatibility::Additive
                } else {
                    Compatibility::Breaking
                }
            }
        }
    }
}

impl std::fmt::Display for FieldChange {
    /// Writes the change as one line of the report, names in backticks:
    ///
    /// | Variant | Text |
    /// |---|---|
    /// | `FieldAdded` | ``field `F` added`` |
    /// | `FieldRemoved` | ``field `F` removed`` |
    /// | `TypeChanged` | ``field `F` type `int` to `long` `` (describe names) |
    /// | `FlagChanged` | ``field `F` `createable` now `false` `` |
    /// | `PicklistValueAdded` | ``field `F` value `V` added`` |
    /// | `PicklistValueRemoved` | ``field `F` value `V` removed`` |
    /// | `ReferenceTargetAdded` | ``field `F` target `T` added`` |
    /// | `ReferenceTargetRemoved` | ``field `F` target `T` removed`` |
    /// | `ChildRelationshipAdded` | ``child relationship `R` added`` |
    /// | `ChildRelationshipRemoved` | ``child relationship `R` removed`` |
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FieldAdded { field } => write!(f, "field `{field}` added"),
            Self::FieldRemoved { field } => write!(f, "field `{field}` removed"),
            Self::TypeChanged { field, from, to } => write!(
                f,
                "field `{field}` type `{}` to `{}`",
                describe_name(*from),
                describe_name(*to)
            ),
            Self::FlagChanged {
                field, flag, now, ..
            } => write!(f, "field `{field}` `{}` now `{now}`", flag_name(*flag)),
            Self::PicklistValueAdded { field, value } => {
                write!(f, "field `{field}` value `{value}` added")
            }
            Self::PicklistValueRemoved { field, value } => {
                write!(f, "field `{field}` value `{value}` removed")
            }
            Self::ReferenceTargetAdded { field, target } => {
                write!(f, "field `{field}` target `{target}` added")
            }
            Self::ReferenceTargetRemoved { field, target } => {
                write!(f, "field `{field}` target `{target}` removed")
            }
            Self::ChildRelationshipAdded { relationship_name } => {
                write!(f, "child relationship `{relationship_name}` added")
            }
            Self::ChildRelationshipRemoved { relationship_name } => {
                write!(f, "child relationship `{relationship_name}` removed")
            }
        }
    }
}

/// `rest` or `tooling`, as the report names an API.
fn api_word(api: SObjectApi) -> &'static str {
    match api {
        SObjectApi::Rest => "rest",
        SObjectApi::Tooling => "tooling",
    }
}

/// The describe's own name of `field_type`, such as `int`.
fn describe_name(field_type: DescribeFieldType) -> String {
    serde_json::to_value(field_type)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The describe member name of `flag`, such as `createable`.
fn flag_name(flag: FieldFlag) -> String {
    serde_json::to_value(flag)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The role of `field` of the object `object` in its `New<Object>` type.
pub(super) fn new_field_role(object: &str, field: &DescribeField) -> NewFieldRole {
    if !field.createable || is_secret(object, field) {
        NewFieldRole::Absent
    } else if !field.nillable && !field.defaulted_on_create {
        NewFieldRole::Required
    } else {
        NewFieldRole::Optional
    }
}

/// Whether `field` of `object` holds a secret: its type is `encryptedstring`, or it is in
/// [`SECRET_FIELDS`].
pub(super) fn is_secret(object: &str, field: &DescribeField) -> bool {
    field.field_type == DescribeFieldType::EncryptedString
        || SECRET_FIELDS
            .iter()
            .any(|secret| secret.object == object && secret.field == field.name)
}

/// The changes from `before` to `after` of one object, ordered by field name, then kind,
/// with the child relationships' changes last.
fn object_changes(before: &DescribeSObject, after: &DescribeSObject) -> Vec<FieldChange> {
    let mut by_field: Vec<(String, usize, FieldChange)> = Vec::new();
    let mut push = |field: &str, change: FieldChange| {
        let kind = change_kind(&change);
        by_field.push((field.to_owned(), kind, change));
    };
    for old_field in &before.fields {
        let name = old_field.name.as_str();
        let Some(new_field) = after.fields.iter().find(|f| f.name == name) else {
            push(
                name,
                FieldChange::FieldRemoved {
                    field: name.to_owned(),
                },
            );
            continue;
        };
        if old_field.field_type != new_field.field_type {
            push(
                name,
                FieldChange::TypeChanged {
                    field: name.to_owned(),
                    from: old_field.field_type,
                    to: new_field.field_type,
                },
            );
        }
        let new_before = new_field_role(&before.name, old_field);
        let new_after = new_field_role(&after.name, new_field);
        let flags = [
            (FieldFlag::Nillable, old_field.nillable, new_field.nillable),
            (
                FieldFlag::Createable,
                old_field.createable,
                new_field.createable,
            ),
            (
                FieldFlag::DefaultedOnCreate,
                old_field.defaulted_on_create,
                new_field.defaulted_on_create,
            ),
            (
                FieldFlag::Updateable,
                old_field.updateable,
                new_field.updateable,
            ),
            (
                FieldFlag::Filterable,
                old_field.filterable,
                new_field.filterable,
            ),
        ];
        for (flag, was, now) in flags {
            if was != now {
                push(
                    name,
                    FieldChange::FlagChanged {
                        field: name.to_owned(),
                        flag,
                        now,
                        new_before,
                        new_after,
                    },
                );
            }
        }
        for value in &new_field.picklist_values {
            if !old_field.picklist_values.contains(value) {
                push(
                    name,
                    FieldChange::PicklistValueAdded {
                        field: name.to_owned(),
                        value: value.value.clone(),
                    },
                );
            }
        }
        for value in &old_field.picklist_values {
            if !new_field.picklist_values.contains(value) {
                push(
                    name,
                    FieldChange::PicklistValueRemoved {
                        field: name.to_owned(),
                        value: value.value.clone(),
                    },
                );
            }
        }
        for target in &new_field.reference_to {
            if !old_field.reference_to.contains(target) {
                push(
                    name,
                    FieldChange::ReferenceTargetAdded {
                        field: name.to_owned(),
                        target: target.clone(),
                    },
                );
            }
        }
        for target in &old_field.reference_to {
            if !new_field.reference_to.contains(target) {
                push(
                    name,
                    FieldChange::ReferenceTargetRemoved {
                        field: name.to_owned(),
                        target: target.clone(),
                    },
                );
            }
        }
    }
    for new_field in &after.fields {
        if !before.fields.iter().any(|f| f.name == new_field.name) {
            push(
                &new_field.name,
                FieldChange::FieldAdded {
                    field: new_field.name.clone(),
                },
            );
        }
    }
    // A stable sort keeps describe order among the changes of one kind of one field.
    by_field.sort_by(|(a_field, a_kind, _), (b_field, b_kind, _)| {
        (a_field, a_kind).cmp(&(b_field, b_kind))
    });
    let mut changes: Vec<FieldChange> = by_field.into_iter().map(|(_, _, c)| c).collect();

    let named = |describe: &DescribeSObject| -> Vec<String> {
        let mut names: Vec<String> = describe
            .child_relationships
            .iter()
            .filter_map(|child| child.relationship_name.clone())
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    };
    let (old_children, new_children) = (named(before), named(after));
    for name in &new_children {
        if !old_children.contains(name) {
            changes.push(FieldChange::ChildRelationshipAdded {
                relationship_name: name.clone(),
            });
        }
    }
    for name in &old_children {
        if !new_children.contains(name) {
            changes.push(FieldChange::ChildRelationshipRemoved {
                relationship_name: name.clone(),
            });
        }
    }
    changes
}

/// The position of `change`'s variant among [`FieldChange`]'s, the order of its kind.
fn change_kind(change: &FieldChange) -> usize {
    match change {
        FieldChange::FieldAdded { .. } => 0,
        FieldChange::FieldRemoved { .. } => 1,
        FieldChange::TypeChanged { .. } => 2,
        FieldChange::FlagChanged { .. } => 3,
        FieldChange::PicklistValueAdded { .. } => 4,
        FieldChange::PicklistValueRemoved { .. } => 5,
        FieldChange::ReferenceTargetAdded { .. } => 6,
        FieldChange::ReferenceTargetRemoved { .. } => 7,
        FieldChange::ChildRelationshipAdded { .. } => 8,
        FieldChange::ChildRelationshipRemoved { .. } => 9,
    }
}

/// A describe flag of a field that [`FieldChange::FlagChanged`] reports, serialized as the
/// describe member's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldFlag {
    /// `nillable`.
    Nillable,
    /// `createable`.
    Createable,
    /// `defaultedOnCreate`.
    DefaultedOnCreate,
    /// `updateable`.
    Updateable,
    /// `filterable`.
    Filterable,
}

/// The place of a field in its object's `New<Object>` type, decided from its describe.
///
/// | Role | When |
/// |---|---|
/// | `Absent` | the field is not `createable`, or it is secret (supplied at send) |
/// | `Required` | otherwise, when it is not `nillable` and not `defaultedOnCreate` |
/// | `Optional` | otherwise |
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum NewFieldRole {
    /// Not a field of `New<Object>`.
    Absent,
    /// An `Option` field of `New<Object>`.
    Optional,
    /// A field of `New<Object>` that is not an `Option`, and a parameter of its `new`.
    Required,
}

/// Whether a change can break a caller of the generated records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Compatibility {
    /// Code that compiled against the older records compiles against the newer.
    Additive,
    /// Code that compiled against the older records can fail to compile or to read.
    Breaking,
}
