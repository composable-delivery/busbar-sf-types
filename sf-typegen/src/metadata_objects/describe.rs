//! [`MetadataDescribe`]: the parsed `metadataObjects` of a `describeMetadata` result.

use quick_xml::events::Event;
use quick_xml::Reader;

/// One `metadataObjects` entry of a `describeMetadata` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataObject {
    /// The Metadata API type name, `xmlName`.
    pub xml_name: String,
    /// The directory the type's components are stored in, `directoryName`.
    pub directory_name: String,
    /// The file suffix, `suffix`, or `None` when the entry has none.
    pub suffix: Option<String>,
    /// Whether the components live in folders, `inFolder`.
    pub in_folder: bool,
    /// Whether each component has a `-meta.xml` companion file, `metaFile`.
    pub has_meta_file: bool,
    /// The names of the child types, `childXmlNames`, sorted.
    pub child_xml_names: Vec<String>,
}

/// The entries of one `describeMetadata` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataDescribe {
    /// The API version the describe was made at, such as `66.0`.
    pub api_version: String,
    /// The entries, sorted by [`xml_name`](MetadataObject::xml_name).
    pub objects: Vec<MetadataObject>,
}

/// Why a `describeMetadata` result was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum MetadataDescribeError {
    /// The document is not well-formed XML.
    #[error("the describe is not well-formed XML: {message}")]
    Xml {
        /// The parser's message.
        message: String,
    },
    /// An entry lacks a member every entry has.
    #[error("metadataObjects entry {position} (one-based) has no {member}")]
    MissingMember {
        /// The entry's position in the document.
        position: usize,
        /// The member's name.
        member: &'static str,
    },
    /// A boolean member holds something other than `true` or `false`.
    #[error("metadataObjects entry {position} (one-based): {member} is neither true nor false")]
    NotBoolean {
        /// The entry's position in the document.
        position: usize,
        /// The member's name.
        member: &'static str,
    },
    /// An entry has a member the describe does not define.
    #[error("metadataObjects entry {position} (one-based) has an unexpected member {member}")]
    UnexpectedMember {
        /// The entry's position in the document.
        position: usize,
        /// The member's name.
        member: String,
    },
    /// Two entries have the same `xmlName`.
    #[error("two metadataObjects entries are named {xml_name}")]
    Duplicate {
        /// The repeated name.
        xml_name: String,
    },
    /// The document holds no `metadataObjects` entry.
    #[error("the describe holds no metadataObjects entry")]
    Empty,
}

/// An entry being read.
#[derive(Default)]
struct Entry {
    xml_name: Option<String>,
    directory_name: Option<String>,
    suffix: Option<String>,
    in_folder: Option<String>,
    meta_file: Option<String>,
    children: Vec<String>,
}

impl Entry {
    fn finish(self, position: usize) -> Result<MetadataObject, MetadataDescribeError> {
        let missing = |member| MetadataDescribeError::MissingMember { position, member };
        let boolean = |text: Option<String>, member: &'static str| match text.as_deref() {
            Some("true") => Ok(true),
            Some("false") => Ok(false),
            Some(_) => Err(MetadataDescribeError::NotBoolean { position, member }),
            None => Err(missing(member)),
        };
        let mut child_xml_names = self.children;
        child_xml_names.sort();
        Ok(MetadataObject {
            xml_name: self.xml_name.ok_or_else(|| missing("xmlName"))?,
            directory_name: self
                .directory_name
                .ok_or_else(|| missing("directoryName"))?,
            suffix: self.suffix.filter(|suffix| !suffix.is_empty()),
            in_folder: boolean(self.in_folder, "inFolder")?,
            has_meta_file: boolean(self.meta_file, "metaFile")?,
            child_xml_names,
        })
    }
}

