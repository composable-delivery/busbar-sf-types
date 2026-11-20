//! [`Wsdl`]: the named complex types and enumerations of a Metadata API WSDL file, and
//! [`WsdlUnion`], the union of several files.

use super::additions::{Element, Source};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A named complex type of a WSDL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsdlType {
    /// The type it extends, if any.
    pub base: Option<String>,
    /// Its own elements, sorted by name.
    pub elements: Vec<Element>,
}

/// The named complex types and enumerations of one WSDL file.
///
/// The anonymous complex types of the SOAP operations' wrapper elements, and everything
/// outside the schema, are not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wsdl {
    /// The file's label and API version.
    pub source: Source,
    /// Each named complex type, by name.
    pub types: BTreeMap<String, WsdlType>,
    /// Each simple type that lists enumeration values, by name, with the values in WSDL order.
    pub enums: BTreeMap<String, Vec<String>>,
    /// Each simple type that lists no enumeration values and restricts another type, by name,
    /// with the name of the type it restricts (`string` for a restriction of `xsd:string`).
    pub simple_types: BTreeMap<String, String>,
}

/// Why a WSDL file was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WsdlReadError {
    /// The file cannot be read.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The text is not well-formed XML.
    #[error("the WSDL is not well-formed XML: {message}")]
    Xml {
        /// The parser's message.
        message: String,
    },
    /// The schema holds something this reader does not accept.
    #[error("the WSDL schema is not understood: {message}")]
    Schema {
        /// What is wrong.
        message: String,
    },
    /// There is no SOAP address, or its path does not end in an API version.
    #[error("the WSDL has no SOAP address whose path ends in an API version such as 68.0")]
    NoApiVersion,
}

impl Wsdl {
    /// Reads the WSDL file at `path` and labels it `label`.
    ///
    /// # Errors
    ///
    /// Returns [`WsdlReadError::Io`] for a file that cannot be read, and the errors of
    /// [`parse`](Self::parse).
    pub fn read(path: &Path, label: &str) -> Result<Self, WsdlReadError> {
        let xml = std::fs::read_to_string(path).map_err(|source| WsdlReadError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&xml, label)
    }

    /// Parses WSDL text and labels it `label`.
    ///
    /// Elements are matched by local name, so the document's namespace prefixes do not matter,
    /// and an element's type keeps only the local part of its name. The API version is the last
    /// segment of the path of the `location` of the SOAP `address`; the host and the rest of
    /// the address are discarded.
    ///
    /// # Errors
    ///
    /// Returns [`WsdlReadError::Xml`] for text that is not well-formed XML,
    /// [`WsdlReadError::Schema`] for an element of a named type that lacks `name` or `type` or
    /// has an `minOccurs` or `maxOccurs` that is not a number (or `unbounded`), and
    /// [`WsdlReadError::NoApiVersion`] when the SOAP address does not end in a version.
    pub fn parse(xml: &str, label: &str) -> Result<Self, WsdlReadError> {
        let mut parser = Parser::default();
        let mut reader = Reader::from_str(xml);
        loop {
            let event = reader.read_event().map_err(|error| WsdlReadError::Xml {
                message: error.to_string(),
            })?;
            match event {
                Event::Start(start) => parser.enter(&start)?,
                Event::Empty(empty) => {
                    parser.enter(&empty)?;
                    parser.leave();
                }
                Event::End(_) => parser.leave(),
                Event::Eof => break,
                _ => {}
            }
        }
        let api_version = parser.api_version.ok_or(WsdlReadError::NoApiVersion)?;
        Ok(Self {
            source: Source {
                label: label.to_owned(),
                api_version,
            },
            types: parser.types,
            enums: parser.enums,
            simple_types: parser.simple_types,
        })
    }
}

/// What the parser is reading at the top level of the schema.
#[derive(Debug)]
enum Current {
    Type {
        name: String,
        base: Option<String>,
        elements: Vec<Element>,
    },
    Enum {
        name: String,
        base: Option<String>,
        values: Vec<String>,
    },
}

#[derive(Debug, Default)]
struct Parser {
    /// The local names of the open elements.
    open: Vec<String>,
    /// Whether the parser is inside the `schema` element.
    in_schema: bool,
    current: Option<Current>,
    api_version: Option<String>,
    types: BTreeMap<String, WsdlType>,
    enums: BTreeMap<String, Vec<String>>,
    simple_types: BTreeMap<String, String>,
}

