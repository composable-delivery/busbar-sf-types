//! [`DescribedVersion`]: what an org's describe replies show at one API version.

use super::ApiVersion;
use crate::schema_additions::XSD_SCALARS;
use quick_xml::events::{BytesRef, Event};
use quick_xml::Reader;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The file of a version directory that holds the `describeMetadata` reply.
const DESCRIBE_METADATA_FILE: &str = "describe-metadata.xml";

/// The directory of a version directory that holds one `describeValueType` reply per type.
const TYPES_DIR: &str = "types";

/// The `soapType` spellings of a scalar that are not names of [`XSD_SCALARS`].
const DESCRIBE_SCALARS: &[&str] = &["Boolean", "Calendar", "Double", "Integer", "String"];

/// What the describe replies of one org show at one API version: the types it lists, the types
/// whose fields it lists, and the values it lists for enums.
///
/// It is built from the `describeMetadata` reply ([`new`](Self::new)) and then one
/// `describeValueType` reply per type ([`add_value_type`](Self::add_value_type));
/// [`read_dir`](Self::read_dir) does both for a directory. A `describeValueType` reply lists
/// the fields of the type asked for, and under each field the fields of the type its
/// `soapType` names, to a depth the org chooses.
///
/// The replies are not a complete list of what the org declares. A reply with at most one
/// field is what the org answers for a type it does not have at the version, and nothing of
/// such a reply is recorded:
///
/// | What the replies hold | What is recorded |
/// |---|---|
/// | an `xmlName` or a `childXmlNames` of `describeMetadata` | the type is [listed](Self::lists) |
/// | the reply for a type, with at most one field | nothing, of the reply or of anything under its field |
/// | the reply for a type, with more than one field | the type [has a reply](Self::has_reply), and is [described](Self::fields_of) with those fields |
/// | a field with fields under it, whose `soapType` is not a scalar | the type its `soapType` names is described, with those fields |
/// | a field with no field under it, whose `soapType` is not a scalar | the type its `soapType` names is [reached](Self::reaches), and not described |
/// | a field with `picklistValues` and no field under it, whose `soapType` is not a scalar | the enum its `soapType` names has those [values](Self::values_of) |
/// | a field whose `soapType` is a scalar | nothing about a type or an enum |
///
/// A type described at several places has the fields of all of them, and an enum whose values
/// several fields list has the values of all of them. A scalar is a name of [`XSD_SCALARS`],
/// or `Boolean`, `Calendar`, `Double`, `Integer` or `String`.
///
/// # Examples
///
/// ```
/// use sf_typegen::api_versions::{ApiVersion, DescribedVersion};
///
/// let listed = "<result><metadataObjects><xmlName>Widget</xmlName></metadataObjects></result>";
/// let reply = "<result>\
///     <valueTypeFields><name>fullName</name><soapType>string</soapType></valueTypeFields>\
///     <valueTypeFields><name>kind</name>\
///         <picklistValues><value>Round</value></picklistValues>\
///         <soapType>WidgetKind</soapType></valueTypeFields>\
///     </result>";
/// let mut described = DescribedVersion::new(ApiVersion::new(68), listed)?;
/// described.add_value_type("Widget", reply)?;
///
/// assert!(described.fields_of("Widget").is_some_and(|fields| fields.contains("kind")));
/// assert!(described.values_of("WidgetKind").is_some_and(|values| values.contains("Round")));
/// # Ok::<(), sf_typegen::api_versions::DescribeReadError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribedVersion {
    version: ApiVersion,
    listed: BTreeSet<String>,
    /// The types whose own reply has more than one field.
    replied: BTreeSet<String>,
    shown: Shown,
}

/// What `describeValueType` replies show: of one reply while it is read, and of every accepted
/// reply of a version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Shown {
    /// The names of the fields of each described type.
    fields: BTreeMap<String, BTreeSet<String>>,
    /// The values of each enum that a field lists values for.
    enum_values: BTreeMap<String, BTreeSet<String>>,
    /// The types and enums that a field's `soapType` names.
    reached: BTreeSet<String>,
}

