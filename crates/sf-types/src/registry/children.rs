//! [`child_components`], which finds the child components inside the document of a parent
//! component.

use super::RegisteredType;
use crate::document::Limits;
use crate::traits::XmlError;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, Event};
use quick_xml::Reader;

/// The most elements [`child_components`] accepts open at once, the root included.
///
/// A document nested deeper is an error.
pub const CHILDREN_MAX_DEPTH: usize = 128;

/// The longest name, in bytes, that [`child_components`] accepts for a child component.
///
/// A child whose identifying element holds a longer name is an error.
pub const CHILDREN_MAX_NAME_LEN: usize = 255;

/// The most child components [`child_components`] returns.
///
/// A document that holds more is an error.
pub const CHILDREN_MAX: usize = 100_000;

/// The identifying element of a child type that names none.
const DEFAULT_IDENTIFYING_ELEMENT: &str = "fullName";

/// A child component found in the document of its parent, such as one field of a custom object.
///
/// [`child_components`] returns one for each such element.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChildComponent {
    metadata_type: &'static RegisteredType,
    name: String,
}

impl ChildComponent {
    /// Returns the child type of the component, such as `CustomField`.
    #[must_use]
    pub fn metadata_type(&self) -> &'static RegisteredType {
        self.metadata_type
    }

    /// Returns the text of the component's identifying element, with entity references
    /// resolved and surrounding whitespace removed.
    ///
    /// This is the child's own name, such as `Status__c`, not its full name in the parent.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Returns the child components that the document `xml` of a `parent` component holds, in
/// document order.
///
/// In the Metadata API format a parent's document holds its child components as elements
/// directly under the root element: the `fields` of a custom object, the `alerts` of a
/// workflow, the `labels` of a custom labels file. For each of the
/// [child types](RegisteredType::children) of `parent`, an element is a child component when
/// it is a direct child of the root and its local name is the type's
/// [`xml_element_name`](RegisteredType::xml_element_name), or its
/// [`directory_name`](RegisteredType::directory_name) when the type has no element name. The
/// component's [name](ChildComponent::name) is the text of the element's direct child whose
/// local name is the type's [`unique_id_element`](RegisteredType::unique_id_element), or
/// `fullName` when the type has none.
///
/// Every child type is returned, addressable or not; filter with
/// [`is_addressable`](RegisteredType::is_addressable). An element with the child's name
/// nested deeper than directly under the root is not a child. Names are compared by local
/// name, so a namespace prefix and every `xmlns` declaration are ignored. The root element's
/// name is not checked. A parent without child types returns an empty list, and the document
/// is not read.
///
/// The document is input from outside the process, so the function refuses what
/// [`Document::parse`](crate::document::Document::parse) refuses for its size or for a
/// document type declaration, and bounds what it holds: at most
/// [`Limits::max_input_bytes`] of [`Limits::DEFAULT`], at
/// most [`CHILDREN_MAX_DEPTH`] elements open at once, a name of at most
/// [`CHILDREN_MAX_NAME_LEN`] bytes, and at most [`CHILDREN_MAX`] children. Memory is allocated
/// for the names returned and for the name being read.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] when the document is longer than
/// [`Limits::max_input_bytes`] of [`Limits::DEFAULT`], has a document type declaration, is not
/// well-formed XML, holds no root element, holds an element after the root, is nested deeper than [`CHILDREN_MAX_DEPTH`],
/// holds a name longer than [`CHILDREN_MAX_NAME_LEN`] or more than [`CHILDREN_MAX`] children,
/// holds an entity reference other than the five predefined ones and character references, or
/// holds a child element without its identifying element or with an empty one. The messages
/// name the child type or state the limit; they do not quote the document.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::registry::{self, child_components};
///
/// let object = registry::type_named("CustomObject").expect("the registry lists CustomObject");
/// let xml = r#"<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
///     <fields><fullName>Status__c</fullName></fields>
///     <listViews><fullName>All</fullName></listViews>
/// </CustomObject>"#;
///
/// let children = child_components(object, xml)?;
/// let found: Vec<(&str, &str)> = children
///     .iter()
///     .map(|child| (child.metadata_type().name(), child.name()))
///     .collect();
/// assert_eq!(found, [("CustomField", "Status__c"), ("ListView", "All")]);
/// # Ok::<(), busbar_sf_types::traits::XmlError>(())
/// ```
pub fn child_components(
    parent: &'static RegisteredType,
    xml: &str,
) -> Result<Vec<ChildComponent>, XmlError> {
    if parent.children().is_empty() {
        return Ok(Vec::new());
    }
    let limit = Limits::DEFAULT.max_input_bytes();
    if xml.len() > limit {
        return Err(XmlError::Deserialize(
            format!("the document is longer than {limit} bytes").into(),
        ));
    }
    let mut reader = Reader::from_str(xml);
    let mut walk = Walk::new(parent);
    loop {
        match reader.read_event().map_err(|_| malformed())? {
            Event::Start(start) => walk.enter(start.local_name().into_inner())?,
            Event::Empty(start) => {
                walk.enter(start.local_name().into_inner())?;
                walk.leave()?;
            }
            Event::End(_) => walk.leave()?,
            Event::DocType(_) => {
                return Err(XmlError::Deserialize(
                    "the document has a document type declaration".into(),
                ));
            }
            Event::Text(text) if walk.collecting() => walk.push(&text)?,
            Event::CData(data) if walk.collecting() => walk.push(&data)?,
            Event::GeneralRef(reference) if walk.collecting() => walk.push_reference(&reference)?,
            Event::Eof => break,
            _ => {}
        }
    }
    walk.finish()
}

