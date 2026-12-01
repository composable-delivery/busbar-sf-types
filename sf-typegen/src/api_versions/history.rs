//! [`ApiVersionHistory`]: the API versions each type, field and enum value is declared in.

use super::{ApiVersion, DescribedVersion, VersionRange};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The API versions in which each Metadata API type, field and enum value is declared, over a
/// run of consecutive covered versions.
///
/// [`distill`](Self::distill) makes it from one [`DescribedVersion`] per covered version, and
/// it is the file `sf-typegen/schema/api-versions.json`, which the declarations generator reads.
/// The file holds names and versions only. It is deterministic: the same replies give the
/// same bytes.
///
/// | A name | Its versions |
/// |---|---|
/// | not in [`known_types`](Self::known_types) | the last covered version alone, for the type, its fields and its values |
/// | in `known_types`, with an entry in [`types`](Self::types), [`fields`](Self::fields) or [`enum_values`](Self::enum_values) | the entry |
/// | in `known_types`, with no entry | every covered version |
///
/// [`type_versions`](Self::type_versions), [`field_versions`](Self::field_versions) and
/// [`value_versions`](Self::value_versions) apply the table.
///
/// # Examples
///
/// ```
/// use sf_typegen::api_versions::{ApiVersion, ApiVersionHistory, DescribedVersion, VersionRange};
///
/// let listed = "<result><metadataObjects><xmlName>Widget</xmlName></metadataObjects></result>";
/// let field = |name: &str| {
///     format!("<valueTypeFields><name>{name}</name><soapType>string</soapType></valueTypeFields>")
/// };
/// let mut old = DescribedVersion::new(ApiVersion::new(67), listed)?;
/// old.add_value_type("Widget", &format!("<result>{}</result>", field("label")))?;
/// let mut new = DescribedVersion::new(ApiVersion::new(68), listed)?;
/// new.add_value_type("Widget", &format!("<result>{}{}</result>", field("label"), field("size")))?;
///
/// let history = ApiVersionHistory::distill("An org", &[old, new])?;
/// let only_new = VersionRange::only(ApiVersion::new(68));
/// assert_eq!(history.field_versions("Widget", "label"), history.covered());
/// assert_eq!(history.field_versions("Widget", "size"), only_new);
/// assert_eq!(history.type_versions("DeployResult"), only_new);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiVersionHistory {
    /// The version of the file's format, [`FORMAT`](Self::FORMAT) for a file this crate writes.
    pub format: u64,
    /// The label of the org whose replies were read.
    pub source: String,
    /// The covered versions, consecutive and ascending.
    pub versions: Vec<ApiVersion>,
    /// The name of each type that is described, and of each enum that has values, at a covered
    /// version.
    pub known_types: BTreeSet<String>,
    /// The versions in which each known type or enum exists, when they are not every covered
    /// version.
    pub types: BTreeMap<String, VersionRange>,
    /// The versions in which each field of a known type is declared, by `Type.field`, when they
    /// are not every covered version.
    pub fields: BTreeMap<String, VersionRange>,
    /// The versions in which each value of a known enum is declared, by enum name and value,
    /// when they are not every covered version.
    pub enum_values: BTreeMap<String, BTreeMap<String, VersionRange>>,
    /// The `soapType` of each field that is not declared at the last covered version, by
    /// `Type.field`. Its versions are its entry in [`fields`](Self::fields).
    pub fields_absent_from_latest: BTreeMap<String, String>,
    /// The name of each type that a field's `soapType` names at a covered version and that no
    /// reply describes at any: it is not in [`known_types`](Self::known_types).
    pub reached_not_described: BTreeSet<String>,
}

impl ApiVersionHistory {
    /// The version of the file's format that this crate writes and reads.
    pub const FORMAT: u64 = 1;