impl Shown {
    /// Adds everything `other` shows.
    fn merge(&mut self, other: Self) {
        for (name, fields) in other.fields {
            self.fields.entry(name).or_default().extend(fields);
        }
        for (name, values) in other.enum_values {
            self.enum_values.entry(name).or_default().extend(values);
        }
        self.reached.extend(other.reached);
    }
}

impl DescribedVersion {
    /// Reads the `describeMetadata` reply `describe_metadata` of `version`: the listed types.
    ///
    /// # Errors
    ///
    /// Returns [`DescribeReadError::Xml`] when the text is not well-formed XML.
    pub fn new(version: ApiVersion, describe_metadata: &str) -> Result<Self, DescribeReadError> {
        let mut listed = BTreeSet::new();
        let mut text: Option<String> = None;
        read_events(describe_metadata, |event| {
            match event {
                Event::Start(start) => {
                    let name = start.local_name();
                    text = matches!(name.as_ref(), "xmlName" | "childXmlNames").then(String::new);
                }
                Event::End(_) => {
                    if let Some(name) = text.take() {
                        listed.insert(name);
                    }
                }
                other => {
                    if let Some(text) = text.as_mut() {
                        push_text(text, &other)?;
                    }
                }
            }
            Ok(())
        })?;
        Ok(Self {
            version,
            listed,
            replied: BTreeSet::new(),
            shown: Shown::default(),
        })
    }

    /// Reads `reply`, the `describeValueType` reply for the type `type_name`, and records what
    /// it shows when it has more than one field.
    ///
    /// What the reply shows is held apart until the whole reply is read, so a reply with at
    /// most one field adds nothing.
    ///
    /// # Errors
    ///
    /// Returns [`DescribeReadError::Xml`] when the text is not well-formed XML, and
    /// [`DescribeReadError::Field`] when a field lacks its `name` or its `soapType`. Nothing
    /// is recorded then.
    pub fn add_value_type(
        &mut self,
        type_name: &str,
        reply: &str,
    ) -> Result<(), DescribeReadError> {
        let mut reader = ValueTypeReader::default();
        read_events(reply, |event| reader.event(&event))?;
        let ValueTypeReader {
            top_level,
            mut shown,
            ..
        } = reader;
        if top_level.len() > 1 {
            shown
                .fields
                .entry(type_name.to_owned())
                .or_default()
                .extend(top_level);
            self.shown.merge(shown);
            self.replied.insert(type_name.to_owned());
        }
        Ok(())
    }

    /// Reads the version directory `dir`: its `describe-metadata.xml`, then each
    /// `types/<TypeName>.xml` as the `describeValueType` reply for `<TypeName>`, in name order.
    ///
    /// # Errors
    ///
    /// Returns [`DescribeReadError::Io`] for a file or directory that cannot be read, and
    /// [`DescribeReadError::InFile`] with the file and the error of
    /// [`new`](Self::new) or [`add_value_type`](Self::add_value_type) otherwise.
    pub fn read_dir(dir: &Path, version: ApiVersion) -> Result<Self, DescribeReadError> {
        let read = |path: &Path| {
            std::fs::read_to_string(path).map_err(|source| DescribeReadError::Io {
                path: path.to_owned(),
                source,
            })
        };
        let in_file = |path: &Path, error: DescribeReadError| DescribeReadError::InFile {
            path: path.to_owned(),
            error: Box::new(error),
        };
        let listed = dir.join(DESCRIBE_METADATA_FILE);
        let mut described =
            Self::new(version, &read(&listed)?).map_err(|error| in_file(&listed, error))?;
        let types = dir.join(TYPES_DIR);
        let io = |source| DescribeReadError::Io {
            path: types.clone(),
            source,
        };
        let mut replies: Vec<PathBuf> = Vec::new();
        for entry in std::fs::read_dir(&types).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.extension().is_some_and(|extension| extension == "xml") {
                replies.push(path);
            }
        }
        replies.sort();
        for path in replies {
            let Some(type_name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            described
                .add_value_type(type_name, &read(&path)?)
                .map_err(|error| in_file(&path, error))?;
        }
        Ok(described)
    }

