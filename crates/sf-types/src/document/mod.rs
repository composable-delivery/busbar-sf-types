//! [`Document`], a metadata document held as a lossless tree of its XML.
//!
//! A generated struct reads a document but cannot write it back as it was: it does not keep the
//! order of the elements, the attributes of the root, comments, empty elements or the form of
//! the text. A [`Document`] keeps every token of the text as written, so
//! [`to_xml`](Document::to_xml) returns the text that was parsed, and
//! [`read`](Document::read) reads a generated struct from it. [`update`](Document::update)
//! writes a changed struct back into the document and leaves what the change does not touch as
//! it was.
//!
//! The text is read under [`Limits`], which bound its size, depth, names, attributes and
//! nodes. [`DocumentError`] says which bound a text passed, or that it is not a document this
//! crate reads. [`UpdateError`] says why an update was refused.
//!
//! # Examples
//!
//! ```
//! # #[cfg(feature = "apex")] {
//! use busbar_sf_types::document::Document;
//! use busbar_sf_types::metadata::apex::ApexClass;
//!
//! let xml = "<?xml version=\"1.0\"?>\n<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
//!     <status>Active</status>\n    <apiVersion>66.0</apiVersion>\n</ApexClass>\n";
//!
//! let mut document = Document::parse(xml)?;
//! assert_eq!(document.root_name(), "ApexClass");
//! assert_eq!(document.to_xml(), xml);
//! let mut class: ApexClass = document.read()?;
//! assert_eq!(class.api_version, "66.0".parse().expect("a decimal"));
//!
//! class.api_version = "67.0".parse().expect("a decimal");
//! document.update(&class)?;
//! assert_eq!(document.to_xml(), xml.replace("66.0", "67.0"));
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod error;
mod limits;
mod node;
mod scan;
mod update;
mod update_error;

pub use error::DocumentError;
pub use limits::Limits;
pub use update_error::UpdateError;

pub(crate) use scan::{scan, Sink, Token};

use crate::component::MetadataType;
use crate::traits::{deserialize_unchecked, XmlError, XmlSerializable};
use node::{Builder, Kind, Node, NodeId};

/// A metadata document held as a lossless tree of its XML.
///
/// Every token of the text is kept as written: the XML declaration, a byte-order mark,
/// comments, CDATA sections, processing instructions, the order and quoting of attributes,
/// the form of entity and character references, each run of whitespace, empty elements as
/// `<a/>` or `<a></a>`, and whether the text ends with a newline. Nothing is normalised.
///
/// [`parse`](Self::parse) builds one in a single pass over the text and checks [`Limits`] on
/// the way. The tree is held in a flat list, so a deep document costs heap and no call stack,
/// in [`parse`](Self::parse), [`to_xml`](Self::to_xml), [`update`](Self::update), `Drop`,
/// `Clone` and `Debug` alike.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// Whether the text starts with a UTF-8 byte-order mark.
    bom: bool,
    /// Every node, in the order of the text.
    nodes: Vec<Node>,
    /// The nodes outside the root element, and the root element, in document order.
    top: Vec<NodeId>,
    root: NodeId,
}

impl Document {
    /// Parses `xml` under [`Limits::DEFAULT`].
    ///
    /// # Errors
    ///
    /// See [`parse_within`](Self::parse_within).
    pub fn parse(xml: &str) -> Result<Self, DocumentError> {
        Self::parse_within(xml, &Limits::DEFAULT)
    }

    /// Parses `xml` under `limits`.
    ///
    /// # Errors
    ///
    /// Returns the [`DocumentError`] variant for the first of these found:
    ///
    /// - a limit passed;
    /// - text that is not well-formed XML;
    /// - a document type declaration;
    /// - no root element;
    /// - content after the root element other than whitespace, comments and processing
    ///   instructions.
    ///
    /// No error holds text of the document.
    pub fn parse_within(xml: &str, limits: &Limits) -> Result<Self, DocumentError> {
        let mut builder = Builder::default();
        scan(xml, limits, &mut builder)?;
        let root = builder.root.ok_or(DocumentError::NoRoot)?;
        Ok(Self {
            bom: xml.starts_with('\u{feff}'),
            nodes: builder.nodes,
            top: builder.top,
            root,
        })
    }

    /// Returns the text of the document, identical byte for byte to the text parsed.
    ///
    /// After an [`update`](Self::update) it is the text parsed with the update applied.
    #[must_use]
    pub fn to_xml(&self) -> String {
        enum Step {
            Enter(NodeId),
            Exit(NodeId),
        }
        let mut out = String::new();
        if self.bom {
            out.push('\u{feff}');
        }
        let mut steps: Vec<Step> = self.top.iter().rev().map(|&id| Step::Enter(id)).collect();
        while let Some(step) = steps.pop() {
            match step {
                Step::Enter(id) => {
                    let node = &self.nodes[id.0];
                    match &node.kind {
                        Kind::Element { open, .. } => {
                            out.push_str(open);
                            steps.push(Step::Exit(id));
                            steps.extend(node.children.iter().rev().map(|&c| Step::Enter(c)));
                        }
                        Kind::Text(raw)
                        | Kind::CData(raw)
                        | Kind::Comment(raw)
                        | Kind::ProcessingInstruction(raw)
                        | Kind::Declaration(raw) => out.push_str(raw),
                    }
                }
                Step::Exit(id) => {
                    if let Kind::Element {
                        close: Some(close), ..
                    } = &self.nodes[id.0].kind
                    {
                        out.push_str(close);
                    }
                }
            }
        }
        out
    }