    /// Distills the replies of the covered versions, in any order, into a history whose
    /// [`source`](Self::source) is `source`.
    ///
    /// | Item | Declared at a version when |
    /// |---|---|
    /// | a type or an enum | it [exists](DescribedVersion::exists) there |
    /// | a field | the replies of that version [describe](DescribedVersion::fields_of) its type with it |
    /// | an enum value | a field of that version [lists](DescribedVersion::values_of) it for the enum |
    ///
    /// # Errors
    ///
    /// Returns [`DistillError::NoVersion`] for no version, [`DistillError::NotConsecutive`]
    /// when the versions are not one run of consecutive versions,
    /// [`DistillError::TypeAndEnum`] for a name that is described as a type and has values as
    /// an enum, and [`DistillError::Gap`] for an item declared before and after a covered
    /// version and not at it.
    pub fn distill(source: &str, described: &[DescribedVersion]) -> Result<Self, DistillError> {
        let mut described: Vec<&DescribedVersion> = described.iter().collect();
        described.sort_by_key(|version| version.version());
        let versions: Vec<ApiVersion> = described.iter().map(|version| version.version()).collect();
        if versions.is_empty() {
            return Err(DistillError::NoVersion);
        }
        let consecutive = versions
            .windows(2)
            .all(|pair| pair[0].major().checked_add(1) == Some(pair[1].major()));
        if !consecutive {
            return Err(DistillError::NotConsecutive { versions });
        }
        let covered = Covered {
            versions: &versions,
        };

        let structs: BTreeSet<&str> = described
            .iter()
            .flat_map(|version| version.described_types())
            .collect();
        let enums: BTreeSet<&str> = described
            .iter()
            .flat_map(|version| version.enums())
            .collect();
        if let Some(name) = structs.intersection(&enums).next() {
            return Err(DistillError::TypeAndEnum {
                name: (*name).to_owned(),
            });
        }
        let known_types: BTreeSet<String> = structs
            .union(&enums)
            .map(|name| (*name).to_owned())
            .collect();
        let reached_not_described = described
            .iter()
            .flat_map(|version| version.reached_types())
            .filter(|name| !known_types.contains(*name))
            .map(str::to_owned)
            .collect();
        let mut history = Self {
            format: Self::FORMAT,
            source: source.to_owned(),
            versions: versions.clone(),
            known_types,
            types: BTreeMap::new(),
            fields: BTreeMap::new(),
            enum_values: BTreeMap::new(),
            fields_absent_from_latest: BTreeMap::new(),
            reached_not_described,
        };

        for name in structs.union(&enums) {
            let range = covered.range(name, |index| described[index].exists(name))?;
            if range != covered.all() {
                history.types.insert((*name).to_owned(), range);
            }
        }
        for owner in &structs {
            let fields: BTreeMap<&str, &str> = described
                .iter()
                .filter_map(|version| version.fields_of(owner))
                .flatten()
                .map(|(field, soap_type)| (field.as_str(), soap_type.as_str()))
                .collect();
            for (field, soap_type) in fields {
                let key = format!("{owner}.{field}");
                let range = covered.range(&key, |index| {
                    described[index]
                        .fields_of(owner)
                        .is_some_and(|fields| fields.contains_key(field))
                })?;
                if range.until != covered.all().until {
                    history
                        .fields_absent_from_latest
                        .insert(key.clone(), soap_type.to_owned());
                }
                if range != covered.all() {
                    history.fields.insert(key, range);
                }
            }
        }
        for owner in &enums {
            let values: BTreeSet<&str> = described
                .iter()
                .filter_map(|version| version.values_of(owner))
                .flatten()
                .map(String::as_str)
                .collect();
            for value in values {
                let range = covered.range(&format!("{owner}: {value}"), |index| {
                    described[index]
                        .values_of(owner)
                        .is_some_and(|values| values.contains(value))
                })?;
                if range != covered.all() {
                    history
                        .enum_values
                        .entry((*owner).to_owned())
                        .or_default()
                        .insert(value.to_owned(), range);
                }
            }
        }
        Ok(history)
    }

    /// Returns every covered version as one range.
    ///
    /// # Panics
    ///
    /// Panics when [`versions`](Self::versions) is empty, which [`distill`](Self::distill) and
    /// [`from_json`](Self::from_json) never return.
    #[must_use]
    pub fn covered(&self) -> VersionRange {
        match (self.versions.first(), self.versions.last()) {
            (Some(since), Some(until)) => VersionRange {
                since: *since,
                until: *until,
            },
            _ => panic!("a history covers at least one version"),
        }
    }