    /// Returns the API version the replies were made at.
    #[must_use]
    pub fn version(&self) -> ApiVersion {
        self.version
    }

    /// Returns whether the `describeMetadata` reply lists the type `name`.
    #[must_use]
    pub fn lists(&self, name: &str) -> bool {
        self.listed.contains(name)
    }

    /// Returns whether the reply for the type `name` itself has more than one field.
    #[must_use]
    pub fn has_reply(&self, name: &str) -> bool {
        self.replied.contains(name)
    }

    /// Returns whether a field of a recorded reply has `name` as its `soapType`.
    #[must_use]
    pub fn reaches(&self, name: &str) -> bool {
        self.shown.reached.contains(name)
    }

    /// Returns the names of the fields of the type `name` when it is described: every field
    /// that its own reply, or a field of its type with fields under it, lists.
    #[must_use]
    pub fn fields_of(&self, name: &str) -> Option<&BTreeSet<String>> {
        self.shown.fields.get(name)
    }

    /// Returns the values of the enum `name` when a field lists values for it: every value
    /// that such a field lists. The set is not empty.
    #[must_use]
    pub fn values_of(&self, name: &str) -> Option<&BTreeSet<String>> {
        self.shown.enum_values.get(name)
    }

    /// Returns the names of the listed types.
    pub fn listed_types(&self) -> impl Iterator<Item = &str> {
        self.listed.iter().map(String::as_str)
    }

    /// Returns the names of the types whose own reply has more than one field.
    pub fn replied_types(&self) -> impl Iterator<Item = &str> {
        self.replied.iter().map(String::as_str)
    }

    /// Returns the names of the described types.
    pub fn described_types(&self) -> impl Iterator<Item = &str> {
        self.shown.fields.keys().map(String::as_str)
    }

    /// Returns the names of the enums that a field lists values for.
    pub fn enums(&self) -> impl Iterator<Item = &str> {
        self.shown.enum_values.keys().map(String::as_str)
    }
}

/// Whether `soap_type` is a scalar and not the name of a type or an enum.
fn is_scalar(soap_type: &str) -> bool {
    DESCRIBE_SCALARS.contains(&soap_type) || XSD_SCALARS.contains(&soap_type)
}

/// One open `valueTypeFields` or `fields` element.
#[derive(Default)]
struct OpenField {
    name: Option<String>,
    soap_type: Option<String>,
    picklist_values: Vec<String>,
    /// The name of each field under this one.
    fields: Vec<String>,
}

/// Which member of a field the text being read is.
enum Member {
    Name,
    SoapType,
    PicklistValue,
}

/// Follows the events of one `describeValueType` reply and holds what the reply shows.
#[derive(Default)]
struct ValueTypeReader {
    open: Vec<OpenField>,
    /// The name of each field of the type the reply is for.
    top_level: Vec<String>,
    /// What the fields of the reply show about other types and enums.
    shown: Shown,
    /// The member being read and its text so far.
    text: Option<(Member, String)>,
    /// How many `picklistValues` elements are open.
    picklist_depth: usize,
}

impl ValueTypeReader {
    fn event(&mut self, event: &Event<'_>) -> Result<(), DescribeReadError> {
        match event {
            Event::Start(start) => {
                let name = start.local_name();
                let in_picklist = self.picklist_depth > 0;
                match name.as_ref() {
                    "valueTypeFields" if self.open.is_empty() => {
                        self.open.push(OpenField::default());
                    }
                    "fields" if !self.open.is_empty() && !in_picklist => {
                        self.open.push(OpenField::default());
                    }
                    "picklistValues" if !self.open.is_empty() => self.picklist_depth += 1,
                    "name" if !self.open.is_empty() && !in_picklist => {
                        self.text = Some((Member::Name, String::new()));
                    }
                    "soapType" if !self.open.is_empty() && !in_picklist => {
                        self.text = Some((Member::SoapType, String::new()));
                    }
                    "value" if in_picklist => {
                        self.text = Some((Member::PicklistValue, String::new()));
                    }
                    _ => {}
                }
            }
            Event::End(end) => {
                if let Some((member, text)) = self.text.take() {
                    if let Some(field) = self.open.last_mut() {
                        match member {
                            Member::Name => field.name = Some(text),
                            Member::SoapType => field.soap_type = Some(text),
                            Member::PicklistValue => field.picklist_values.push(text),
                        }
                    }
                    return Ok(());
                }
                match end.local_name().as_ref() {
                    "picklistValues" if self.picklist_depth > 0 => self.picklist_depth -= 1,
                    "valueTypeFields" | "fields" if self.picklist_depth == 0 => self.close()?,
                    _ => {}
                }
            }
            other => {
                if let Some((_, text)) = self.text.as_mut() {
                    push_text(text, other)?;
                }
            }
        }
        Ok(())
    }

