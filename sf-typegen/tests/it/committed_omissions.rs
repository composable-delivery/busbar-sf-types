//! The committed `sf-typegen/schema/omissions.toml`: it loads, and each entry whose evidence is
//! `retrieve` is held by a document of the retrieved fixtures, which the test finds by
//! searching every document of the retrieve. Any other evidence is an `https` URL, which no
//! test opens, and its entry is one that no document of the retrieve holds. A correction that
//! states a `reference` has no evidence, only makes its element optional, and names an `https`
//! URL, which no test opens.

use crate::generated::{committed_generation, committed_sources};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use sf_typegen::declarations::FieldTarget;
use sf_typegen::schema_additions::{Omissions, OmittedCorrection, RETRIEVE_EVIDENCE};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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

/// Whether `text` is an `https` URL without white space.
fn is_https_url(text: &str) -> bool {
    text.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

/// The corrections that state a `reference` in place of an `evidence`.
fn referenced(omissions: &Omissions) -> impl Iterator<Item = &OmittedCorrection> {
    omissions
        .corrections
        .iter()
        .filter(|entry| !entry.reference.trim().is_empty())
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
    if !entry.evidence.trim().is_empty() {
        Some("it states an evidence too")
    } else if !is_in(made_optional, entry) {
        Some("it does not only make its element optional")
    } else if !is_https_url(&entry.reference) {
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
        refused(correction("mode", RETRIEVE_EVIDENCE, url)),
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
/// its child elements, the local names of the child elements that hold no value, whether it
/// states `xsi:nil="true"`, and its own text. An element holds no value when it states
/// `xsi:nil="true"` or has neither text nor child elements.
struct Node {
    name: String,
    attributes: Vec<String>,
    children: Vec<String>,
    valueless_children: Vec<String>,
    nil: bool,
    text: String,
}

impl Node {
    fn has_member(&self, member: &str) -> bool {
        self.children.iter().any(|child| child == member)
            || self.attributes.iter().any(|attribute| attribute == member)
    }

    /// Whether the element has a child element `name` that holds a value: one that does not
    /// state `xsi:nil="true"` and has text or a child element.
    fn has_value_of(&self, name: &str) -> bool {
        let named = |children: &[String]| children.iter().filter(|child| *child == name).count();
        named(&self.children) > named(&self.valueless_children)
    }

    /// Whether the element holds no value: it states `xsi:nil="true"`, or has neither text nor
    /// child elements.
    fn is_valueless(&self) -> bool {
        self.nil || (self.children.is_empty() && self.text.is_empty())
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

/// Records the complete element `element` as a child of `parent` that holds no value, when it
/// holds none.
fn note_valueless(nodes: &mut [Node], element: usize, parent: Option<usize>) {
    let Some(parent) = parent else { return };
    if nodes[element].is_valueless() {
        let name = nodes[element].name.clone();
        nodes[parent].valueless_children.push(name);
    }
}

/// Appends `text` to the text of the innermost open element.
fn push_text(nodes: &mut [Node], open: &[usize], text: &str) {
    if let Some(&current) = open.last() {
        nodes[current].text.push_str(text);
    }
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
                }
                nodes.push(Node {
                    name,
                    attributes: attribute_names(&start),
                    children: Vec::new(),
                    valueless_children: Vec::new(),
                    nil: is_nil(&start),
                    text: String::new(),
                });
                let index = nodes.len() - 1;
                if is_empty {
                    note_valueless(&mut nodes, index, open.last().copied());
                } else {
                    open.push(index);
                }
            }
            // White space between elements is not text; a CDATA section and a reference are.
            Event::Text(content) => push_text(&mut nodes, &open, content.trim()),
            Event::CData(content) => {
                let raw: &str = &content;
                push_text(&mut nodes, &open, raw);
            }
            Event::GeneralRef(reference) => {
                let name: &str = &reference;
                push_text(&mut nodes, &open, &format!("&{name};"));
            }
            Event::End(_) => {
                if let Some(closed) = open.pop() {
                    note_valueless(&mut nodes, closed, open.last().copied());
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(nodes)
}

/// One document of the retrieve: its path under the directory of the API version, with `/`
/// between its parts, and its elements in document order.
struct Document {
    path: String,
    nodes: Vec<Node>,
}

/// The API version of the retrieve the entries are checked against.
const RETRIEVE_VERSION: &str = "68.0";

/// Every file of the retrieve at [`RETRIEVE_VERSION`] that is an XML document.
///
/// # Panics
///
/// Panics, naming the command that fetches it, when the checkout of sf-metadata-fixtures that
/// holds the retrieve is absent.
fn retrieve() -> &'static [Document] {
    static DOCUMENTS: OnceLock<Vec<Document>> = OnceLock::new();
    DOCUMENTS.get_or_init(|| {
        let fixtures = repository().join("crates/sf-types/tests/fixtures");
        let root = fixtures.join("retrieved").join(RETRIEVE_VERSION);
        assert!(
            root.is_dir(),
            "{} holds no checkout of sf-metadata-fixtures; run `git submodule update --init`",
            fixtures.display()
        );
        let mut documents = Vec::new();
        let mut directories = vec![root.clone()];
        while let Some(directory) = directories.pop() {
            let entries = std::fs::read_dir(&directory)
                .unwrap_or_else(|error| panic!("{} is listed: {error}", directory.display()));
            for entry in entries {
                let path = entry.expect("a directory entry").path();
                if path.is_dir() {
                    directories.push(path);
                    continue;
                }
                // A file that is not text, or not XML, is no metadata document.
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                if !text
                    .trim_start_matches('\u{feff}')
                    .trim_start()
                    .starts_with('<')
                {
                    continue;
                }
                let Ok(nodes) = parse_nodes(&text) else {
                    continue;
                };
                let relative = path
                    .strip_prefix(&root)
                    .expect("the file is under the retrieve");
                let parts: Vec<&str> = relative
                    .components()
                    .filter_map(|part| part.as_os_str().to_str())
                    .collect();
                documents.push(Document {
                    path: parts.join("/"),
                    nodes,
                });
            }
        }
        documents.sort_by(|one, other| one.path.cmp(&other.path));
        documents
    })
}

/// What a document must hold to prove one entry. `holders` are the names of the elements that
/// hold the entry's type, by [`holders`].
enum Claim<'a> {
    /// A type: an element named for it has each of its required members, and at least one
    /// member.
    Type {
        holders: Vec<String>,
        required: Vec<&'a str>,
        members: Vec<&'a str>,
    },
    /// An element named for the type has a child element `name`.
    Element { holders: Vec<String>, name: &'a str },
    /// An element named for the type has no value of `name`: no child element `name`, or only
    /// ones that state `xsi:nil="true"` or have neither text nor child elements.
    Absent { holders: Vec<String>, name: &'a str },
    /// The root element is named `on` and has the XML attribute `name`.
    RootAttribute { on: &'a str, name: &'a str },
    /// The document is the file `settings/<member>.settings` and its root element is named
    /// `type_name`.
    SettingsMember { type_name: &'a str, member: &'a str },
    /// An element named for the enumeration has one of these values as its text.
    Text {
        holders: Vec<String>,
        values: Vec<&'a str>,
    },
}

/// The elements of `nodes` whose name is one of `holders`.
fn named<'d>(nodes: &'d [Node], holders: &'d [String]) -> impl Iterator<Item = &'d Node> {
    nodes
        .iter()
        .filter(move |node| holders.contains(&node.name))
}

impl Claim<'_> {
    /// Whether `document` holds the claim.
    fn held_by(&self, document: &Document) -> bool {
        let nodes = &document.nodes;
        match self {
            Claim::Type {
                holders,
                required,
                members,
            } => named(nodes, holders).any(|node| {
                members.iter().any(|member| node.has_member(member))
                    && required.iter().all(|member| node.has_member(member))
            }),
            Claim::Element { holders, name } => {
                named(nodes, holders).any(|node| node.children.iter().any(|child| child == name))
            }
            Claim::Absent { holders, name } => {
                named(nodes, holders).any(|node| !node.has_value_of(name))
            }
            Claim::RootAttribute { on, name } => nodes.first().is_some_and(|root| {
                root.name == *on && root.attributes.iter().any(|attribute| attribute == name)
            }),
            Claim::SettingsMember { type_name, member } => {
                document.path == format!("settings/{member}.settings")
                    && nodes.first().is_some_and(|root| root.name == *type_name)
            }
            Claim::Text { holders, values } => {
                named(nodes, holders).any(|node| values.iter().any(|value| node.text == *value))
            }
        }
    }

    /// What a document holds when it holds the claim, for a message.
    fn describe(&self) -> String {
        match self {
            Claim::Type {
                holders,
                required,
                members,
            } => format!(
                "an element named one of {holders:?} with the required members {required:?} \
                 of its members {members:?}"
            ),
            Claim::Element { holders, name } => {
                format!("an element named one of {holders:?} with a child element `{name}`")
            }
            Claim::Absent { holders, name } => {
                format!("an element named one of {holders:?} without a value of `{name}`")
            }
            Claim::RootAttribute { on, name } => {
                format!("a root element `{on}` with the attribute `{name}`")
            }
            Claim::SettingsMember { type_name, member } => {
                format!("the file settings/{member}.settings with the root element `{type_name}`")
            }
            Claim::Text { holders, values } => {
                format!("an element named one of {holders:?} whose text is one of {values:?}")
            }
        }
    }
}

/// The names of the elements that hold the type or enumeration `type_name`: the type's name,
/// as the root element of a document has it, and the name of every element the committed
/// types declare with that type.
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
    let mut names: Vec<String> = std::iter::once(type_name.to_owned())
        .chain(fields)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// One entry: its name, its evidence, and what a document holds that proves it.
struct Entry<'o> {
    name: String,
    evidence: &'o str,
    claim: Claim<'o>,
}

/// Every entry but the corrections that state a `reference`. A correction in `made_optional`
/// is proved by an element without a value of its element, every other correction by the
/// element.
fn entries<'o>(omissions: &'o Omissions, made_optional: &MadeOptional) -> Vec<Entry<'o>> {
    let mut entries = Vec::new();
    let mut add = |name: String, evidence: &'o str, claim: Claim<'o>| {
        entries.push(Entry {
            name,
            evidence,
            claim,
        });
    };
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
        let claim = Claim::Type {
            holders: holders(&entry.name),
            required,
            members,
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.elements {
        let claim = Claim::Element {
            holders: holders(&entry.on),
            name: &entry.name,
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.corrections {
        if !entry.reference.trim().is_empty() {
            continue;
        }
        let holders = holders(&entry.on);
        let claim = if is_in(made_optional, entry) {
            Claim::Absent {
                holders,
                name: &entry.name,
            }
        } else {
            Claim::Element {
                holders,
                name: &entry.name,
            }
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.attributes {
        let claim = Claim::RootAttribute {
            on: &entry.on,
            name: &entry.name,
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.settings_members {
        let member = entry
            .type_name
            .strip_suffix("Settings")
            .unwrap_or_else(|| panic!("{} ends in Settings", entry.entry()));
        let claim = Claim::SettingsMember {
            type_name: &entry.type_name,
            member,
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.enums {
        let claim = Claim::Text {
            holders: holders(&entry.name),
            values: entry.values.iter().map(String::as_str).collect(),
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    for entry in &omissions.enum_values {
        let claim = Claim::Text {
            holders: holders(&entry.enum_name),
            values: vec![entry.value.as_str()],
        };
        add(entry.entry(), &entry.evidence, claim);
    }
    entries
}

#[test]
fn the_committed_omissions_load_and_hold_entries() {
    let omissions = committed();
    assert!(!entries(&omissions, &committed_made_optional()).is_empty());
}

#[test]
fn every_evidence_is_the_retrieve_or_an_https_url() {
    let omissions = committed();
    let offending: Vec<String> = entries(&omissions, &committed_made_optional())
        .iter()
        .filter(|entry| entry.evidence != RETRIEVE_EVIDENCE && !is_https_url(entry.evidence))
        .map(|entry| format!("{}: {:?}", entry.name, entry.evidence))
        .collect();
    assert!(
        offending.is_empty(),
        "entries whose evidence is neither `{RETRIEVE_EVIDENCE}` nor an https URL:\n{}",
        offending.join("\n")
    );
}

#[test]
fn every_entry_whose_evidence_is_the_retrieve_is_held_by_a_document_of_it() {
    let omissions = committed();
    let documents = retrieve();
    let mut checked = 0;
    let mut offending: Vec<String> = Vec::new();
    for entry in entries(&omissions, &committed_made_optional()) {
        if entry.evidence != RETRIEVE_EVIDENCE {
            continue;
        }
        checked += 1;
        if !documents
            .iter()
            .any(|document| entry.claim.held_by(document))
        {
            offending.push(format!(
                "{}: no document holds {}",
                entry.name,
                entry.claim.describe()
            ));
        }
    }
    assert!(
        checked > 0,
        "no entry has the evidence `{RETRIEVE_EVIDENCE}`"
    );
    assert!(
        offending.is_empty(),
        "entries that no document of the retrieve at {RETRIEVE_VERSION} holds:\n{}",
        offending.join("\n")
    );
}

/// A URL is the evidence only of an entry that the retrieve cannot prove.
#[test]
fn no_entry_cites_a_url_for_what_a_document_of_the_retrieve_holds() {
    let omissions = committed();
    let documents = retrieve();
    let offending: Vec<String> = entries(&omissions, &committed_made_optional())
        .iter()
        .filter(|entry| entry.evidence != RETRIEVE_EVIDENCE)
        .filter_map(|entry| {
            documents
                .iter()
                .find(|document| entry.claim.held_by(document))
                .map(|document| format!("{}: {} holds it", entry.name, document.path))
        })
        .collect();
    assert!(
        offending.is_empty(),
        "entries that cite a URL though the retrieve holds them; their evidence is \
         `{RETRIEVE_EVIDENCE}`:\n{}",
        offending.join("\n")
    );
}

#[test]
fn a_claim_is_held_only_by_a_document_with_what_it_names() {
    let document = |path: &str, text: &str| Document {
        path: path.to_owned(),
        nodes: parse_nodes(text).expect("the document is XML"),
    };
    let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let plain = document(
        "things/One.thing",
        "<Root xmlns=\"urn:x\" a=\"1\"><item>one</item><other>two</other></Root>",
    );

    let element = |holders: &[&str], name| Claim::Element {
        holders: names(holders),
        name,
    };
    assert!(element(&["Root"], "item").held_by(&plain));
    assert!(!element(&["Root"], "missing").held_by(&plain));
    // An element of another name does not prove an element of the type.
    assert!(!element(&["Elsewhere"], "item").held_by(&plain));

    let absent = |holders: &[&str], name| Claim::Absent {
        holders: names(holders),
        name,
    };
    assert!(absent(&["Root"], "missing").held_by(&plain));
    assert!(!absent(&["Root"], "item").held_by(&plain));
    assert!(!absent(&["Elsewhere"], "missing").held_by(&plain));
    let nil = document(
        "things/Nil.thing",
        "<Root xmlns:xsi=\"urn:i\"><item xsi:nil=\"true\"/></Root>",
    );
    assert!(absent(&["Root"], "item").held_by(&nil));
    let valued = document(
        "things/Valued.thing",
        "<Root xmlns:xsi=\"urn:i\"><item xsi:nil=\"true\"/><item>one</item></Root>",
    );
    assert!(!absent(&["Root"], "item").held_by(&valued));
    // An element with no text and no child elements holds no value, written either way.
    let empty = document("things/Empty.thing", "<Root><item></item><more/></Root>");
    assert!(absent(&["Root"], "item").held_by(&empty));
    assert!(absent(&["Root"], "more").held_by(&empty));
    let empty_and_valued = document(
        "things/EmptyAndValued.thing",
        "<Root><item></item><item>one</item></Root>",
    );
    assert!(!absent(&["Root"], "item").held_by(&empty_and_valued));
    // White space alone is no text, and an attribute is no value.
    let blank = document(
        "things/Blank.thing",
        "<Root><item>\n  </item><more a=\"1\"/></Root>",
    );
    assert!(absent(&["Root"], "item").held_by(&blank));
    assert!(absent(&["Root"], "more").held_by(&blank));
    // A reference and a CDATA section are text.
    let escaped = document(
        "things/Escaped.thing",
        "<Root><item>&amp;</item><more><![CDATA[a]]></more></Root>",
    );
    assert!(!absent(&["Root"], "item").held_by(&escaped));
    assert!(!absent(&["Root"], "more").held_by(&escaped));
    // An element with a child element holds a value.
    let nested = document(
        "things/Nested.thing",
        "<Root><item><sub>x</sub></item></Root>",
    );
    assert!(!absent(&["Root"], "item").held_by(&nested));

    let of_type = |holders: &[&str], required: &[&'static str]| Claim::Type {
        holders: names(holders),
        required: required.to_vec(),
        members: vec!["item", "other", "more"],
    };
    assert!(of_type(&["Root"], &["item"]).held_by(&plain));
    assert!(!of_type(&["Root"], &["more"]).held_by(&plain));
    assert!(!of_type(&["Elsewhere"], &["item"]).held_by(&plain));

    let attribute = |on, name| Claim::RootAttribute { on, name };
    assert!(attribute("Root", "a").held_by(&plain));
    assert!(!attribute("Root", "b").held_by(&plain));
    assert!(!attribute("item", "a").held_by(&plain));

    let text = |holders: &[&str], value| Claim::Text {
        holders: names(holders),
        values: vec![value],
    };
    assert!(text(&["other"], "two").held_by(&plain));
    assert!(!text(&["other"], "three").held_by(&plain));
    // The value in an element of another name does not prove a value of the enumeration.
    assert!(!text(&["item"], "two").held_by(&plain));

    let member = Claim::SettingsMember {
        type_name: "ExampleSettings",
        member: "Example",
    };
    let settings = |path: &str, root: &str| document(path, &format!("<{root}/>"));
    assert!(member.held_by(&settings("settings/Example.settings", "ExampleSettings")));
    assert!(!member.held_by(&settings("settings/Other.settings", "ExampleSettings")));
    assert!(!member.held_by(&settings("settings/Example.settings", "OtherSettings")));
    assert!(!member.held_by(&settings("other/Example.settings", "ExampleSettings")));
}