    /// Returns the versions in which the type or enum `name` exists.
    #[must_use]
    pub fn type_versions(&self, name: &str) -> VersionRange {
        self.versions_of(name, || self.types.get(name))
    }

    /// Returns the versions in which the field `field` of the type `owner` is declared.
    #[must_use]
    pub fn field_versions(&self, owner: &str, field: &str) -> VersionRange {
        self.versions_of(owner, || self.fields.get(&format!("{owner}.{field}")))
    }

    /// Returns the versions in which the value `value` of the enum `owner` is declared.
    #[must_use]
    pub fn value_versions(&self, owner: &str, value: &str) -> VersionRange {
        self.versions_of(owner, || {
            self.enum_values
                .get(owner)
                .and_then(|values| values.get(value))
        })
    }

    /// The versions of an item of the type or enum `owner`, whose entry is `entry` when it has
    /// one.
    fn versions_of<'h>(
        &'h self,
        owner: &str,
        entry: impl FnOnce() -> Option<&'h VersionRange>,
    ) -> VersionRange {
        let covered = self.covered();
        if !self.known_types.contains(owner) {
            return VersionRange::only(covered.until);
        }
        entry().copied().unwrap_or(covered)
    }

    /// Returns the history as pretty-printed JSON ending in a newline.
    ///
    /// # Errors
    ///
    /// Returns the [`serde_json::Error`] of the serializer, which does not happen for this type.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }

    /// Reads a history from JSON written by [`to_json`](Self::to_json).
    ///
    /// # Errors
    ///
    /// Returns [`HistoryReadError::UnsupportedFormat`] when the `format` key is an integer
    /// other than [`FORMAT`](Self::FORMAT), checked before any other key is read,
    /// [`HistoryReadError::Json`] for text that is not JSON, lacks a key or has a key that is
    /// not a field of the file, [`HistoryReadError::Versions`] when the covered versions are
    /// not one run of consecutive versions, and [`HistoryReadError::Range`] for an entry whose
    /// versions are not a range of covered versions.
    pub fn from_json(json: &str) -> Result<Self, HistoryReadError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        if let Some(found) = value.get("format").and_then(serde_json::Value::as_u64) {
            if found != Self::FORMAT {
                return Err(HistoryReadError::UnsupportedFormat {
                    found,
                    supported: Self::FORMAT,
                });
            }
        }
        let history: Self = serde_json::from_value(value)?;
        let consecutive = history
            .versions
            .windows(2)
            .all(|pair| pair[0].major().checked_add(1) == Some(pair[1].major()));
        if history.versions.is_empty() || !consecutive {
            return Err(HistoryReadError::Versions);
        }
        let covered = history.covered();
        let entries = history
            .types
            .iter()
            .chain(&history.fields)
            .map(|(name, range)| (name.clone(), range))
            .chain(history.enum_values.iter().flat_map(|(owner, values)| {
                values
                    .iter()
                    .map(move |(value, range)| (format!("{owner}: {value}"), range))
            }));
        for (name, range) in entries {
            let within = covered.contains(range.since) && covered.contains(range.until);
            if !within || range.since > range.until {
                return Err(HistoryReadError::Range { name });
            }
        }
        Ok(history)
    }
}

/// The covered versions, ascending.
struct Covered<'v> {
    versions: &'v [ApiVersion],
}

impl Covered<'_> {
    /// Every covered version.
    fn all(&self) -> VersionRange {
        VersionRange {
            since: self.versions[0],
            until: self.versions[self.versions.len() - 1],
        }
    }

    /// The versions at which `declared_at`, given a version's index, is true, for the item
    /// `name`.
    fn range(
        &self,
        name: &str,
        declared_at: impl Fn(usize) -> bool,
    ) -> Result<VersionRange, DistillError> {
        let declared: Vec<ApiVersion> = self
            .versions
            .iter()
            .enumerate()
            .filter(|(index, _)| declared_at(*index))
            .map(|(_, version)| *version)
            .collect();
        match (declared.first(), declared.last()) {
            (Some(since), Some(until))
                if usize::from(until.major() - since.major()) + 1 == declared.len() =>
            {
                Ok(VersionRange {
                    since: *since,
                    until: *until,
                })
            }
            _ => Err(DistillError::Gap {
                name: name.to_owned(),
                declared,
            }),
        }
    }
}

