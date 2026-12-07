//! The committed `sf-typegen/schema/omissions.toml`: it loads, each entry's evidence that is a
//! path names a file of the repository, and that file holds what the entry omits, or holds no
//! value of the element that the entry only makes optional. A correction that states a `reference` has no
//! evidence, only makes its element optional, and names an `https` URL, which no test opens.

use crate::generated::{committed_generation, committed_sources};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use sf_typegen::declarations::FieldTarget;
use sf_typegen::schema_additions::{Omissions, OmittedCorrection};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn committed() -> Omissions {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/omissions.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
    Omissions::from_toml(&text)
        .unwrap_or_else(|error| panic!("{} is an omissions file: {error}", path.display()))
}

/// Whether `evidence` is a path relative to the repository. A URL and a note of an API version
/// and document type are not.
fn is_path(evidence: &str) -> bool {
    evidence.contains('/') && !evidence.starts_with("https://")
}

/// The path of the evidence `evidence`.
///
/// # Panics
///
/// Panics, naming the command that fetches it, when the checkout of sf-metadata-fixtures that
/// holds the cited files is absent.
fn evidence_path(evidence: &str) -> PathBuf {
    let fixtures = repository().join("crates/sf-types/tests/fixtures");
    assert!(
        fixtures.join("retrieved").is_dir(),
        "{} holds no checkout of sf-metadata-fixtures; run `git submodule update --init`",
        fixtures.display()
    );
    repository().join(evidence)
}

/// The corrections that state a `reference` in place of an `evidence`.
fn referenced(omissions: &Omissions) -> impl Iterator<Item = &OmittedCorrection> {
    omissions
        .corrections
        .iter()
        .filter(|entry| !entry.reference.trim().is_empty())
}

/// Every entry's name and evidence, except the corrections that state a `reference`.
fn evidence(omissions: &Omissions) -> Vec<(String, &str)> {
    let types = omissions
        .types
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let elements = omissions
        .elements
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let enums = omissions
        .enums
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let values = omissions
        .enum_values
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let corrections = omissions
        .corrections
        .iter()
        .filter(|entry| entry.reference.trim().is_empty())
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let attributes = omissions
        .attributes
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    let settings_members = omissions
        .settings_members
        .iter()
        .map(|entry| (entry.entry(), entry.evidence.as_str()));
    types
        .chain(elements)
        .chain(enums)
        .chain(values)
        .chain(corrections)
        .chain(attributes)
        .chain(settings_members)
        .collect()
}

#[test]
fn the_committed_omissions_load_and_hold_entries() {
    let omissions = committed();
    assert!(!evidence(&omissions).is_empty());
}

#[test]
fn every_evidence_that_is_a_path_names_a_file_of_the_repository() {
    let omissions = committed();
    for (entry, evidence) in evidence(&omissions) {
        assert!(!evidence.trim().is_empty(), "{entry} has no evidence");
        if is_path(evidence) {
            let path = evidence_path(evidence);
            assert!(
                path.is_file(),
                "the evidence of {entry} names {evidence}, which is not a file"
            );
        }
    }
}

/// The type and element names of the corrections that only make an element optional.
type MadeOptional = BTreeSet<(String, String)>;

/// The committed corrections that change nothing of the declared element but its optionality,
/// as the generator decides it from the committed declarations.
fn committed_made_optional() -> MadeOptional {
    committed_sources()
        .corrections_that_only_make_optional()
        .unwrap_or_else(|error| panic!("the committed sources are read: {error}"))
}

fn is_in(made_optional: &MadeOptional, entry: &OmittedCorrection) -> bool {
    made_optional.contains(&(entry.on.clone(), entry.name.clone()))
}

/// Why `entry`, which states a `reference`, is not an entry that may state one, or `None`.
/// `made_optional` holds the corrections that only make their element optional.
fn reference_refused(
    entry: &OmittedCorrection,
    made_optional: &MadeOptional,
) -> Option<&'static str> {
    let reference = entry.reference.as_str();
    let is_https_url = reference
        .strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace));
    if !entry.evidence.trim().is_empty() {
        Some("it states an evidence too")
    } else if !is_in(made_optional, entry) {
        Some("it does not only make its element optional")
    } else if !is_https_url {
        Some("its reference is not an https URL")
    } else {
        None
    }
}

#[test]
fn every_correction_with_a_reference_only_makes_optional_and_names_an_https_url() {
    let omissions = committed();
    let made_optional = committed_made_optional();
    let offending: Vec<String> = referenced(&omissions)
        .filter_map(|entry| {
            reference_refused(entry, &made_optional)
                .map(|reason| format!("{}: {reason}", entry.entry()))
        })
        .collect();
    assert!(
        offending.is_empty(),
        "corrections that may not state a reference:\n{}",
        offending.join("\n")
    );
}

