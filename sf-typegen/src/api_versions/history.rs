//! [`ApiVersionHistory`]: the types, fields and enum values that an org shows absent at some
//! API versions.

use super::{ApiVersion, DescribedVersion, VersionRange};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The Metadata API types, fields and enum values that an org's describe replies show absent
/// at some of a run of consecutive covered versions, each with the range of covered versions
/// that [`distill`](Self::distill) gives it: those that declare it, and those next to them
/// that show nothing of it.
///
/// [`distill`](Self::distill) makes it from one [`DescribedVersion`] per covered version, and
/// it is the file `sf-typegen/schema/api-versions.json`, which the declarations generator reads.
/// The file holds names and versions only. It is deterministic: the same replies give the
/// same bytes.
///
/// The replies are evidence of differences between versions and not a complete list of
/// declarations, so the history holds an entry only for what a reply shows absent at a covered
/// version. A type, a field or a value with no entry has no known history:
/// [`type_versions`](Self::type_versions), [`field_versions`](Self::field_versions) and
/// [`value_versions`](Self::value_versions) return `None` for it. Every range of an entry is
/// narrower than the covered versions.
///
/// A field or a value whose range ends before the last covered version is one the org declared
/// at an earlier version and does not declare at the last: [`former_fields`](Self::former_fields)
/// and [`former_values`](Self::former_values) return those of one type or enum.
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
/// let reply = |fields: &[&str]| {
///     let fields: String = fields.iter().map(|name| field(name)).collect();
///     format!("<result>{fields}</result>")
/// };
/// let mut old = DescribedVersion::new(ApiVersion::new(67), listed)?;
/// old.add_value_type("Widget", &reply(&["fullName", "label"]))?;
/// let mut new = DescribedVersion::new(ApiVersion::new(68), listed)?;
/// new.add_value_type("Widget", &reply(&["fullName", "label", "size"]))?;
///
/// let history = ApiVersionHistory::distill("An org", &[old, new])?;
/// let only_new = VersionRange::only(ApiVersion::new(68));
/// assert_eq!(history.field_versions("Widget", "size"), Some(only_new));
/// assert_eq!(history.field_versions("Widget", "label"), None);
/// assert_eq!(history.type_versions("Widget"), None);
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
    /// The range of each type that the replies show absent at a covered version.
    pub types: BTreeMap<String, VersionRange>,
    /// The range of each field that the replies show absent at a covered version, by the name
    /// of its type and then its own.
    pub fields: BTreeMap<String, BTreeMap<String, VersionRange>>,
    /// The range of each enum value that the replies show absent at a covered version, by the
    /// org's name for the enum and then the value.
    pub enum_values: BTreeMap<String, BTreeMap<String, VersionRange>>,
}

impl ApiVersionHistory {
    /// The version of the file's format that this crate writes and reads.
    pub const FORMAT: u64 = 2;