    /// Returns the name of the root element as written, with its namespace prefix if it has
    /// one, such as `ApexClass` or `md:ApexClass`.
    #[must_use]
    pub fn root_name(&self) -> &str {
        self.nodes[self.root.0].name()
    }

    /// Returns the name of the root element without its namespace prefix.
    #[must_use]
    pub fn root_local_name(&self) -> &str {
        let name = self.root_name();
        name.split_once(':').map_or(name, |(_, local)| local)
    }

    /// Reads the document as the generated type `T`.
    ///
    /// Elements `T` does not declare are ignored, as
    /// [`from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml) ignores them;
    /// [`undeclared_elements`](crate::descriptor::undeclared_elements) lists them.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Deserialize`] when the local name of the root element is not
    /// [`T::XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT), and when the content is not
    /// valid for `T`.
    pub fn read<T: MetadataType>(&self) -> Result<T, XmlError> {
        self.read_as(T::XML_ROOT_ELEMENT, deserialize_unchecked::<T>)
    }

    /// Writes `value` into the document, changing only what differs from what `T` reads from
    /// the document now.
    ///
    /// The document as `T` reads it is serialized, the value is serialized, and the difference
    /// between the two texts is applied to the document. An element whose value is unchanged
    /// keeps its place, comments, attributes, form (`<a/>` or `<a></a>`) and text as written,
    /// and so do the elements `T` does not declare. A scalar changes the text of its element;
    /// a list item is added or removed with the whitespace that precedes it; a new element is
    /// inserted after the element that precedes it in the order of the serialized value, with
    /// the indentation and newline style of its neighbours. The name and attributes of the
    /// root element are kept, except that a namespace declaration is added to it when a
    /// changed element uses a prefix that the root does not declare.
    ///
    /// Updating a document with the value it reads leaves [`to_xml`](Self::to_xml) unchanged,
    /// and updating it twice with one value is the same as updating it once. The document is
    /// unchanged when the call returns an error.
    ///
    /// # Examples
    ///
    /// ```
    /// # #[cfg(feature = "apex")] {
    /// use busbar_sf_types::document::Document;
    /// use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
    ///
    /// let mut document = Document::parse(
    ///     "<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
    ///      \t<!-- kept -->\n\t<status>Active</status>\n\t<apiVersion>66.0</apiVersion>\n</ApexClass>\n",
    /// )?;
    /// let mut class: ApexClass = document.read()?;
    /// class.status = ApexCodeUnitStatus::Deleted;
    /// document.update(&class)?;
    /// assert_eq!(
    ///     document.to_xml(),
    ///     "<ApexClass xmlns=\"http://soap.sforce.com/2006/04/metadata\">\n\
    ///      \t<!-- kept -->\n\t<status>Deleted</status>\n\t<apiVersion>66.0</apiVersion>\n</ApexClass>\n",
    /// );
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::RootMismatch`] when the local name of the root element is not
    /// [`T::XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT), [`UpdateError::Read`] when
    /// the document does not read as `T`, [`UpdateError::Serialize`] when a value does not
    /// serialize, and [`UpdateError::Serialized`] when the serialized text is not a document
    /// this crate reads.
    pub fn update<T: MetadataType>(&mut self, value: &T) -> Result<(), UpdateError> {
        if self.root_local_name() != T::XML_ROOT_ELEMENT {
            return Err(UpdateError::RootMismatch {
                expected: T::XML_ROOT_ELEMENT.to_owned(),
            });
        }
        let current: T = self.read().map_err(UpdateError::Read)?;
        let base = current.to_metadata_xml().map_err(UpdateError::Serialize)?;
        let new = value.to_metadata_xml().map_err(UpdateError::Serialize)?;
        self.update_with(&base, &new)
    }

    /// Reads the document with `read` after checking that the local name of the root element
    /// is `root`.
    pub(crate) fn read_as<T>(
        &self,
        root: &str,
        read: impl FnOnce(&str) -> Result<T, XmlError>,
    ) -> Result<T, XmlError> {
        if self.root_local_name() != root {
            return Err(XmlError::Deserialize(root_mismatch(root).into()));
        }
        read(&self.to_xml())
    }
}

/// The message for a document whose root element is not `expected`.
fn root_mismatch(expected: &str) -> String {
    format!("the root element is not named {expected}")
}

/// Scans `xml` under [`Limits::DEFAULT`], builds nothing, and checks that the local name of
/// the root element is `expected`.
///
/// # Errors
///
/// Returns [`XmlError::Deserialize`] for any fault [`Document::parse`] finds, and when the
/// root element has another name.
pub(crate) fn check_root(xml: &str, expected: &str) -> Result<(), XmlError> {
    struct RootCheck<'a> {
        expected: &'a str,
        checked: bool,
    }
    impl Sink for RootCheck<'_> {
        type Error = XmlError;

        fn token(&mut self, token: Token<'_>, _offset: usize) -> Result<(), XmlError> {
            if let (Token::Open { start, .. }, false) = (token, self.checked) {
                self.checked = true;
                if start.local_name().as_ref() != self.expected.as_bytes() {
                    return Err(XmlError::Deserialize(root_mismatch(self.expected).into()));
                }
            }
            Ok(())
        }
    }
    scan(
        xml,
        &Limits::DEFAULT,
        &mut RootCheck {
            expected,
            checked: false,
        },
    )
}