    /// Records the innermost open field, which has ended.
    fn close(&mut self) -> Result<(), DescribeReadError> {
        let Some(field) = self.open.pop() else {
            return Ok(());
        };
        let missing = |member: &'static str| DescribeReadError::Field { member };
        let name = field.name.ok_or_else(|| missing("name"))?;
        let soap_type = field.soap_type.ok_or_else(|| missing("soapType"))?;
        if !is_scalar(&soap_type) {
            self.shown.reached.insert(soap_type.clone());
            if !field.fields.is_empty() {
                self.shown
                    .fields
                    .entry(soap_type)
                    .or_default()
                    .extend(field.fields);
            } else if !field.picklist_values.is_empty() {
                self.shown
                    .enum_values
                    .entry(soap_type)
                    .or_default()
                    .extend(field.picklist_values);
            }
        }
        match self.open.last_mut() {
            Some(parent) => parent.fields.push(name),
            None => self.top_level.push(name),
        }
        Ok(())
    }
}

/// Calls `on_event` with each event of `xml` before the end of the text.
fn read_events<'x>(
    xml: &'x str,
    mut on_event: impl FnMut(Event<'x>) -> Result<(), DescribeReadError>,
) -> Result<(), DescribeReadError> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().map_err(|error| xml_error(&error))? {
            Event::Eof => return Ok(()),
            event => on_event(event)?,
        }
    }
}

/// Appends to `text` what `event` adds to the text of an element: character data, a CDATA
/// section, or a resolved reference.
fn push_text(text: &mut String, event: &Event<'_>) -> Result<(), DescribeReadError> {
    match event {
        Event::Text(chunk) => text.push_str(chunk),
        Event::CData(chunk) => text.push_str(chunk),
        Event::GeneralRef(reference) => text.push_str(&resolve(reference)?),
        _ => {}
    }
    Ok(())
}

/// Returns the text a character reference or a predefined entity reference stands for.
fn resolve(reference: &BytesRef<'_>) -> Result<String, DescribeReadError> {
    if let Some(character) = reference
        .resolve_char_ref()
        .map_err(|error| xml_error(&error))?
    {
        return Ok(character.to_string());
    }
    let name: &str = reference;
    quick_xml::escape::resolve_predefined_entity(name)
        .map(str::to_owned)
        .ok_or_else(|| xml_error(&format!("unknown entity &{name};")))
}

fn xml_error(error: &dyn std::fmt::Display) -> DescribeReadError {
    DescribeReadError::Xml {
        message: error.to_string(),
    }
}