    /// Distills the replies of the covered versions, in any order, into a history whose
    /// [`source`](Self::source) is `source`.
    ///
    /// | Item | Shown absent at a version when |
    /// |---|---|
    /// | a type that a version [lists](DescribedVersion::lists) | that version does not list it and another does |
    /// | a type that a version lists, or that no reply [reaches](DescribedVersion::reaches) | that version [has no reply](DescribedVersion::has_reply) for it and another has |
    /// | a field | that version [describes](DescribedVersion::fields_of) its type without it, and another version describes its type with it |
    /// | an enum value | that version [lists values](DescribedVersion::values_of) for its enum without it, and another version lists it |
    ///
    /// A type that a reply reaches and that no version lists is shown absent nowhere: the field
    /// that reaches it is. A version that does not describe a type shows none of its fields
    /// absent, and a version that lists no value for an enum shows none of its values absent.
    ///
    /// An item shown absent at a version has an entry. Its range runs from the first to the
    /// last version that declares it, and on through the versions next to them that show
    /// nothing of it, as far as a version that shows it absent. A version that shows nothing of
    /// an item and is beyond a version that shows it absent is outside the range.
    ///
    /// # Errors
    ///
    /// Returns [`DistillError::NoVersion`] for no version, [`DistillError::NotConsecutive`]
    /// when the versions are not one run of consecutive versions, and
    /// [`DistillError::NotARange`] for an item that is shown absent at every version, or at a
    /// version between two that declare it.
    pub fn distill(source: &str, described: &[DescribedVersion]) -> Result<Self, DistillError> {
        let mut described: Vec<&DescribedVersion> = described.iter().collect();
        described.sort_by_key(|version| version.version());
        let versions: Vec<ApiVersion> = described.iter().map(|version| version.version()).collect();
        if versions.is_empty() {
            return Err(DistillError::NoVersion);
        }
        if !consecutive(&versions) {
            return Err(DistillError::NotConsecutive { versions });
        }
        let replies = Replies {
            described: &described,
        };
        Ok(Self {
            format: Self::FORMAT,
            source: source.to_owned(),
            versions,
            types: replies.types()?,
            fields: replies.fields()?,
            enum_values: replies.enum_values()?,
        })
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

    /// Returns the range of the type `name`, or `None` when no reply shows it absent.
    #[must_use]
    pub fn type_versions(&self, name: &str) -> Option<VersionRange> {
        self.types.get(name).copied()
    }

    /// Returns the range of the field `field` of the type `owner`, or `None` when no reply
    /// shows it absent.
    #[must_use]
    pub fn field_versions(&self, owner: &str, field: &str) -> Option<VersionRange> {
        self.fields.get(owner)?.get(field).copied()
    }

    /// Returns the range of the value `value` of the enum `owner`, or `None` when no reply
    /// shows it absent.
    #[must_use]
    pub fn value_versions(&self, owner: &str, value: &str) -> Option<VersionRange> {
        self.enum_values.get(owner)?.get(value).copied()
    }

    /// Returns the fields of the type `owner` whose range ends before the last covered
    /// version, each with its range, in name order.
    pub fn former_fields<'h>(
        &'h self,
        owner: &str,
    ) -> impl Iterator<Item = (&'h str, VersionRange)> {
        self.former(self.fields.get(owner))
    }

    /// Returns the values of the enum `owner` whose range ends before the last covered
    /// version, each with its range, in order of their text.
    pub fn former_values<'h>(
        &'h self,
        owner: &str,
    ) -> impl Iterator<Item = (&'h str, VersionRange)> {
        self.former(self.enum_values.get(owner))
    }

    /// The members of `members` whose range ends before the last covered version.
    fn former<'h>(
        &'h self,
        members: Option<&'h BTreeMap<String, VersionRange>>,
    ) -> impl Iterator<Item = (&'h str, VersionRange)> {
        let latest = self.covered().until;
        members
            .into_iter()
            .flatten()
            .filter(move |(_, range)| range.until < latest)
            .map(|(name, range)| (name.as_str(), *range))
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
    /// versions are not a range of covered versions narrower than all of them.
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
        if history.versions.is_empty() || !consecutive(&history.versions) {
            return Err(HistoryReadError::Versions);
        }
        let covered = history.covered();
        let members = history.fields.iter().chain(&history.enum_values);
        let entries = history
            .types
            .iter()
            .map(|(name, range)| (name.clone(), range))
            .chain(members.flat_map(|(owner, members)| {
                members
                    .iter()
                    .map(move |(member, range)| (member_name(owner, member), range))
            }));
        for (name, range) in entries {
            let within = covered.contains(range.since) && covered.contains(range.until);
            if !within || range.since > range.until || *range == covered {
                return Err(HistoryReadError::Range { name });
            }
        }
        Ok(history)
    }
}

/// Whether `versions` is ascending with no version left out or given twice.
fn consecutive(versions: &[ApiVersion]) -> bool {
    versions
        .windows(2)
        .all(|pair| pair[0].major().checked_add(1) == Some(pair[1].major()))
}

/// The name of the member `member` of the type or enum `owner` in an error.
fn member_name(owner: &str, member: &str) -> String {
    format!("{owner}: {member}")
}

/// What the replies of one version show of a type, a field or an enum value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// They declare it.
    Declared,
    /// They show it absent.
    Absent,
    /// They show nothing of it: they do not describe its type, or list no value for its enum.
    Nothing,
}