#[test]
fn a_reference_is_refused_beside_an_evidence_on_a_type_change_and_when_not_an_https_url() {
    let correction = |name: &str, evidence: &str, reference: &str| OmittedCorrection {
        on: "ExampleOptions".to_owned(),
        name: name.to_owned(),
        declared: "ExampleMode".to_owned(),
        type_name: "ExampleMode".to_owned(),
        optional: true,
        list: false,
        evidence: evidence.to_owned(),
        reference: reference.to_owned(),
    };
    let made_optional: MadeOptional = [("ExampleOptions".to_owned(), "mode".to_owned())].into();
    let refused = |entry: OmittedCorrection| reference_refused(&entry, &made_optional);
    let url = "https://example.com/options.ts#L1";
    assert_eq!(refused(correction("mode", "", url)), None);
    assert_eq!(
        refused(correction("mode", "a/file.xml", url)),
        Some("it states an evidence too")
    );
    assert_eq!(
        refused(correction("retyped", "", url)),
        Some("it does not only make its element optional")
    );
    for reference in ["the deploy documentation", "http://example.com", "https://"] {
        assert_eq!(
            refused(correction("mode", "", reference)),
            Some("its reference is not an https URL"),
            "{reference}"
        );
    }
}

/// One element of a parsed document: its local name, the local names of its attributes and of
/// its child elements, the local names of the child elements that state `xsi:nil="true"`, and
/// its own text.
struct Node {
    name: String,
    attributes: Vec<String>,
    children: Vec<String>,
    nil_children: Vec<String>,
    text: String,
}

impl Node {
    fn has_member(&self, member: &str) -> bool {
        self.children.iter().any(|child| child == member)
            || self.attributes.iter().any(|attribute| attribute == member)
    }

    /// Whether the element has a child element `name` that holds a value: one that does not
    /// state `xsi:nil="true"`.
    fn has_value_of(&self, name: &str) -> bool {
        let named = |children: &[String]| children.iter().filter(|child| *child == name).count();
        named(&self.children) > named(&self.nil_children)
    }
}

/// Whether the element states that it has no value, with an attribute `nil` whose value is
/// `true`.
fn is_nil(start: &BytesStart<'_>) -> bool {
    start.attributes().flatten().any(|attribute| {
        let local = attribute.key.local_name();
        let name: &str = local.as_ref();
        let value: &str = attribute.value.as_ref();
        name == "nil" && value == "true"
    })
}

fn local_name(start: &BytesStart<'_>) -> String {
    let local = start.local_name();
    let name: &str = local.as_ref();
    name.to_owned()
}

fn attribute_names(start: &BytesStart<'_>) -> Vec<String> {
    start
        .attributes()
        .flatten()
        .map(|attribute| {
            let local = attribute.key.local_name();
            let name: &str = local.as_ref();
            name.to_owned()
        })
        .collect()
}