impl MetadataDescribe {
    /// Parses the `metadataObjects` entries of a SOAP `describeMetadataResponse` made at
    /// `api_version`.
    ///
    /// Elements are matched by local name, so the document's namespace prefixes do not
    /// matter. Members of the result other than `metadataObjects` are ignored.
    ///
    /// # Errors
    ///
    /// Returns a [`MetadataDescribeError`] when the document is not well-formed XML, an entry
    /// lacks `xmlName`, `directoryName`, `inFolder` or `metaFile`, holds a boolean that is not
    /// `true` or `false`, or has a member the describe does not define, when two entries share
    /// an `xmlName`, or when there is no entry at all.
    pub fn parse(xml: &str, api_version: &str) -> Result<Self, MetadataDescribeError> {
        let xml_error = |error: &dyn std::fmt::Display| MetadataDescribeError::Xml {
            message: error.to_string(),
        };
        let mut reader = Reader::from_str(xml);
        let mut objects: Vec<MetadataObject> = Vec::new();
        let mut entry: Option<Entry> = None;
        // The member of the entry being read, and the text read so far.
        let mut member: Option<String> = None;
        let mut text = String::new();
        let mut count = 0usize;
        loop {
            match reader.read_event().map_err(|error| xml_error(&error))? {
                Event::Start(start) => {
                    let name = local_name(start.local_name().as_ref());
                    if entry.is_none() {
                        if name == "metadataObjects" {
                            count += 1;
                            entry = Some(Entry::default());
                        }
                    } else {
                        text.clear();
                        member = Some(name);
                    }
                }
                Event::Empty(empty) => {
                    let name = local_name(empty.local_name().as_ref());
                    if let Some(current) = entry.as_mut() {
                        store(current, &name, String::new(), count)?;
                    } else if name == "metadataObjects" {
                        count += 1;
                        objects.push(Entry::default().finish(count)?);
                    }
                }
                Event::Text(chunk) => {
                    if member.is_some() {
                        text.push_str(&chunk.decode().map_err(|error| xml_error(&error))?);
                    }
                }
                Event::GeneralRef(reference) => {
                    if member.is_some() {
                        let resolved = match reference
                            .resolve_char_ref()
                            .map_err(|error| xml_error(&error))?
                        {
                            Some(character) => character.to_string(),
                            None => {
                                let name = reference.decode().map_err(|error| xml_error(&error))?;
                                quick_xml::escape::resolve_predefined_entity(&name)
                                    .ok_or_else(|| xml_error(&format!("unknown entity &{name};")))?
                                    .to_owned()
                            }
                        };
                        text.push_str(&resolved);
                    }
                }
                Event::End(end) => {
                    let name = local_name(end.local_name().as_ref());
                    if name == "metadataObjects" {
                        if let Some(done) = entry.take() {
                            objects.push(done.finish(count)?);
                        }
                    } else if let (Some(current), Some(open)) = (entry.as_mut(), member.take()) {
                        store(current, &open, std::mem::take(&mut text), count)?;
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        if objects.is_empty() {
            return Err(MetadataDescribeError::Empty);
        }
        objects.sort_by(|a, b| a.xml_name.cmp(&b.xml_name));
        if let Some(pair) = objects
            .windows(2)
            .find(|pair| pair[0].xml_name == pair[1].xml_name)
        {
            return Err(MetadataDescribeError::Duplicate {
                xml_name: pair[0].xml_name.clone(),
            });
        }
        Ok(Self {
            api_version: api_version.to_owned(),
            objects,
        })
    }
}

fn local_name(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn store(
    entry: &mut Entry,
    member: &str,
    value: String,
    position: usize,
) -> Result<(), MetadataDescribeError> {
    match member {
        "xmlName" => entry.xml_name = Some(value),
        "directoryName" => entry.directory_name = Some(value),
        "suffix" => entry.suffix = Some(value),
        "inFolder" => entry.in_folder = Some(value),
        "metaFile" => entry.meta_file = Some(value),
        "childXmlNames" => entry.children.push(value),
        other => {
            return Err(MetadataDescribeError::UnexpectedMember {
                position,
                member: other.to_owned(),
            })
        }
    }
    Ok(())
}