/// The child element being read, from its start tag to its end tag.
struct OpenChild {
    child_type: &'static RegisteredType,
    /// The text of the identifying element read so far.
    name: String,
    /// Whether the identifying element has been entered; only the first one counts.
    identified: bool,
    /// Whether the text being read belongs to the identifying element.
    collecting: bool,
}

/// The state of one pass over a document; the only thing it keeps for the open elements is a
/// count.
struct Walk {
    parent: &'static RegisteredType,
    /// The number of open elements.
    depth: usize,
    root_seen: bool,
    open: Option<OpenChild>,
    found: Vec<ChildComponent>,
}

impl Walk {
    fn new(parent: &'static RegisteredType) -> Self {
        Self {
            parent,
            depth: 0,
            root_seen: false,
            open: None,
            found: Vec::new(),
        }
    }

    /// Takes the start of an element with the local name `local`.
    fn enter(&mut self, local: &str) -> Result<(), XmlError> {
        if self.depth >= CHILDREN_MAX_DEPTH {
            return Err(XmlError::Deserialize(
                format!("the document is nested deeper than {CHILDREN_MAX_DEPTH} elements").into(),
            ));
        }
        match self.depth {
            0 => {
                if self.root_seen {
                    return Err(XmlError::Deserialize(
                        "an element follows the root element".into(),
                    ));
                }
                self.root_seen = true;
            }
            1 => {
                self.open = self
                    .parent
                    .children()
                    .iter()
                    .find(|child| element_name(child) == local)
                    .map(|child_type| OpenChild {
                        child_type,
                        name: String::new(),
                        identified: false,
                        collecting: false,
                    });
            }
            2 => {
                if let Some(open) = self.open.as_mut() {
                    if !open.identified && identifying_element(open.child_type) == local {
                        open.identified = true;
                        open.collecting = true;
                    }
                }
            }
            _ => {}
        }
        self.depth += 1;
        Ok(())
    }

    /// Takes the end of the innermost open element.
    fn leave(&mut self) -> Result<(), XmlError> {
        self.depth = self.depth.checked_sub(1).ok_or_else(malformed)?;
        match self.depth {
            2 => {
                if let Some(open) = self.open.as_mut() {
                    open.collecting = false;
                }
            }
            1 => {
                if let Some(open) = self.open.take() {
                    self.complete(open)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Returns whether text here is part of an identifying element's own text.
    fn collecting(&self) -> bool {
        self.depth == 3 && self.open.as_ref().is_some_and(|open| open.collecting)
    }

    /// Adds text to the name being read.
    fn push(&mut self, text: &str) -> Result<(), XmlError> {
        let Some(open) = self.open.as_mut() else {
            return Ok(());
        };
        let text = if open.name.is_empty() {
            text.trim_start()
        } else {
            text
        };
        open.name.push_str(text);
        if open.name.trim_end().len() > CHILDREN_MAX_NAME_LEN {
            return Err(XmlError::Deserialize(
                format!("a child component name is longer than {CHILDREN_MAX_NAME_LEN} bytes")
                    .into(),
            ));
        }
        Ok(())
    }

    /// Adds the text an entity or character reference stands for to the name being read.
    fn push_reference(&mut self, reference: &BytesRef<'_>) -> Result<(), XmlError> {
        if let Some(character) = reference.resolve_char_ref().map_err(|_| malformed())? {
            return self.push(character.encode_utf8(&mut [0; 4]));
        }
        let text = resolve_predefined_entity(reference).ok_or_else(|| {
            XmlError::Deserialize("an entity reference is not a predefined entity".into())
        })?;
        self.push(text)
    }

    /// Records a child element whose end tag was read.
    fn complete(&mut self, open: OpenChild) -> Result<(), XmlError> {
        let child_type = open.child_type;
        let trimmed = open.name.trim();
        if trimmed.is_empty() {
            return Err(XmlError::Deserialize(
                format!(
                    "a {} child has no non-empty {} element",
                    child_type.name(),
                    identifying_element(child_type)
                )
                .into(),
            ));
        }
        if self.found.len() >= CHILDREN_MAX {
            return Err(XmlError::Deserialize(
                format!("the document holds more than {CHILDREN_MAX} child components").into(),
            ));
        }
        let name = if trimmed.len() == open.name.len() {
            open.name
        } else {
            trimmed.to_owned()
        };
        self.found.push(ChildComponent {
            metadata_type: child_type,
            name,
        });
        Ok(())
    }

    fn finish(self) -> Result<Vec<ChildComponent>, XmlError> {
        if !self.root_seen {
            return Err(XmlError::Deserialize(
                "the document has no root element".into(),
            ));
        }
        if self.depth != 0 {
            return Err(XmlError::Deserialize(
                "the document ends inside an open element".into(),
            ));
        }
        Ok(self.found)
    }
}

/// The name of the element that holds a child of this type in its parent's document.
fn element_name(child_type: &RegisteredType) -> &'static str {
    child_type
        .xml_element_name()
        .unwrap_or_else(|| child_type.directory_name())
}

/// The name of the element, directly inside a child, that holds the child's name.
fn identifying_element(child_type: &RegisteredType) -> &'static str {
    child_type
        .unique_id_element()
        .unwrap_or(DEFAULT_IDENTIFYING_ELEMENT)
}

fn malformed() -> XmlError {
    XmlError::Deserialize("the document is not well-formed XML".into())
}