/// Parses `text` into its elements in document order; the first is the root.
fn parse_nodes(text: &str) -> Result<Vec<Node>, String> {
    let mut reader = Reader::from_str(text);
    let mut nodes: Vec<Node> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    loop {
        let event = reader.read_event().map_err(|error| error.to_string())?;
        let is_empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(start) | Event::Empty(start) => {
                let name = local_name(&start);
                if let Some(&parent) = open.last() {
                    nodes[parent].children.push(name.clone());
                    if is_nil(&start) {
                        nodes[parent].nil_children.push(name.clone());
                    }
                }
                nodes.push(Node {
                    name,
                    attributes: attribute_names(&start),
                    children: Vec::new(),
                    nil_children: Vec::new(),
                    text: String::new(),
                });
                if !is_empty {
                    open.push(nodes.len() - 1);
                }
            }
            Event::Text(content) => {
                if let Some(&current) = open.last() {
                    nodes[current].text.push_str(content.trim());
                }
            }
            Event::End(_) => {
                open.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(nodes)
}

fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}

/// What a cited document must hold for one entry.
enum Claim<'a> {
    /// A type: some element has each of its required members, and at least one member.
    Type {
        required: Vec<&'a str>,
        members: Vec<&'a str>,
    },
    /// An element of the type `on`.
    Element { on: &'a str, name: &'a str },
    /// An element of the type `on`, which is one named by `holders`, that has no value of
    /// `name`: no child element `name`, or only ones that state `xsi:nil="true"`.
    Absent {
        on: &'a str,
        name: &'a str,
        holders: Vec<String>,
    },
    /// An XML attribute of the root element.
    RootAttribute { name: &'a str },
    /// A root element of this name.
    Root { name: &'a str },
    /// An element whose text is one of these values.
    Text { values: Vec<&'a str> },
}

impl Claim<'_> {
    /// Returns why `nodes` do not hold the claim, or `None` when they do.
    fn refuted_by(&self, nodes: &[Node]) -> Option<String> {
        match self {
            Claim::Type { required, members } => {
                let holds = nodes.iter().any(|node| {
                    members.iter().any(|member| node.has_member(member))
                        && required.iter().all(|member| node.has_member(member))
                });
                (!holds).then(|| {
                    format!(
                        "no element has the required members {required:?} of its members {members:?}"
                    )
                })
            }
            Claim::Element { on, name } => {
                let named = |node: &&Node| node.name == *on || node.name == lower_first(on);
                let parents: Vec<&Node> = if nodes.iter().any(|node| named(&node)) {
                    nodes.iter().filter(named).collect()
                } else {
                    nodes.iter().collect()
                };
                (!parents
                    .iter()
                    .any(|node| node.children.iter().any(|c| c == name)))
                .then(|| format!("no element has a child element `{name}`"))
            }
            Claim::Absent { on, name, holders } => {
                let mut owners = nodes
                    .iter()
                    .filter(|node| holders.contains(&node.name))
                    .peekable();
                if owners.peek().is_none() {
                    return Some(format!("no element is named for `{on}`: {holders:?}"));
                }
                (!owners.any(|node| !node.has_value_of(name))).then(|| {
                    format!("every `{on}` element has a child element `{name}` with a value")
                })
            }
            Claim::RootAttribute { name } => {
                let holds = nodes
                    .first()
                    .is_some_and(|root| root.attributes.iter().any(|a| a == name));
                (!holds).then(|| format!("the root element has no attribute `{name}`"))
            }
            Claim::Root { name } => {
                let holds = nodes.first().is_some_and(|root| root.name == *name);
                (!holds).then(|| format!("the root element is not named `{name}`"))
            }
            Claim::Text { values } => {
                let holds = nodes
                    .iter()
                    .any(|node| values.iter().any(|value| node.text == *value));
                (!holds).then(|| format!("no element's text is one of {values:?}"))
            }
        }
    }
}

/// The names of the elements that hold the type `type_name`: the type's name, as the root
/// element of a document has it, the name with a lower-case first letter, and the name of
/// every element the committed types declare with that type.
fn holders(type_name: &str) -> Vec<String> {
    let generation = committed_generation();
    let rust_names: BTreeSet<&str> = generation
        .types
        .iter()
        .filter(|descriptor| descriptor.salesforce_name.as_deref() == Some(type_name))
        .map(|descriptor| descriptor.rust_name.as_str())
        .collect();
    let fields = generation
        .types
        .iter()
        .flat_map(|descriptor| &descriptor.fields)
        .filter(|field| match &field.target {
            FieldTarget::Type(path) => rust_names.contains(path.rust_name.as_str()),
            FieldTarget::Scalar(_) | FieldTarget::Untyped => false,
        })
        .map(|field| field.wire_name.clone());
    let mut names: Vec<String> = [type_name.to_owned(), lower_first(type_name)]
        .into_iter()
        .chain(fields)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// Every entry with the claim its evidence is cited for. A correction in `made_optional` is
/// cited for an element without a value of its element, every other correction for the element.
fn claims<'o>(
    omissions: &'o Omissions,
    made_optional: &MadeOptional,
) -> Vec<(String, &'o str, Claim<'o>)> {
    let mut claims = Vec::new();
    for entry in &omissions.types {
        let mut required: Vec<&str> = Vec::new();
        let mut members: Vec<&str> = Vec::new();
        for element in &entry.elements {
            members.push(&element.name);
            if !element.optional {
                required.push(&element.name);
            }
        }
        for attribute in &entry.attributes {
            members.push(&attribute.name);
            if !attribute.optional {
                required.push(&attribute.name);
            }
        }
        claims.push((
            entry.entry(),
            entry.evidence.as_str(),
            Claim::Type { required, members },
        ));
    }
    for entry in &omissions.elements {
        let claim = Claim::Element {
            on: &entry.on,
            name: &entry.name,
        };
        claims.push((entry.entry(), entry.evidence.as_str(), claim));
    }
    for entry in &omissions.corrections {
        let claim = if is_in(made_optional, entry) {
            Claim::Absent {
                on: &entry.on,
                name: &entry.name,
                holders: holders(&entry.on),
            }
        } else {
            Claim::Element {
                on: &entry.on,
                name: &entry.name,
            }
        };
        claims.push((entry.entry(), entry.evidence.as_str(), claim));
    }
    for entry in &omissions.attributes {
        let claim = Claim::RootAttribute { name: &entry.name };
        claims.push((entry.entry(), entry.evidence.as_str(), claim));
    }
    for entry in &omissions.settings_members {
        let claim = Claim::Root {
            name: &entry.type_name,
        };
        claims.push((entry.entry(), entry.evidence.as_str(), claim));
    }
    for entry in &omissions.enums {
        let values = entry.values.iter().map(String::as_str).collect();
        claims.push((
            entry.entry(),
            entry.evidence.as_str(),
            Claim::Text { values },
        ));
    }
    for entry in &omissions.enum_values {
        let values = vec![entry.value.as_str()];
        claims.push((
            entry.entry(),
            entry.evidence.as_str(),
            Claim::Text { values },
        ));
    }
    claims
}

#[test]
fn every_evidence_that_is_a_path_holds_what_the_entry_omits() {
    let omissions = committed();
    let mut offending: Vec<String> = Vec::new();
    let mut checked = 0;
    for (entry, evidence, claim) in claims(&omissions, &committed_made_optional()) {
        if !is_path(evidence) {
            continue;
        }
        checked += 1;
        let path = evidence_path(evidence);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                offending.push(format!("{entry}: {evidence} is not readable: {error}"));
                continue;
            }
        };
        match parse_nodes(&text) {
            Ok(nodes) => {
                if let Some(reason) = claim.refuted_by(&nodes) {
                    offending.push(format!("{entry}: {evidence}: {reason}"));
                }
            }
            Err(error) => offending.push(format!("{entry}: {evidence} is not XML: {error}")),
        }
    }
    assert!(checked > 0, "no entry cites a path");
    assert!(
        offending.is_empty(),
        "entries whose cited document does not hold what they omit:\n{}",
        offending.join("\n")
    );
}