impl Parser {
    fn enter(&mut self, start: &BytesStart<'_>) -> Result<(), WsdlReadError> {
        let name = String::from_utf8_lossy(start.local_name().as_ref()).into_owned();
        if name == "address" {
            if let Some(location) = attribute(start, "location")? {
                self.api_version = api_version_of(&location);
            }
        } else if name == "schema" {
            self.in_schema = true;
        } else if self.in_schema {
            let top_level = self.open.last().is_some_and(|parent| parent == "schema");
            match name.as_str() {
                "complexType" if top_level => {
                    if let Some(name) = attribute(start, "name")? {
                        self.current = Some(Current::Type {
                            name,
                            base: None,
                            elements: Vec::new(),
                        });
                    }
                }
                "simpleType" if top_level => {
                    if let Some(name) = attribute(start, "name")? {
                        self.current = Some(Current::Enum {
                            name,
                            base: None,
                            values: Vec::new(),
                        });
                    }
                }
                "restriction" => {
                    if let Some(Current::Enum { base, .. }) = &mut self.current {
                        *base = attribute(start, "base")?.map(|base| local_part(&base));
                    }
                }
                "extension" => {
                    if let Some(Current::Type { base, .. }) = &mut self.current {
                        *base = attribute(start, "base")?.map(|base| local_part(&base));
                    }
                }
                "element" => {
                    if let Some(Current::Type { name, elements, .. }) = &mut self.current {
                        elements.push(element(name, start)?);
                    }
                }
                "enumeration" => {
                    if let Some(Current::Enum { values, .. }) = &mut self.current {
                        if let Some(value) = attribute(start, "value")? {
                            values.push(value);
                        }
                    }
                }
                _ => {}
            }
        }
        self.open.push(name);
        Ok(())
    }

    fn leave(&mut self) {
        let Some(name) = self.open.pop() else {
            return;
        };
        if name == "schema" {
            self.in_schema = false;
        }
        let top_level = self.open.last().is_some_and(|parent| parent == "schema");
        if !top_level {
            return;
        }
        match (name.as_str(), self.current.take()) {
            (
                "complexType",
                Some(Current::Type {
                    name,
                    base,
                    mut elements,
                }),
            ) => {
                elements.sort();
                self.types.insert(name, WsdlType { base, elements });
            }
            ("simpleType", Some(Current::Enum { name, base, values })) => {
                if !values.is_empty() {
                    self.enums.insert(name, values);
                } else if let Some(base) = base {
                    self.simple_types.insert(name, base);
                }
            }
            (_, current) => self.current = current,
        }
    }
}

/// Reads one `element` of the named complex type `owner`.
fn element(owner: &str, start: &BytesStart<'_>) -> Result<Element, WsdlReadError> {
    let required = |key: &str| {
        attribute(start, key)?.ok_or_else(|| WsdlReadError::Schema {
            message: format!("an element of {owner} has no {key}"),
        })
    };
    let name = required("name")?;
    let type_name = local_part(&required("type")?);
    let optional = match attribute(start, "minOccurs")? {
        Some(min) => occurs(owner, &name, &min)? == Some(0),
        None => false,
    };
    let list = match attribute(start, "maxOccurs")? {
        Some(max) => occurs(owner, &name, &max)?.is_none_or(|count| count > 1),
        None => false,
    };
    Ok(Element {
        name,
        type_name,
        optional,
        list,
    })
}

/// Parses an occurrence count; `None` is `unbounded`.
fn occurs(owner: &str, element: &str, text: &str) -> Result<Option<u32>, WsdlReadError> {
    if text == "unbounded" {
        return Ok(None);
    }
    text.parse().map(Some).map_err(|_| WsdlReadError::Schema {
        message: format!("{owner}.{element} has the occurrence count {text:?}"),
    })
}

