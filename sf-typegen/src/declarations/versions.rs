//! [`Versions`] and [`VersionTable`]: the API versions the generated version table states for
//! a type, a field or an enum value that an org shows absent at a version.

use super::model::{Body, Field, GenType};
use super::TypeKind;
use crate::api_versions::{ApiVersion, ApiVersionHistory, ParseApiVersionError, VersionRange};
use std::collections::BTreeMap;

/// The members of each owner that have a range, by the owner's Salesforce name and then the
/// member's wire name or wire text.
pub(super) type Members = BTreeMap<String, BTreeMap<String, VersionRange>>;

/// What the generated `version_table.rs` lists: every range of the history that names a
/// generated type or a member of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VersionTable {
    /// The versions the generated crate supports.
    pub supported: VersionRange,
    /// The range of each generated struct, by Salesforce name.
    pub types: BTreeMap<String, VersionRange>,
    /// The range of each field of a generated struct, by the name serde gives it.
    pub fields: Members,
    /// The range of each value a generated enum declares.
    pub values: Members,
    /// The fields the org declared only before the last version, which the struct lacks.
    pub former_fields: Members,
    /// The values the org declared only before the last version, which the enum lacks.
    pub former_values: Members,
    /// The entries of the history that name nothing generated, in ascending order: a type as
    /// its name, a field as `Type: field` and a value as `Enum: value`.
    pub lacking: Vec<String>,
}

/// Adds `found` to the members of `owner`, when there are any.
fn add(members: &mut Members, owner: &str, found: impl Iterator<Item = (String, VersionRange)>) {
    let found: BTreeMap<String, VersionRange> = found.collect();
    if !found.is_empty() {
        members.entry(owner.to_owned()).or_default().extend(found);
    }
}

/// The API versions of what the generator describes, from the [`ApiVersionHistory`] of the
/// sources.
///
/// | Sources | Supported versions | A type, field or value |
/// |---|---|---|
/// | with a history | the history's covered versions | the history's range for it under the type's Salesforce name, or none |
/// | without one | the generated version alone | none |
///
/// The history is of Metadata API types, so only a metadata component, a settings type, a
/// metadata base, a nested value or an enum is looked up, and only by the name Salesforce gives
/// it. A field that is an XML attribute is not looked up: the replies the history is distilled
/// from list no attribute.
#[derive(Debug, Clone)]
pub(super) struct Versions<'s> {
    history: Option<&'s ApiVersionHistory>,
    supported: VersionRange,
}

impl<'s> Versions<'s> {
    /// The versions for types generated for `api_version`, such as `68.0`, with `history`.
    pub fn new(
        history: Option<&'s ApiVersionHistory>,
        api_version: &str,
    ) -> Result<Self, SupportedVersionsError> {
        let generated: ApiVersion =
            api_version
                .parse()
                .map_err(|source| SupportedVersionsError::Generated {
                    text: api_version.to_owned(),
                    source,
                })?;
        let supported = match history {
            Some(history) => history.covered(),
            None => VersionRange::only(generated),
        };
        if supported.until != generated {
            return Err(SupportedVersionsError::Latest {
                history: supported.until,
                generated,
            });
        }
        Ok(Self { history, supported })
    }

    /// The range of the struct `t`, when the history has one. An enum has none.
    pub fn of_type(&self, t: &GenType) -> Option<VersionRange> {
        let (history, name) = self.metadata_type(t)?;
        match t.body {
            Body::Struct(_) => history.type_versions(name),
            Body::Enum(_) => None,
        }
    }

    /// The range of `field`, a field of `owner`, when the history has one.
    pub fn of_field(&self, owner: &GenType, field: &Field) -> Option<VersionRange> {
        let (history, name) = self.metadata_type(owner)?;
        if field.attribute {
            return None;
        }
        history.field_versions(name, &field.wire_name)
    }