/// Why describe replies were not read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DescribeReadError {
    /// A file or directory cannot be read.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file or directory.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// A reply is not well-formed XML.
    #[error("the reply is not well-formed XML: {message}")]
    Xml {
        /// The parser's message.
        message: String,
    },
    /// A field of a `describeValueType` reply lacks a member.
    #[error("a field of the reply has no {member}")]
    Field {
        /// The member the field lacks: `name` or `soapType`.
        member: &'static str,
    },
    /// The reply in a file was refused.
    #[error("{}: {error}", path.display())]
    InFile {
        /// The file.
        path: PathBuf,
        /// Why its reply was refused.
        #[source]
        error: Box<DescribeReadError>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTED: &str = "<result>\
        <metadataObjects><childXmlNames>WidgetPart</childXmlNames><xmlName>Widget</xmlName></metadataObjects>\
        <metadataObjects><xmlName>Settings</xmlName></metadataObjects>\
        </result>";

    fn field(name: &str, soap_type: &str, inner: &str) -> String {
        format!("<fields>{inner}<name>{name}</name><soapType>{soap_type}</soapType></fields>")
    }

    fn top(name: &str, soap_type: &str, inner: &str) -> String {
        format!(
            "<valueTypeFields>{inner}<name>{name}</name><soapType>{soap_type}</soapType></valueTypeFields>"
        )
    }

    fn picklist(values: &[&str]) -> String {
        values
            .iter()
            .map(|value| {
                format!("<picklistValues><label>L</label><value>{value}</value></picklistValues>")
            })
            .collect()
    }

    fn described(replies: &[(&str, String)]) -> DescribedVersion {
        let mut described = DescribedVersion::new(ApiVersion::new(68), LISTED).expect("listed");
        for (type_name, fields) in replies {
            described
                .add_value_type(type_name, &format!("<result>{fields}</result>"))
                .expect("a reply");
        }
        described
    }

    fn names<'a>(names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
        names.collect()
    }

    fn set(set: Option<&BTreeSet<String>>) -> Vec<&str> {
        set.into_iter().flatten().map(String::as_str).collect()
    }

    #[test]
    fn the_listed_types_are_the_xml_names_and_the_child_names() {
        let described = described(&[]);
        assert_eq!(
            names(described.listed_types()),
            ["Settings", "Widget", "WidgetPart"]
        );
        assert!(described.lists("WidgetPart") && !described.lists("Gadget"));
        assert!(described.fields_of("Widget").is_none());
        assert!(!described.has_reply("Widget"));
    }

    #[test]
    fn a_reply_with_more_than_one_field_describes_its_type() {
        let reply = top("fullName", "string", "") + &top("size", "int", "");
        let described = described(&[("Gadget", reply)]);
        assert!(described.has_reply("Gadget"));
        assert_eq!(names(described.replied_types()), ["Gadget"]);
        assert_eq!(set(described.fields_of("Gadget")), ["fullName", "size"]);
    }

    #[test]
    fn a_reply_with_at_most_one_field_records_nothing_listed_or_not() {
        let part = field("label", "string", "");
        let described = described(&[
            ("Gadget", top("fullName", "string", "")),
            ("Gizmo", String::new()),
            ("Widget", top("fullName", "string", "")),
            // The one field of the stub has fields and values under it.
            ("Settings", top("part", "WidgetPart", &part)),
            ("Sprocket", top("kind", "WidgetKind", &picklist(&["Round"]))),
        ]);
        assert_eq!(names(described.replied_types()), [""; 0]);
        assert_eq!(names(described.described_types()), [""; 0]);
        assert_eq!(names(described.enums()), [""; 0]);
        assert!(!described.reaches("WidgetPart") && !described.reaches("WidgetKind"));
    }

    #[test]
    fn a_reply_that_is_refused_records_nothing() {
        let mut described = DescribedVersion::new(ApiVersion::new(68), LISTED).expect("listed");
        let reply = top("part", "WidgetPart", &field("label", "string", ""))
            + &top("size", "int", "")
            + "<valueTypeFields><name>broken</name></valueTypeFields>";
        let error = described
            .add_value_type("Widget", &format!("<result>{reply}</result>"))
            .expect_err("no soapType");
        assert!(
            matches!(error, DescribeReadError::Field { member: "soapType" }),
            "{error}"
        );
        assert_eq!(names(described.described_types()), [""; 0]);
        assert!(!described.reaches("WidgetPart"));
    }

    #[test]
    fn the_fields_under_a_field_are_those_of_the_type_its_soap_type_names() {
        let leaf = field("label", "string", "");
        let part = field("part", "WidgetPart", &leaf);
        let reply = top("fullName", "string", "") + &top("slot", "WidgetSlot", &part);
        let described = described(&[("Widget", reply)]);
        assert_eq!(
            names(described.described_types()),
            ["Widget", "WidgetPart", "WidgetSlot"]
        );
        assert_eq!(set(described.fields_of("WidgetSlot")), ["part"]);
        assert_eq!(set(described.fields_of("WidgetPart")), ["label"]);
        assert!(!described.has_reply("WidgetSlot"));
    }

    #[test]
    fn the_fields_of_a_type_are_united_over_every_place_it_is_described() {
        let reply = top("first", "WidgetPart", &field("a", "string", ""))
            + &top("second", "WidgetPart", &field("b", "string", ""));
        let own = top("c", "string", "") + &top("d", "string", "");
        let described = described(&[("Widget", reply), ("WidgetPart", own)]);
        assert_eq!(set(described.fields_of("WidgetPart")), ["a", "b", "c", "d"]);
    }

    #[test]
    fn a_field_with_values_and_a_type_names_an_enum() {
        let reply = top("fullName", "string", "")
            + &top(
                "kind",
                "WidgetKind",
                &picklist(&["Round", "Square &amp; Flat"]),
            )
            + &top("other", "WidgetKind", &picklist(&["Oval"]));
        let described = described(&[("Widget", reply)]);
        assert_eq!(
            set(described.values_of("WidgetKind")),
            ["Oval", "Round", "Square & Flat"]
        );
        assert!(described.fields_of("WidgetKind").is_none());
    }

    #[test]
    fn an_enum_field_that_lists_no_value_records_no_values() {
        let reply = top("fullName", "string", "") + &top("kind", "WidgetKind", "");
        let described = described(&[("Widget", reply)]);
        assert!(described.values_of("WidgetKind").is_none());
        assert!(described.reaches("WidgetKind"));
    }

    #[test]
    fn the_values_of_a_scalar_field_are_not_an_enum() {
        let reply = top("access", "string", &picklist(&["Get", "Post"]))
            + &top("other", "String", &picklist(&["A"]));
        let described = described(&[("Widget", reply)]);
        assert_eq!(names(described.enums()), [""; 0]);
    }

    #[test]
    fn a_scalar_spelling_is_not_a_type() {
        let inner = field("a", "string", "");
        let reply: String = DESCRIBE_SCALARS
            .iter()
            .chain(XSD_SCALARS)
            .map(|scalar| top(&format!("f{scalar}"), scalar, &inner))
            .collect();
        let described = described(&[("Widget", reply)]);
        assert_eq!(names(described.described_types()), ["Widget"]);
        for scalar in ["Boolean", "Double", "Integer", "Calendar", "String", "int"] {
            assert!(!described.reaches(scalar), "{scalar}");
        }
    }

    #[test]
    fn a_field_with_values_and_fields_names_a_described_type_and_no_enum() {
        let inner = picklist(&["A"]) + &field("a", "string", "");
        let reply = top("fullName", "string", "") + &top("records", "WidgetRecords", &inner);
        let described = described(&[("Widget", reply)]);
        assert!(described.fields_of("WidgetRecords").is_some());
        assert!(described.values_of("WidgetRecords").is_none());
    }

    #[test]
    fn a_type_named_by_a_field_with_nothing_under_it_is_reached_and_not_described() {
        let reply = top("fullName", "string", "") + &top("deep", "WidgetDeep", "");
        let described = described(&[("Widget", reply)]);
        assert!(described.reaches("WidgetDeep"));
        assert!(described.fields_of("WidgetDeep").is_none());
    }

    #[test]
    fn a_version_directory_is_read() {
        let dir = tempfile::tempdir().expect("a directory");
        let types = dir.path().join(TYPES_DIR);
        std::fs::create_dir(&types).expect("types");
        std::fs::write(dir.path().join(DESCRIBE_METADATA_FILE), LISTED).expect("listed");
        let reply = format!(
            "<result>{}{}</result>",
            top("fullName", "string", ""),
            top("size", "int", "")
        );
        std::fs::write(types.join("Widget.xml"), reply).expect("a reply");
        std::fs::write(types.join("notes.txt"), "not a reply").expect("a file");

        let described =
            DescribedVersion::read_dir(dir.path(), ApiVersion::new(67)).expect("is read");
        assert_eq!(described.version(), ApiVersion::new(67));
        assert_eq!(names(described.described_types()), ["Widget"]);
    }
}