/// Returns the unescaped value of the attribute with the local name `key`.
fn attribute(start: &BytesStart<'_>, key: &str) -> Result<Option<String>, WsdlReadError> {
    let xml = |error: &dyn std::fmt::Display| WsdlReadError::Xml {
        message: error.to_string(),
    };
    for attribute in start.attributes() {
        let attribute = attribute.map_err(|error| xml(&error))?;
        if attribute.key.local_name().as_ref() == key.as_bytes() {
            let value = attribute.unescape_value().map_err(|error| xml(&error))?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

/// Returns `name` without its namespace prefix.
fn local_part(name: &str) -> String {
    name.rsplit_once(':')
        .map_or(name, |(_, local)| local)
        .to_owned()
}

/// Returns the API version that ends the path of the SOAP address `location`.
fn api_version_of(location: &str) -> Option<String> {
    let after_scheme = location
        .split_once("://")
        .map_or(location, |(_, rest)| rest);
    let path = after_scheme.split_once('/')?.1;
    let path = path.split(['?', '#']).next()?;
    let last = path.rsplit('/').next()?;
    let (major, minor) = last.split_once('.')?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    (digits(major) && digits(minor)).then(|| last.to_owned())
}

/// A complex type that two WSDL files declare differently.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Redeclared {
    /// The name of the complex type.
    pub name: String,
    /// The element that has a different type or cardinality in the two files, or `None` when
    /// the type has a different base.
    pub element: Option<String>,
    /// The label of the first file that declares the type, whose declaration is kept.
    pub kept: String,
    /// The label of the later file whose declaration differs and is dropped.
    pub dropped: String,
}

/// The union of several WSDL files.
///
/// A complex type declared in more than one file has the elements of the first file in its
/// order, then, in the order of each later file, every element that only that file has; an
/// enumeration has its values the same way. Where two files declare the same element with a
/// different type or cardinality, or the same type with a different base, the first file's
/// declaration is kept and the difference is listed in [`redeclared`](Self::redeclared). An
/// element optional in any file is optional.
///
/// An element whose type is a simple type that lists no enumeration values takes the type that
/// simple type restricts (`string` for a restriction of `xsd:string`), followed through
/// further such simple types.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WsdlUnion {
    /// The files, sorted by label.
    pub sources: Vec<Source>,
    /// Each named complex type, by name.
    pub types: BTreeMap<String, WsdlType>,
    /// Each enumeration, by name.
    pub enums: BTreeMap<String, Vec<String>>,
    /// The differences between files, sorted.
    pub redeclared: Vec<Redeclared>,
}

impl WsdlUnion {
    /// Returns the union of `wsdls`, the first file first.
    #[must_use]
    pub fn of(wsdls: Vec<Wsdl>) -> Self {
        let mut simple_types: BTreeMap<String, String> = BTreeMap::new();
        for wsdl in &wsdls {
            for (name, base) in &wsdl.simple_types {
                simple_types
                    .entry(name.clone())
                    .or_insert_with(|| base.clone());
            }
        }
        let mut union = Self::default();
        let mut owners: BTreeMap<String, String> = BTreeMap::new();
        for wsdl in wsdls {
            let label = wsdl.source.label.clone();
            for (name, mut declared) in wsdl.types {
                for element in &mut declared.elements {
                    element.type_name = restricted_type(&element.type_name, &simple_types);
                }
                match union.types.get_mut(&name) {
                    None => {
                        owners.insert(name.clone(), label.clone());
                        union.types.insert(name, declared);
                    }
                    Some(kept) => {
                        let kept_label = owners.get(&name).cloned().unwrap_or_default();
                        let difference = |element: Option<String>| Redeclared {
                            name: name.clone(),
                            element,
                            kept: kept_label.clone(),
                            dropped: label.clone(),
                        };
                        if kept.base != declared.base {
                            union.redeclared.push(difference(None));
                        }
                        for element in declared.elements {
                            match kept.elements.iter_mut().find(|e| e.name == element.name) {
                                None => kept.elements.push(element),
                                Some(held) => {
                                    if held.type_name != element.type_name
                                        || held.list != element.list
                                    {
                                        union
                                            .redeclared
                                            .push(difference(Some(element.name.clone())));
                                    } else {
                                        held.optional |= element.optional;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for (name, values) in wsdl.enums {
                let held = union.enums.entry(name).or_default();
                for value in values {
                    if !held.contains(&value) {
                        held.push(value);
                    }
                }
            }
            union.sources.push(wsdl.source);
        }
        union.sources.sort();
        union.redeclared.sort();
        union
    }
}

/// The type that `name` stands for when it is a simple type without enumeration values: the
/// type it restricts, followed to the end of the chain.
fn restricted_type(name: &str, simple_types: &BTreeMap<String, String>) -> String {
    let mut name = name;
    // A chain that loops is a malformed schema; stop where it closes.
    for _ in 0..=simple_types.len() {
        match simple_types.get(name) {
            Some(base) => name = base,
            None => break,
        }
    }
    name.to_owned()
}