    /// The range of the value whose wire text is `value`, a value of the enum `owner`, when
    /// the history has one.
    pub fn of_value(&self, owner: &GenType, value: &str) -> Option<VersionRange> {
        let (history, name) = self.metadata_type(owner)?;
        history.value_versions(name, value)
    }

    /// The fields that the history gives the struct `owner` a range for that ends before the
    /// last supported version, and that `owner` does not have: each wire name with its range,
    /// in name order.
    pub fn former_fields(&self, owner: &GenType) -> Vec<(&'s str, VersionRange)> {
        let (Some((history, name)), Body::Struct(fields)) =
            (self.metadata_type(owner), &owner.body)
        else {
            return Vec::new();
        };
        history
            .former_fields(name)
            .filter(|(former, _)| !fields.iter().any(|field| field.wire_name == *former))
            .collect()
    }

    /// The values that the history gives the enum `owner` a range for that ends before the
    /// last supported version, and that `owner` does not declare: each wire text with its
    /// range, in order of the text.
    pub fn former_values(&self, owner: &GenType) -> Vec<(&'s str, VersionRange)> {
        let (Some((history, name)), Body::Enum(variants)) =
            (self.metadata_type(owner), &owner.body)
        else {
            return Vec::new();
        };
        history
            .former_values(name)
            .filter(|(former, _)| !variants.iter().any(|(_, wire)| wire == former))
            .collect()
    }

    /// The table of `types`, the generated types: each range the history gives one of them or
    /// one of its members, and the entries of the history that name none.
    pub fn table(&self, types: &[GenType]) -> VersionTable {
        let mut table = VersionTable {
            supported: self.supported,
            types: BTreeMap::new(),
            fields: Members::new(),
            values: Members::new(),
            former_fields: Members::new(),
            former_values: Members::new(),
            lacking: Vec::new(),
        };
        let owned = |(name, range): (&str, VersionRange)| (name.to_owned(), range);
        for t in types {
            let Some((_, name)) = self.metadata_type(t) else {
                continue;
            };
            if let Some(range) = self.of_type(t) {
                table.types.insert(name.to_owned(), range);
            }
            match &t.body {
                Body::Struct(fields) => {
                    let ranged = fields
                        .iter()
                        .filter_map(|field| Some((field.serde_name(), self.of_field(t, field)?)));
                    add(&mut table.fields, name, ranged);
                    let former = self.former_fields(t).into_iter().map(owned);
                    add(&mut table.former_fields, name, former);
                }
                Body::Enum(variants) => {
                    let ranged = variants
                        .iter()
                        .filter_map(|(_, wire)| Some((wire.clone(), self.of_value(t, wire)?)));
                    add(&mut table.values, name, ranged);
                    let former = self.former_values(t).into_iter().map(owned);
                    add(&mut table.former_values, name, former);
                }
            }
        }
        table.lacking = self.lacking(&table);
        table
    }

    /// The entries of the history that `table` does not list.
    fn lacking(&self, table: &VersionTable) -> Vec<String> {
        let Some(history) = self.history else {
            return Vec::new();
        };
        let listed = |tables: [&Members; 2], owner: &str, member: &str| {
            let has =
                |members: &Members| members.get(owner).is_some_and(|m| m.contains_key(member));
            tables.into_iter().any(has)
        };
        let members = |entries: &Members, tables: [&Members; 2]| -> Vec<String> {
            let pairs = entries
                .iter()
                .flat_map(|(owner, members)| members.keys().map(move |member| (owner, member)));
            pairs
                .filter(|(owner, member)| !listed(tables, owner, member))
                .map(|(owner, member)| format!("{owner}: {member}"))
                .collect()
        };
        let types = history.types.keys();
        let mut lacking: Vec<String> = types
            .filter(|name| !table.types.contains_key(*name))
            .cloned()
            .collect();
        lacking.extend(members(
            &history.fields,
            [&table.fields, &table.former_fields],
        ));
        lacking.extend(members(
            &history.enum_values,
            [&table.values, &table.former_values],
        ));
        lacking.sort();
        lacking
    }