/// Why replies were not distilled into an [`ApiVersionHistory`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DistillError {
    /// There is no version.
    #[error("there is no API version to distill")]
    NoVersion,
    /// The versions are not one run of consecutive versions, each given once.
    #[error("the API versions {} are not consecutive", list(versions))]
    NotConsecutive {
        /// The versions, ascending.
        versions: Vec<ApiVersion>,
    },
    /// A name is described as a type at one place and has the values of an enum at another.
    #[error("{name} is described as a type and has values as an enum")]
    TypeAndEnum {
        /// The name.
        name: String,
    },
    /// An item is declared before and after a covered version and not at it, so its versions
    /// are not a range.
    #[error(
        "{name} is declared at {} and not at a version between them",
        list(declared)
    )]
    Gap {
        /// The type, the `Type.field` or the `Enum: value`.
        name: String,
        /// The versions the item is declared at, ascending.
        declared: Vec<ApiVersion>,
    },
}

/// The versions separated by commas.
fn list(versions: &[ApiVersion]) -> String {
    let versions: Vec<String> = versions.iter().map(ApiVersion::to_string).collect();
    versions.join(", ")
}

/// Why the file of an [`ApiVersionHistory`] was not read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HistoryReadError {
    /// The text is not the JSON of a history.
    #[error("the API version history is not valid: {0}")]
    Json(#[from] serde_json::Error),
    /// The file is of a format this crate does not read.
    #[error("the API version history has format {found}, and this crate reads format {supported}")]
    UnsupportedFormat {
        /// The `format` of the file.
        found: u64,
        /// The format this crate reads, [`ApiVersionHistory::FORMAT`].
        supported: u64,
    },
    /// The covered versions are empty or not consecutive and ascending.
    #[error("the covered versions of the API version history are not consecutive")]
    Versions,
    /// An entry's versions are not a range of covered versions.
    #[error("the versions of {name} are not a range of covered versions")]
    Range {
        /// The type, the `Type.field` or the `Enum: value`.
        name: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    const V66: ApiVersion = ApiVersion::new(66);
    const V67: ApiVersion = ApiVersion::new(67);
    const V68: ApiVersion = ApiVersion::new(68);

    fn range(since: ApiVersion, until: ApiVersion) -> VersionRange {
        VersionRange { since, until }
    }

    fn top(name: &str, soap_type: &str, inner: &str) -> String {
        format!(
            "<valueTypeFields>{inner}<name>{name}</name><soapType>{soap_type}</soapType></valueTypeFields>"
        )
    }

    fn values(values: &[&str]) -> String {
        values
            .iter()
            .map(|value| format!("<picklistValues><value>{value}</value></picklistValues>"))
            .collect()
    }

    /// A version that lists `listed` and holds each reply of `replies`, a type name with the
    /// fields of its reply.
    fn version(
        version: ApiVersion,
        listed: &[&str],
        replies: &[(&str, String)],
    ) -> DescribedVersion {
        let names: String = listed
            .iter()
            .map(|name| format!("<metadataObjects><xmlName>{name}</xmlName></metadataObjects>"))
            .collect();
        let mut described =
            DescribedVersion::new(version, &format!("<result>{names}</result>")).expect("listed");
        for (type_name, fields) in replies {
            described
                .add_value_type(type_name, &format!("<result>{fields}</result>"))
                .expect("a reply");
        }
        described
    }

    /// `Widget` in three versions: `size` from 67, `kind` an enum that gains `Square` in 68,
    /// `legacy` until 67, and `Gadget` a type that the org has from 68.
    fn three_versions() -> Vec<DescribedVersion> {
        let name = top("fullName", "string", "");
        let stub = || ("Gadget", name.clone());
        vec![
            version(
                V66,
                &["Widget"],
                &[
                    (
                        "Widget",
                        name.clone()
                            + &top("kind", "WidgetKind", &values(&["Round"]))
                            + &top("legacy", "boolean", ""),
                    ),
                    stub(),
                ],
            ),
            version(
                V67,
                &["Widget"],
                &[
                    (
                        "Widget",
                        name.clone()
                            + &top("kind", "WidgetKind", &values(&["Round"]))
                            + &top("legacy", "boolean", "")
                            + &top("size", "int", ""),
                    ),
                    stub(),
                ],
            ),
            version(
                V68,
                &["Widget", "Gadget"],
                &[
                    (
                        "Widget",
                        name.clone()
                            + &top("kind", "WidgetKind", &values(&["Round", "Square"]))
                            + &top("size", "int", ""),
                    ),
                    (
                        "Gadget",
                        name.clone() + &top("mode", "string", &values(&["A"])),
                    ),
                ],
            ),
        ]
    }

    #[test]
    fn only_what_is_not_declared_in_every_version_has_an_entry() {
        let history = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        assert_eq!(history.source, "An org");
        assert_eq!(history.versions, [V66, V67, V68]);
        assert_eq!(
            history.known_types.iter().collect::<Vec<_>>(),
            ["Gadget", "Widget", "WidgetKind"]
        );
        assert_eq!(
            history.types,
            BTreeMap::from([("Gadget".to_owned(), range(V68, V68))])
        );
        assert_eq!(
            history.fields,
            BTreeMap::from([
                ("Gadget.fullName".to_owned(), range(V68, V68)),
                ("Gadget.mode".to_owned(), range(V68, V68)),
                ("Widget.legacy".to_owned(), range(V66, V67)),
                ("Widget.size".to_owned(), range(V67, V68)),
            ])
        );
        assert_eq!(
            history.enum_values,
            BTreeMap::from([(
                "WidgetKind".to_owned(),
                BTreeMap::from([("Square".to_owned(), range(V68, V68))])
            )])
        );
        assert_eq!(
            history.fields_absent_from_latest,
            BTreeMap::from([("Widget.legacy".to_owned(), "boolean".to_owned())])
        );
    }

    #[test]
    fn the_order_of_the_versions_given_does_not_matter() {
        let mut reversed = three_versions();
        reversed.reverse();
        assert_eq!(
            ApiVersionHistory::distill("An org", &reversed),
            ApiVersionHistory::distill("An org", &three_versions())
        );
    }

    #[test]
    fn a_name_is_looked_up_by_the_table() {
        let history = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        let covered = range(V66, V68);
        let latest = range(V68, V68);
        assert_eq!(history.covered(), covered);
        // Known, with no entry.
        assert_eq!(history.type_versions("Widget"), covered);
        assert_eq!(history.field_versions("Widget", "fullName"), covered);
        assert_eq!(history.field_versions("Widget", "noReplyHasIt"), covered);
        assert_eq!(history.value_versions("WidgetKind", "Round"), covered);
        // Known, with an entry.
        assert_eq!(history.type_versions("Gadget"), latest);
        assert_eq!(history.field_versions("Widget", "size"), range(V67, V68));
        assert_eq!(history.field_versions("Widget", "legacy"), range(V66, V67));
        assert_eq!(history.value_versions("WidgetKind", "Square"), latest);
        // Not known.
        assert_eq!(history.type_versions("DeployResult"), latest);
        assert_eq!(history.field_versions("DeployResult", "id"), latest);
        assert_eq!(history.value_versions("DeployStatus", "Pending"), latest);
    }

    #[test]
    fn a_type_that_is_reached_and_never_described_is_not_known() {
        let reply = top("fullName", "string", "") + &top("deep", "WidgetDeep", "");
        let described = [version(V68, &["Widget"], &[("Widget", reply)])];
        let history = ApiVersionHistory::distill("An org", &described).expect("distills");
        assert!(!history.known_types.contains("WidgetDeep"));
        assert_eq!(
            history.reached_not_described,
            BTreeSet::from(["WidgetDeep".to_owned()])
        );
    }

    #[test]
    fn a_field_is_not_declared_at_a_version_that_does_not_describe_its_type() {
        let part = "<fields><name>label</name><soapType>string</soapType></fields>";
        let reached = top("fullName", "string", "") + &top("part", "WidgetPart", "");
        let expanded = top("fullName", "string", "") + &top("part", "WidgetPart", part);
        let described = [
            version(V67, &["Widget"], &[("Widget", reached)]),
            version(V68, &["Widget"], &[("Widget", expanded)]),
        ];
        let history = ApiVersionHistory::distill("An org", &described).expect("distills");
        assert_eq!(history.type_versions("WidgetPart"), range(V67, V68));
        assert_eq!(
            history.field_versions("WidgetPart", "label"),
            range(V68, V68)
        );
    }

    #[test]
    fn versions_that_are_not_consecutive_are_refused() {
        let described = [version(V66, &[], &[]), version(V68, &[], &[])];
        assert_eq!(
            ApiVersionHistory::distill("An org", &described),
            Err(DistillError::NotConsecutive {
                versions: vec![V66, V68]
            })
        );
        let twice = [version(V66, &[], &[]), version(V66, &[], &[])];
        assert!(matches!(
            ApiVersionHistory::distill("An org", &twice),
            Err(DistillError::NotConsecutive { .. })
        ));
        assert_eq!(
            ApiVersionHistory::distill("An org", &[]),
            Err(DistillError::NoVersion)
        );
    }

    #[test]
    fn an_item_declared_around_a_version_and_not_at_it_is_refused() {
        let with = top("fullName", "string", "") + &top("size", "int", "");
        let without = top("fullName", "string", "") + &top("other", "int", "");
        let described = [
            version(V66, &["Widget"], &[("Widget", with.clone())]),
            version(V67, &["Widget"], &[("Widget", without)]),
            version(V68, &["Widget"], &[("Widget", with)]),
        ];
        assert_eq!(
            ApiVersionHistory::distill("An org", &described),
            Err(DistillError::Gap {
                name: "Widget.size".to_owned(),
                declared: vec![V66, V68]
            })
        );
    }

    #[test]
    fn a_name_that_is_a_type_and_an_enum_is_refused() {
        let part = "<fields><name>label</name><soapType>string</soapType></fields>";
        let reply = top("a", "Both", part) + &top("b", "Both", &values(&["X"]));
        let described = [version(V68, &["Widget"], &[("Widget", reply)])];
        assert_eq!(
            ApiVersionHistory::distill("An org", &described),
            Err(DistillError::TypeAndEnum {
                name: "Both".to_owned()
            })
        );
    }

    #[test]
    fn the_json_is_read_back_and_is_the_same_for_the_same_replies() {
        let history = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        let json = history.to_json().expect("serializes");
        assert!(json.ends_with("}\n"));
        assert_eq!(
            ApiVersionHistory::from_json(&json).expect("is read"),
            history
        );
        let again = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        assert_eq!(again.to_json().expect("serializes"), json);
    }

    #[test]
    fn a_file_of_another_format_or_with_another_key_is_refused() {
        let history = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        let mut value = serde_json::to_value(&history).expect("serializes");
        value["format"] = 2.into();
        assert!(matches!(
            ApiVersionHistory::from_json(&value.to_string()),
            Err(HistoryReadError::UnsupportedFormat {
                found: 2,
                supported: 1
            })
        ));
        value["format"] = 1.into();
        value["extra"] = true.into();
        assert!(matches!(
            ApiVersionHistory::from_json(&value.to_string()),
            Err(HistoryReadError::Json(_))
        ));
    }

    #[test]
    fn a_file_whose_entry_is_outside_the_covered_versions_is_refused() {
        let history = ApiVersionHistory::distill("An org", &three_versions()).expect("distills");
        let mut outside = history.clone();
        outside
            .fields
            .insert("Widget.size".to_owned(), range(V67, ApiVersion::new(69)));
        let json = outside.to_json().expect("serializes");
        assert!(matches!(
            ApiVersionHistory::from_json(&json),
            Err(HistoryReadError::Range { name }) if name == "Widget.size"
        ));
        let mut none = history;
        none.versions.clear();
        let json = none.to_json().expect("serializes");
        assert!(matches!(
            ApiVersionHistory::from_json(&json),
            Err(HistoryReadError::Versions)
        ));
    }
}