/// A settings member is a file named for the member in the directory `settings`.
#[test]
fn every_settings_member_cites_a_file_of_the_settings_directory_named_for_its_member() {
    let omissions = committed();
    assert!(!omissions.settings_members.is_empty());
    for entry in &omissions.settings_members {
        let path = Path::new(&entry.evidence);
        let member = entry
            .type_name
            .strip_suffix("Settings")
            .unwrap_or_else(|| panic!("{} ends in Settings", entry.entry()));
        let name = |path: &Path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        };
        assert_eq!(
            name(path),
            Some(format!("{member}.settings")),
            "{}",
            entry.entry()
        );
        assert_eq!(
            path.parent().and_then(name),
            Some("settings".to_owned()),
            "{}",
            entry.entry()
        );
    }
}

#[test]
fn a_claim_is_refuted_by_a_document_that_lacks_the_element() {
    let nodes =
        parse_nodes("<Root xmlns=\"urn:x\" a=\"1\"><item>one</item><other>two</other></Root>")
            .expect("the document is XML");
    let present = Claim::Element {
        on: "Root",
        name: "item",
    };
    let absent = Claim::Element {
        on: "Root",
        name: "missing",
    };
    assert!(present.refuted_by(&nodes).is_none());
    assert!(absent.refuted_by(&nodes).is_some());
    let omitted = |on: &'static str, name| {
        Claim::Absent {
            on,
            name,
            holders: vec![on.to_owned()],
        }
        .refuted_by(&nodes)
    };
    assert_eq!(omitted("Root", "missing"), None);
    assert_eq!(
        omitted("Root", "item"),
        Some("every `Root` element has a child element `item` with a value".to_owned())
    );
    let nil = parse_nodes("<Root xmlns:xsi=\"urn:i\"><item xsi:nil=\"true\"/></Root>")
        .expect("the document is XML");
    let without_value = |nodes: &[Node]| {
        Claim::Absent {
            on: "Root",
            name: "item",
            holders: vec!["Root".to_owned()],
        }
        .refuted_by(nodes)
    };
    assert_eq!(without_value(&nil), None);
    let valued =
        parse_nodes("<Root xmlns:xsi=\"urn:i\"><item xsi:nil=\"true\"/><item>one</item></Root>")
            .expect("the document is XML");
    assert!(without_value(&valued).is_some());
    assert_eq!(
        omitted("Elsewhere", "missing"),
        Some("no element is named for `Elsewhere`: [\"Elsewhere\"]".to_owned())
    );
    let held = Claim::Absent {
        on: "Item",
        name: "missing",
        holders: vec!["item".to_owned()],
    };
    assert_eq!(held.refuted_by(&nodes), None);
    assert!(Claim::RootAttribute { name: "a" }
        .refuted_by(&nodes)
        .is_none());
    assert!(Claim::RootAttribute { name: "b" }
        .refuted_by(&nodes)
        .is_some());
    assert!(Claim::Root { name: "Root" }.refuted_by(&nodes).is_none());
    assert!(Claim::Root { name: "item" }.refuted_by(&nodes).is_some());
    assert!(Claim::Text {
        values: vec!["two"]
    }
    .refuted_by(&nodes)
    .is_none());
    assert!(Claim::Text {
        values: vec!["three"]
    }
    .refuted_by(&nodes)
    .is_some());
}