    /// The history and the Salesforce name of `t`, when `t` is a named Metadata API type and
    /// the sources have a history.
    fn metadata_type<'t>(&self, t: &'t GenType) -> Option<(&'s ApiVersionHistory, &'t str)> {
        let of_metadata_api = match t.kind {
            TypeKind::MetadataComponent
            | TypeKind::Settings
            | TypeKind::MetadataBase
            | TypeKind::NestedValue
            | TypeKind::Enum => true,
            TypeKind::ToolingRecord | TypeKind::Index => false,
        };
        if !of_metadata_api {
            return None;
        }
        Some((self.history?, t.salesforce_name.as_deref()?))
    }
}

/// Why the API version history does not apply to the generation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SupportedVersionsError {
    /// The API version the types are generated for is not written as a version.
    #[error("the API version the types are generated for, `{text}`, is not a version")]
    Generated {
        /// The text of the version.
        text: String,
        /// Why it is not a version.
        #[source]
        source: ParseApiVersionError,
    },
    /// The last version the history covers is not the version the types are generated for.
    #[error(
        "the API version history ends at {history}, and the types are generated for {generated}: \
         distill the history again from replies that end at {generated}"
    )]
    Latest {
        /// The last version the history covers.
        history: ApiVersion,
        /// The version the types are generated for.
        generated: ApiVersion,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api_versions::DescribedVersion;
    use crate::declarations::model::Target;
    use crate::declarations::{Multiplicity, Presence, ScalarKind};

    const V67: ApiVersion = ApiVersion::new(67);
    const V68: ApiVersion = ApiVersion::new(68);

    fn empty_history(versions: &[u16]) -> ApiVersionHistory {
        let described: Vec<DescribedVersion> = versions
            .iter()
            .map(|major| {
                DescribedVersion::new(ApiVersion::new(*major), "<result/>").expect("a reply")
            })
            .collect();
        ApiVersionHistory::distill("An org", &described).expect("distills")
    }

    /// A history of 67.0 and 68.0 in which `Widget` gains `size` and loses `legacy` and
    /// `kept`, `WidgetKind` gains `Square` and loses `Oval`, and `Gadget` is absent at 67.0.
    fn history() -> ApiVersionHistory {
        let top = |name: &str, soap_type: &str, values: &[&str]| {
            let values: String = values
                .iter()
                .map(|value| format!("<picklistValues><value>{value}</value></picklistValues>"))
                .collect();
            format!(
                "<valueTypeFields>{values}<name>{name}</name><soapType>{soap_type}</soapType></valueTypeFields>"
            )
        };
        let reply = |fields: &[String]| format!("<result>{}</result>", fields.concat());
        let mut old = DescribedVersion::new(V67, "<result/>").expect("a reply");
        old.add_value_type(
            "Widget",
            &reply(&[
                top("fullName", "string", &[]),
                top("legacy", "boolean", &[]),
                top("kept", "boolean", &[]),
                top("kind", "WidgetKind", &["Round", "Oval"]),
            ]),
        )
        .expect("a reply");
        let mut new = DescribedVersion::new(V68, "<result/>").expect("a reply");
        new.add_value_type(
            "Widget",
            &reply(&[
                top("fullName", "string", &[]),
                top("size", "int", &[]),
                top("kind", "WidgetKind", &["Round", "Square"]),
            ]),
        )
        .expect("a reply");
        new.add_value_type(
            "Gadget",
            &reply(&[top("fullName", "string", &[]), top("mode", "string", &[])]),
        )
        .expect("a reply");
        ApiVersionHistory::distill("An org", &[old, new]).expect("distills")
    }

    fn field(wire_name: &str, attribute: bool) -> Field {
        Field {
            rust_name: wire_name.to_owned(),
            wire_name: wire_name.to_owned(),
            attribute,
            presence: Presence::Optional,
            multiplicity: Multiplicity::One,
            target: Target::Scalar(ScalarKind::String),
            boxed: false,
            xsi_always: false,
            text_kind: None,
        }
    }

    fn gen_type(name: Option<&str>, kind: TypeKind, body: Body) -> GenType {
        GenType {
            rust_name: name.unwrap_or("Inline").to_owned(),
            salesforce_name: name.map(str::to_owned),
            feature: "widget".to_owned(),
            module: "metadata::widget".to_owned(),
            kind,
            bases: Vec::new(),
            body,
            default: true,
            with_content: false,
            origin: crate::declarations::model::Origin::Generator,
        }
    }

    fn widget(kind: TypeKind) -> GenType {
        let fields = ["fullName", "size", "kept"].map(|name| field(name, false));
        gen_type(Some("Widget"), kind, Body::Struct(fields.to_vec()))
    }

    fn widget_kind() -> GenType {
        let variants = ["Round", "Square"].map(|value| (value.to_owned(), value.to_owned()));
        gen_type(
            Some("WidgetKind"),
            TypeKind::Enum,
            Body::Enum(variants.to_vec()),
        )
    }

    #[test]
    fn the_supported_versions_are_those_the_history_covers() {
        let history = empty_history(&[66, 67, 68]);
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        assert_eq!(versions.table(&[]).supported, history.covered());
    }

    #[test]
    fn without_a_history_the_generated_version_alone_is_supported_and_nothing_has_a_range() {
        let versions = Versions::new(None, "68.0").expect("a version");
        let widget = widget(TypeKind::MetadataComponent);
        let table = versions.table(std::slice::from_ref(&widget));
        assert_eq!(table.supported, VersionRange::only(V68));
        assert!(table.types.is_empty() && table.fields.is_empty() && table.lacking.is_empty());
        assert_eq!(versions.of_type(&widget), None);
        assert_eq!(versions.of_field(&widget, &field("size", false)), None);
        assert!(versions.former_fields(&widget).is_empty());
    }

    #[test]
    fn a_history_that_ends_at_another_version_is_refused() {
        let history = empty_history(&[66, 67]);
        let error = Versions::new(Some(&history), "68.0")
            .map(|versions| versions.table(&[]).supported)
            .expect_err("the history ends at 67.0");
        assert_eq!(
            error,
            SupportedVersionsError::Latest {
                history: V67,
                generated: V68,
            }
        );
        let message = error.to_string();
        assert!(
            message.contains("ends at 67.0") && message.contains("generated for 68.0"),
            "{message}"
        );
    }

    #[test]
    fn a_generated_version_that_is_not_a_version_is_refused() {
        assert!(matches!(
            Versions::new(None, "68"),
            Err(SupportedVersionsError::Generated { text, .. }) if text == "68"
        ));
    }

    #[test]
    fn only_what_the_history_shows_absent_has_a_range() {
        let history = history();
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        let widget = widget(TypeKind::MetadataComponent);
        assert_eq!(versions.of_type(&widget), None);
        assert_eq!(versions.of_field(&widget, &field("fullName", false)), None);
        assert_eq!(
            versions.of_field(&widget, &field("size", false)),
            Some(VersionRange::only(V68))
        );
        // The types still declare `kept`, which the org shows absent at 68.0.
        assert_eq!(
            versions.of_field(&widget, &field("kept", false)),
            Some(VersionRange::only(V67))
        );
        assert_eq!(versions.of_field(&widget, &field("size", true)), None);

        let kind = widget_kind();
        assert_eq!(versions.of_type(&kind), None);
        assert_eq!(versions.of_value(&kind, "Round"), None);
        assert_eq!(
            versions.of_value(&kind, "Square"),
            Some(VersionRange::only(V68))
        );

        let gadget = gen_type(
            Some("Gadget"),
            TypeKind::MetadataComponent,
            Body::Struct(Vec::new()),
        );
        assert_eq!(versions.of_type(&gadget), Some(VersionRange::only(V68)));
    }

    #[test]
    fn a_former_member_is_one_the_type_does_not_hold() {
        let history = history();
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        assert_eq!(
            versions.former_fields(&widget(TypeKind::MetadataComponent)),
            [("legacy", VersionRange::only(V67))]
        );
        assert_eq!(
            versions.former_values(&widget_kind()),
            [("Oval", VersionRange::only(V67))]
        );
        assert!(versions
            .former_values(&widget(TypeKind::MetadataComponent))
            .is_empty());
        assert!(versions.former_fields(&widget_kind()).is_empty());
    }

    #[test]
    fn a_type_that_is_not_of_the_metadata_api_or_has_no_name_has_no_range() {
        let history = history();
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        let record = widget(TypeKind::ToolingRecord);
        assert_eq!(versions.of_field(&record, &field("size", false)), None);
        assert!(versions.former_fields(&record).is_empty());
        let record = gen_type(
            Some("Gadget"),
            TypeKind::ToolingRecord,
            Body::Struct(Vec::new()),
        );
        assert_eq!(versions.of_type(&record), None);
        let inline = gen_type(None, TypeKind::NestedValue, Body::Struct(Vec::new()));
        assert_eq!(versions.of_type(&inline), None);
    }

    fn members(entries: &[(&str, &[(&str, ApiVersion)])]) -> Members {
        let ranged = |(name, version): &(&str, ApiVersion)| {
            ((*name).to_owned(), VersionRange::only(*version))
        };
        entries
            .iter()
            .map(|(owner, members)| ((*owner).to_owned(), members.iter().map(ranged).collect()))
            .collect()
    }

    #[test]
    fn the_table_lists_every_range_of_a_generated_type_or_member() {
        let history = history();
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        let gadget = gen_type(
            Some("Gadget"),
            TypeKind::MetadataComponent,
            Body::Struct(Vec::new()),
        );
        let types = [widget(TypeKind::MetadataComponent), widget_kind(), gadget];
        let table = versions.table(&types);
        assert_eq!(table.supported, history.covered());
        assert_eq!(
            table.types,
            BTreeMap::from([("Gadget".to_owned(), VersionRange::only(V68))])
        );
        assert_eq!(
            table.fields,
            members(&[("Widget", &[("kept", V67), ("size", V68)])])
        );
        assert_eq!(table.values, members(&[("WidgetKind", &[("Square", V68)])]));
        assert_eq!(
            table.former_fields,
            members(&[("Widget", &[("legacy", V67)])])
        );
        assert_eq!(
            table.former_values,
            members(&[("WidgetKind", &[("Oval", V67)])])
        );
        assert_eq!(table.lacking, [] as [&str; 0]);
    }

    #[test]
    fn an_entry_that_names_nothing_generated_is_not_in_the_table_and_is_listed_as_lacking() {
        let history = history();
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        // No `Gadget` and no `WidgetKind` is generated, `Widget` has no field `size`, and the
        // Tooling API record `Gadget` is not the Metadata API type of that name.
        let fields = ["fullName", "kept"].map(|name| field(name, false));
        let widget = gen_type(
            Some("Widget"),
            TypeKind::MetadataComponent,
            Body::Struct(fields.to_vec()),
        );
        let record = gen_type(
            Some("Gadget"),
            TypeKind::ToolingRecord,
            Body::Struct(Vec::new()),
        );
        let table = versions.table(&[widget, record]);
        assert!(table.types.is_empty(), "{:?}", table.types);
        assert_eq!(table.fields, members(&[("Widget", &[("kept", V67)])]));
        assert!(table.values.is_empty() && table.former_values.is_empty());
        assert_eq!(
            table.former_fields,
            members(&[("Widget", &[("legacy", V67)])])
        );
        assert_eq!(
            table.lacking,
            [
                "Gadget",
                "Widget: size",
                "WidgetKind: Oval",
                "WidgetKind: Square"
            ]
        );
    }
}