/// The replies of the covered versions, ascending.
struct Replies<'d> {
    described: &'d [&'d DescribedVersion],
}

impl<'d> Replies<'d> {
    /// The names that `names` gives for any version.
    fn names<I>(&self, names: impl Fn(&'d DescribedVersion) -> I) -> BTreeSet<&'d str>
    where
        I: Iterator<Item = &'d str>,
    {
        self.described
            .iter()
            .flat_map(|version| names(version))
            .collect()
    }

    /// The range of the item `name`, which `shown_at` gives what each version shows of, or
    /// `None` when no version shows it absent.
    ///
    /// The range runs from the first to the last version that declares the item, and on
    /// through the versions next to them that show nothing of it, as far as a version that
    /// shows it absent.
    ///
    /// A version that shows nothing of the item and lies beyond a version that shows it absent
    /// is therefore outside the range: a field that the replies show nothing of at 66.0, absent
    /// at 67.0 and declared at 68.0 has the range 68.0 alone, and is refused at 66.0 with no
    /// reply that shows it absent there. That is accepted: the replies read so far give this
    /// case for four fields, each of a type that is itself absent at 66.0, so the type's own
    /// range already refuses the field's element there.
    fn range(
        &self,
        name: impl FnOnce() -> String,
        shown_at: impl Fn(&'d DescribedVersion) -> Shown,
    ) -> Result<Option<VersionRange>, DistillError> {
        let shown: Vec<Shown> = self
            .described
            .iter()
            .map(|version| shown_at(version))
            .collect();
        if !shown.contains(&Shown::Absent) {
            return Ok(None);
        }
        let declared = |shown: &Shown| *shown == Shown::Declared;
        let ends = shown
            .iter()
            .position(declared)
            .zip(shown.iter().rposition(declared))
            .filter(|(first, last)| !shown[*first..=*last].contains(&Shown::Absent));
        let Some((mut since, mut until)) = ends else {
            let absent = self.described.iter().zip(&shown);
            return Err(DistillError::NotARange {
                name: name(),
                absent: absent
                    .filter(|(_, shown)| **shown == Shown::Absent)
                    .map(|(version, _)| version.version())
                    .collect(),
            });
        };
        while since > 0 && shown[since - 1] == Shown::Nothing {
            since -= 1;
        }
        while until + 1 < shown.len() && shown[until + 1] == Shown::Nothing {
            until += 1;
        }
        Ok(Some(VersionRange {
            since: self.described[since].version(),
            until: self.described[until].version(),
        }))
    }

    /// The range of each member of each owner that a version shows absent. `members_of` gives
    /// the members a version shows for an owner, or `None` when it shows nothing about the
    /// owner.
    fn members(
        &self,
        owners: &BTreeSet<&'d str>,
        members_of: impl Fn(&'d DescribedVersion, &str) -> Option<&'d BTreeSet<String>>,
    ) -> Result<BTreeMap<String, BTreeMap<String, VersionRange>>, DistillError> {
        let mut ranges = BTreeMap::new();
        for owner in owners {
            let members: BTreeSet<&str> = self
                .described
                .iter()
                .filter_map(|version| members_of(version, owner))
                .flatten()
                .map(String::as_str)
                .collect();
            let mut of_owner = BTreeMap::new();
            for member in members {
                let range = self.range(
                    || member_name(owner, member),
                    |version| match members_of(version, owner) {
                        None => Shown::Nothing,
                        Some(members) if members.contains(member) => Shown::Declared,
                        Some(_) => Shown::Absent,
                    },
                )?;
                if let Some(range) = range {
                    of_owner.insert(member.to_owned(), range);
                }
            }
            if !of_owner.is_empty() {
                ranges.insert((*owner).to_owned(), of_owner);
            }
        }
        Ok(ranges)
    }

    fn types(&self) -> Result<BTreeMap<String, VersionRange>, DistillError> {
        let listed = self.names(DescribedVersion::listed_types);
        let replied = self.names(DescribedVersion::replied_types);
        let mut ranges = BTreeMap::new();
        for name in listed.union(&replied) {
            let is_listed = listed.contains(name);
            let reached = self.described.iter().any(|version| version.reaches(name));
            if !is_listed && reached {
                continue;
            }
            let has_reply = replied.contains(name);
            let range = self.range(
                || (*name).to_owned(),
                |version| {
                    let unlisted = is_listed && !version.lists(name);
                    let unanswered = has_reply && !version.has_reply(name);
                    if unlisted || unanswered {
                        Shown::Absent
                    } else {
                        Shown::Declared
                    }
                },
            )?;
            if let Some(range) = range {
                ranges.insert((*name).to_owned(), range);
            }
        }
        Ok(ranges)
    }

    fn fields(&self) -> Result<BTreeMap<String, BTreeMap<String, VersionRange>>, DistillError> {
        let described = self.names(DescribedVersion::described_types);
        self.members(&described, |version, owner| version.fields_of(owner))
    }

    fn enum_values(
        &self,
    ) -> Result<BTreeMap<String, BTreeMap<String, VersionRange>>, DistillError> {
        let enums = self.names(DescribedVersion::enums);
        self.members(&enums, |version, owner| version.values_of(owner))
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
    /// An item is shown absent at every version, or at a version between two that declare it.
    #[error(
        "{name} is shown absent at {}, which leaves no one range of versions that declare it",
        list(absent)
    )]
    NotARange {
        /// The type, or the `Type: field` or `Enum: value`.
        name: String,
        /// The versions the item is shown absent at, ascending.
        absent: Vec<ApiVersion>,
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
    /// An entry's versions are not a range of covered versions, or are all of them.
    #[error("the versions of {name} are not a range narrower than the covered versions")]
    Range {
        /// The type, or the `Type: field` or `Enum: value`.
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

    fn nested(name: &str) -> String {
        format!("<fields><name>{name}</name><soapType>string</soapType></fields>")
    }

    fn values(values: &[&str]) -> String {
        values
            .iter()
            .map(|value| format!("<picklistValues><value>{value}</value></picklistValues>"))
            .collect()
    }

    /// The fields of a reply: `fullName` and then each of `fields`.
    fn reply(fields: &[String]) -> String {
        top("fullName", "string", "") + &fields.concat()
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

    fn distill(described: &[DescribedVersion]) -> ApiVersionHistory {
        ApiVersionHistory::distill("An org", described).expect("distills")
    }

    /// `Widget` in three versions: `size` from 67, `kind` an enum that gains `Square` in 68
    /// and loses `Oval` after 66, `legacy` until 67, and `Gadget` a type that the org answers
    /// a stub for before 68.
    fn three_versions() -> Vec<DescribedVersion> {
        let stub = || ("Gadget", top("fullName", "string", ""));
        let kind = |listed: &[&str]| top("kind", "WidgetKind", &values(listed));
        let plain = |name: &str| top(name, "boolean", "");
        vec![
            version(
                V66,
                &["Widget"],
                &[
                    (
                        "Widget",
                        reply(&[kind(&["Round", "Oval"]), plain("legacy")]),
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
                        reply(&[kind(&["Round"]), plain("legacy"), plain("size")]),
                    ),
                    stub(),
                ],
            ),
            version(
                V68,
                &["Widget"],
                &[
                    (
                        "Widget",
                        reply(&[kind(&["Round", "Square"]), plain("size")]),
                    ),
                    ("Gadget", reply(&[plain("mode")])),
                ],
            ),
        ]
    }

    #[test]
    fn only_what_a_version_shows_absent_has_an_entry() {
        let history = distill(&three_versions());
        assert_eq!(history.format, ApiVersionHistory::FORMAT);
        assert_eq!(history.source, "An org");
        assert_eq!(history.versions, [V66, V67, V68]);
        assert_eq!(history.covered(), range(V66, V68));
        assert_eq!(
            history.types,
            BTreeMap::from([("Gadget".to_owned(), range(V68, V68))])
        );
        // The stubs describe nothing, so no field of Gadget is shown absent.
        assert_eq!(
            history.fields,
            BTreeMap::from([(
                "Widget".to_owned(),
                BTreeMap::from([
                    ("legacy".to_owned(), range(V66, V67)),
                    ("size".to_owned(), range(V67, V68)),
                ])
            )])
        );
        assert_eq!(
            history.enum_values,
            BTreeMap::from([(
                "WidgetKind".to_owned(),
                BTreeMap::from([
                    ("Oval".to_owned(), range(V66, V66)),
                    ("Square".to_owned(), range(V68, V68)),
                ])
            )])
        );
    }

    #[test]
    fn what_no_version_shows_absent_has_no_range() {
        let history = distill(&three_versions());
        assert_eq!(history.type_versions("Widget"), None);
        assert_eq!(history.field_versions("Widget", "fullName"), None);
        assert_eq!(history.field_versions("Widget", "noReplyHasIt"), None);
        assert_eq!(history.field_versions("Gadget", "mode"), None);
        assert_eq!(history.value_versions("WidgetKind", "Round"), None);
        assert_eq!(history.type_versions("DeployResult"), None);
        assert_eq!(history.field_versions("DeployResult", "id"), None);
        assert_eq!(history.value_versions("DeployStatus", "Pending"), None);

        assert_eq!(history.type_versions("Gadget"), Some(range(V68, V68)));
        assert_eq!(
            history.field_versions("Widget", "size"),
            Some(range(V67, V68))
        );
        assert_eq!(
            history.value_versions("WidgetKind", "Square"),
            Some(range(V68, V68))
        );
    }

    #[test]
    fn a_member_whose_range_ends_before_the_last_version_is_a_former_member() {
        let history = distill(&three_versions());
        assert_eq!(
            history.former_fields("Widget").collect::<Vec<_>>(),
            [("legacy", range(V66, V67))]
        );
        assert_eq!(
            history.former_values("WidgetKind").collect::<Vec<_>>(),
            [("Oval", range(V66, V66))]
        );
        assert_eq!(history.former_fields("Gadget").count(), 0);
        assert_eq!(history.former_values("NotAnEnum").count(), 0);
    }

    #[test]
    fn the_order_of_the_versions_given_does_not_matter() {
        let mut reversed = three_versions();
        reversed.reverse();
        assert_eq!(distill(&reversed), distill(&three_versions()));
    }

    #[test]
    fn a_type_that_a_version_does_not_list_and_another_lists_is_absent_there() {
        let full = || ("Widget", reply(&[top("size", "int", "")]));
        let described = [
            // The reply at 67 has every field, and the version does not list the type.
            version(V67, &[], &[full()]),
            version(V68, &["Widget"], &[full()]),
        ];
        let history = distill(&described);
        assert_eq!(history.type_versions("Widget"), Some(range(V68, V68)));
        assert!(history.fields.is_empty());
    }

    #[test]
    fn a_type_with_no_reply_at_a_version_and_one_at_another_is_absent_there() {
        let full = || ("WidgetSettings", reply(&[top("size", "int", "")]));
        let described = [
            version(V66, &[], &[]),
            version(V67, &[], &[("WidgetSettings", String::new())]),
            version(V68, &[], &[full()]),
        ];
        assert_eq!(
            distill(&described).type_versions("WidgetSettings"),
            Some(range(V68, V68))
        );
    }

    #[test]
    fn a_type_that_only_stubs_answer_for_has_no_range() {
        let stub = || ("DeployResult", top("id", "string", ""));
        let described = [version(V67, &[], &[stub()]), version(V68, &[], &[stub()])];
        let history = distill(&described);
        assert_eq!(history.type_versions("DeployResult"), None);
        assert!(history.types.is_empty() && history.fields.is_empty());
    }

    #[test]
    fn a_type_that_a_field_reaches_has_no_range_of_its_own() {
        let own = || ("WidgetPart", reply(&[top("label", "string", "")]));
        let with = reply(&[top("part", "WidgetPart", &nested("label"))]);
        let without = reply(&[top("size", "int", "")]);
        let described = [
            // WidgetPart has no reply at 67, and the field that reaches it is absent there.
            version(V67, &["Widget"], &[("Widget", without)]),
            version(V68, &["Widget"], &[("Widget", with), own()]),
        ];
        let history = distill(&described);
        assert_eq!(history.type_versions("WidgetPart"), None);
        assert_eq!(
            history.field_versions("Widget", "part"),
            Some(range(V68, V68))
        );
    }

    #[test]
    fn a_type_reached_and_not_expanded_shows_none_of_its_fields_absent() {
        let reached = reply(&[top("part", "WidgetPart", "")]);
        let expanded = reply(&[top(
            "part",
            "WidgetPart",
            &(nested("label") + &nested("size")),
        )]);
        let described = [
            version(V67, &["Widget"], &[("Widget", reached)]),
            version(V68, &["Widget"], &[("Widget", expanded)]),
        ];
        let history = distill(&described);
        assert_eq!(history.field_versions("WidgetPart", "label"), None);
        assert!(history.fields.is_empty() && history.types.is_empty());
    }

    #[test]
    fn a_field_is_absent_where_a_nested_description_of_its_type_lacks_it() {
        let part = |fields: &[&str]| {
            let fields: String = fields.iter().map(|name| nested(name)).collect();
            reply(&[top("part", "WidgetPart", &fields)])
        };
        let described = [
            version(V67, &["Widget"], &[("Widget", part(&["label"]))]),
            version(V68, &["Widget"], &[("Widget", part(&["label", "size"]))]),
        ];
        let history = distill(&described);
        assert_eq!(
            history.fields,
            BTreeMap::from([(
                "WidgetPart".to_owned(),
                BTreeMap::from([("size".to_owned(), range(V68, V68))])
            )])
        );
    }

    #[test]
    fn a_field_that_any_description_of_its_type_lists_is_not_absent() {
        // At 67 one description of WidgetPart lacks `size` and another lists it.
        let two = reply(&[
            top("first", "WidgetPart", &nested("label")),
            top("second", "WidgetPart", &(nested("label") + &nested("size"))),
        ]);
        let one = reply(&[
            top("first", "WidgetPart", &(nested("label") + &nested("size"))),
            top("second", "WidgetPart", ""),
        ]);
        let described = [
            version(V67, &["Widget"], &[("Widget", two)]),
            version(V68, &["Widget"], &[("Widget", one)]),
        ];
        assert!(distill(&described).fields.is_empty());
    }

    #[test]
    fn a_stub_shows_no_field_of_its_type_absent() {
        let described = [
            version(
                V67,
                &["Widget"],
                &[("Widget", top("fullName", "string", ""))],
            ),
            version(
                V68,
                &["Widget"],
                &[("Widget", reply(&[top("size", "int", "")]))],
            ),
        ];
        let history = distill(&described);
        assert!(history.fields.is_empty());
        assert_eq!(history.type_versions("Widget"), Some(range(V68, V68)));
    }

    #[test]
    fn a_version_that_lists_no_value_for_an_enum_shows_none_of_its_values_absent() {
        let kind = |listed: &[&str]| reply(&[top("kind", "WidgetKind", &values(listed))]);
        let described = [
            version(V66, &["Widget"], &[("Widget", kind(&["Round"]))]),
            version(V67, &["Widget"], &[("Widget", kind(&[]))]),
            version(V68, &["Widget"], &[("Widget", kind(&["Round", "Square"]))]),
        ];
        let history = distill(&described);
        assert_eq!(
            history.value_versions("WidgetKind", "Square"),
            Some(range(V67, V68))
        );
        assert_eq!(history.value_versions("WidgetKind", "Round"), None);
    }

    #[test]
    fn the_values_of_a_string_field_are_no_evidence() {
        let access = |listed: &[&str]| reply(&[top("access", "string", &values(listed))]);
        let described = [
            version(V67, &["Widget"], &[("Widget", access(&["Get"]))]),
            version(V68, &["Widget"], &[("Widget", access(&["Get", "Post"]))]),
        ];
        assert!(distill(&described).enum_values.is_empty());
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
    fn an_item_absent_between_two_versions_is_refused() {
        let with = reply(&[top("size", "int", "")]);
        let without = reply(&[top("other", "int", "")]);
        let described = [
            version(V66, &["Widget"], &[("Widget", with.clone())]),
            version(V67, &["Widget"], &[("Widget", without)]),
            version(V68, &["Widget"], &[("Widget", with)]),
        ];
        let error = ApiVersionHistory::distill("An org", &described).expect_err("not a range");
        // `other` is absent at 66.0 and 68.0, which leaves one range; `size` is not.
        assert_eq!(
            error,
            DistillError::NotARange {
                name: "Widget: size".to_owned(),
                absent: vec![V67]
            }
        );
        assert_eq!(
            error.to_string(),
            "Widget: size is shown absent at 67.0, which leaves no one range of versions that declare it"
        );
    }

    #[test]
    fn a_version_that_shows_nothing_beyond_one_that_shows_absence_is_outside_the_range() {
        let stub = top("fullName", "string", "");
        let without = reply(&[top("label", "string", "")]);
        let with = reply(&[top("label", "string", ""), top("size", "int", "")]);
        // 66.0 does not describe Widget, 67.0 describes it without `size`, 68.0 with it.
        let added = [
            version(V66, &["Widget"], &[("Widget", stub.clone())]),
            version(V67, &["Widget"], &[("Widget", without.clone())]),
            version(V68, &["Widget"], &[("Widget", with.clone())]),
        ];
        assert_eq!(
            distill(&added).field_versions("Widget", "size"),
            Some(range(V68, V68))
        );
        // 66.0 describes Widget with `size`, 67.0 without it, and 68.0 does not describe it.
        let removed = [
            version(V66, &["Widget"], &[("Widget", with)]),
            version(V67, &["Widget"], &[("Widget", without)]),
            version(V68, &["Widget"], &[("Widget", stub)]),
        ];
        assert_eq!(
            distill(&removed).field_versions("Widget", "size"),
            Some(range(V66, V66))
        );
    }

    #[test]
    fn a_type_absent_at_every_version_is_refused() {
        // 67 has the reply and does not list the type; 68 lists it and has a stub.
        let described = [
            version(V67, &[], &[("Widget", reply(&[top("size", "int", "")]))]),
            version(V68, &["Widget"], &[("Widget", String::new())]),
        ];
        assert_eq!(
            ApiVersionHistory::distill("An org", &described),
            Err(DistillError::NotARange {
                name: "Widget".to_owned(),
                absent: vec![V67, V68]
            })
        );
    }

    #[test]
    fn the_json_is_read_back_and_is_the_same_for_the_same_replies() {
        let history = distill(&three_versions());
        let json = history.to_json().expect("serializes");
        assert!(json.ends_with("}\n"));
        assert_eq!(
            ApiVersionHistory::from_json(&json).expect("is read"),
            history
        );
        assert_eq!(
            distill(&three_versions()).to_json().expect("serializes"),
            json
        );
    }

    #[test]
    fn a_file_of_another_format_or_with_another_key_is_refused() {
        let history = distill(&three_versions());
        let mut value = serde_json::to_value(&history).expect("serializes");
        value["format"] = 1.into();
        assert!(matches!(
            ApiVersionHistory::from_json(&value.to_string()),
            Err(HistoryReadError::UnsupportedFormat {
                found: 1,
                supported: 2
            })
        ));
        value["format"] = ApiVersionHistory::FORMAT.into();
        value["extra"] = true.into();
        assert!(matches!(
            ApiVersionHistory::from_json(&value.to_string()),
            Err(HistoryReadError::Json(_))
        ));
    }

    #[test]
    fn a_file_whose_entry_is_not_a_narrower_range_of_covered_versions_is_refused() {
        let history = distill(&three_versions());
        let refused = |range: VersionRange| {
            let mut changed = history.clone();
            changed
                .fields
                .entry("Widget".to_owned())
                .or_default()
                .insert("size".to_owned(), range);
            let json = changed.to_json().expect("serializes");
            matches!(
                ApiVersionHistory::from_json(&json),
                Err(HistoryReadError::Range { name }) if name == "Widget: size"
            )
        };
        assert!(refused(range(V67, ApiVersion::new(69))), "outside");
        assert!(refused(range(V68, V67)), "reversed");
        assert!(refused(range(V66, V68)), "every covered version");

        let mut none = history.clone();
        none.versions.clear();
        let json = none.to_json().expect("serializes");
        assert!(matches!(
            ApiVersionHistory::from_json(&json),
            Err(HistoryReadError::Versions)
        ));
    }
}
