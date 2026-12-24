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
//! [`parse`](Document::parse) accepts any well-formed document within the limits, whatever
//! elements it holds. A read into a type is checked against the type:
//! [`read`](Document::read), and with it [`update`](Document::update), refuses a document that
//! holds an element or an enum value the type does not declare, or `xsi:nil` on an element
//! whose field needs a value.
//!
//! The text is read under [`Limits`], which bound its size, depth, names, attributes and
//! nodes. [`DocumentError`] says which bound a text exceeded, or that it is not a document this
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
#[cfg(test)]
mod update_tests;
#[cfg(feature = "canonical")]
mod view;

pub use error::DocumentError;
pub use limits::Limits;
pub use update_error::UpdateError;
#[cfg(feature = "canonical")]
pub(crate) use view::{Child, Element};

pub(crate) use scan::{scan, Sink, Token};

use crate::component::MetadataType;
use crate::descriptor::{check_declared, TypeDescriptor};
use crate::traits::{deserialize_unchecked, XmlError, XmlSerializable};
use node::{Builder, Kind, Node, NodeId};
use std::fmt;
use std::str::FromStr;

/// A metadata document held as a lossless tree of its XML.
///
/// Every token of the text is kept as written: the XML declaration, a byte-order mark,
/// comments, CDATA sections, processing instructions, the order and quoting of attributes,
/// the form of entity and character references, each run of whitespace, empty elements as
/// `<a/>` or `<a></a>`, and whether the text ends with a newline. Nothing is normalised.
///
/// [`parse`](Self::parse) builds one in a single pass over the text and checks [`Limits`] on
/// the way. The tree is held in a flat list, so a deep document costs heap and no call stack
/// in [`parse`](Self::parse), [`to_xml`](Self::to_xml), `Drop` and `Clone`. A typed read
/// ([`read`](Self::read), and the read inside [`update`](Self::update)) deserializes on the
/// call stack, so it follows nesting only as deep as
/// [`UNDECLARED_MAX_DEPTH`](crate::descriptor::UNDECLARED_MAX_DEPTH) and returns an error for
/// a deeper document, whatever [`Limits`] the document was parsed under.
///
/// [`Display`](fmt::Display) writes the text of [`to_xml`](Self::to_xml), and
/// [`FromStr`] is [`parse`](Self::parse). [`Debug`](fmt::Debug) writes the name of the root
/// element and the number of nodes and nothing of the content, so formatting a document into
/// a log does not write the document there.
///
/// Two documents are equal when they hold the same nodes. The [`Limits`] a document was parsed
/// under, which [`limits`](Self::limits) returns, are not compared.
#[derive(Clone)]
pub struct Document {
    /// Whether the text starts with a UTF-8 byte-order mark.
    bom: bool,
    /// Every node, in the order of the text.
    nodes: Vec<Node>,
    /// The nodes outside the root element, and the root element, in document order.
    top: Vec<NodeId>,
    root: NodeId,
    /// The limits the text was parsed under, which an update keeps the document within.
    limits: Limits,
}

/// Two documents are equal when they hold the same nodes: `limits` is the one field that is not
/// compared.
impl PartialEq for Document {
    fn eq(&self, other: &Self) -> bool {
        self.bom == other.bom
            && self.root == other.root
            && self.top == other.top
            && self.nodes == other.nodes
    }
}

impl Eq for Document {}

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
            limits: *limits,
        })
    }

    /// Returns the limits the document was parsed under.
    ///
    /// [`parse`](Self::parse) and [`FromStr`] use [`Limits::DEFAULT`]. [`update`](Self::update)
    /// reads the serialized texts under these limits and refuses a result that passes them.
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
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

    /// Reads the document as the generated type `T`, and refuses a document that holds what
    /// `T` does not declare.
    ///
    /// The check is the one
    /// [`from_metadata_xml`](crate::traits::XmlSerializable::from_metadata_xml) makes: the text
    /// of the document is scanned once, under the [`Limits`] the document was parsed under,
    /// for what [`undeclared_elements`](crate::descriptor::undeclared_elements),
    /// [`undeclared_values`](crate::descriptor::undeclared_values) and
    /// [`nil_required_elements`](crate::descriptor::nil_required_elements) find against the
    /// descriptor of `T`, and is deserialized only when the scan finds nothing. The findings
    /// are reported in the order elements, values, nil elements.
    ///
    /// # Errors
    ///
    /// Returns [`XmlError::Deserialize`] when the local name of the root element is not
    /// [`T::XML_ROOT_ELEMENT`](MetadataType::XML_ROOT_ELEMENT), and when the content is not
    /// valid for `T`, including when the document is nested deeper than
    /// [`UNDECLARED_MAX_DEPTH`](crate::descriptor::UNDECLARED_MAX_DEPTH) elements, even if the
    /// limits it was parsed under allow more.
    ///
    /// Returns [`XmlError::Undeclared`] when the document holds an element `T` does not
    /// declare, [`XmlError::UndeclaredValues`] when it holds no such element and holds an
    /// element whose text is not a value the enum of its field declares, and
    /// [`XmlError::NilRequired`] when it holds neither and holds an element that states
    /// `xsi:nil="true"` in a field that cannot be without a value.
    pub fn read<T: MetadataType>(&self) -> Result<T, XmlError> {
        self.read_as(
            T::XML_ROOT_ELEMENT,
            T::DESCRIPTOR,
            deserialize_unchecked::<T>,
        )
    }

    /// Writes `value` into the document, changing only what differs from what `T` reads from
    /// the document now.
    ///
    /// The document is read as [`read`](Self::read) reads it, so a document that holds an
    /// element or an enum value `T` does not declare, or `xsi:nil` in a field that needs a
    /// value, is refused with [`UpdateError::Read`] and is not changed. The content `T` does
    /// not declare that a document that reads can hold is its comments, its processing
    /// instructions, its namespace declarations, its attributes with the prefix `xsi`, and
    /// what stands inside an element the check does not look into. Any other attribute that
    /// `T` has no field for is undeclared, and the document is refused.
    ///
    /// The document as `T` reads it (`base`) is serialized, the value (`new`) is serialized,
    /// and the difference between the two is applied to the document. An element whose value
    /// is unchanged keeps its place, comments, attributes, form (`<a/>` or `<a></a>`) and
    /// text as written. A comment or a
    /// processing instruction is content that `T` does not declare, so it is never removed with
    /// the element it stands above or beside; only the comments and processing instructions
    /// inside a removed, replaced or retexted element go with it. Text and CDATA sections that
    /// stand directly inside an element that is replaced whole, or whose text changes, are the
    /// value of the element and are replaced with it.
    ///
    /// After `Ok` the document reads as a value that serializes to the same text as `value`,
    /// and the document equals the document parsed from its own text. Updating a document
    /// with the value it reads leaves [`to_xml`](Self::to_xml) unchanged, and updating it
    /// twice with one value is the same as updating it once. The document is unchanged when
    /// the call returns an error.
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
    /// class.status = Some(ApexCodeUnitStatus::Deleted);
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
    /// the document does not read as `T`, which includes a document that holds what `T` does
    /// not declare, as [`read`](Self::read) refuses it, and a document nested deeper than
    /// [`UNDECLARED_MAX_DEPTH`](crate::descriptor::UNDECLARED_MAX_DEPTH) elements whatever its
    /// limits allow, [`UpdateError::Serialize`] when a value does not
    /// serialize, [`UpdateError::Serialized`] when a serialized text is not a document
    /// that [`parse_within`](Self::parse_within) reads under the limits of the document, for
    /// instance because it is nested deeper than they allow, [`UpdateError::Namespace`]
    /// when a prefix the update writes is bound to another namespace in the document,
    /// [`UpdateError::ExceedsLimits`] when the result exceeds the limits of the document, and
    /// [`UpdateError::NotApplied`] when the result lost content of the document that the
    /// merge did not remove, or does not read back as the value.
    ///
    /// # How child elements are merged
    ///
    /// The child elements of an element are merged in groups of one local name, and a
    /// namespace prefix does not make a name differ:
    ///
    /// - A group that is equal in `base` and `new` is not touched.
    /// - When the document holds a number of items of the name other than `base` does, all of
    ///   them are removed and the items of `new` are inserted where the first of them stood.
    /// - Otherwise item `i` of the document stands for item `i` of `base`. Items of `base` and
    ///   `new` are equal when their names, attributes (as decoded values, in any order) and,
    ///   for an element with no child element, decoded text are equal, and their child
    ///   elements are equal in pairs. The common prefix and the common suffix of equal items
    ///   are matched, and the items between them are matched in order: each item of `new`
    ///   takes the first equal item of `base` that stands after the previous match. A matched
    ///   item keeps its nodes in the document, so what `T` does not declare inside it stays.
    ///   An item of `base` that is not matched is removed, and an item of `new` that is not
    ///   matched is inserted. An item that moved backward is not matched, so it is removed
    ///   where it stood and inserted where it now belongs, as serialized. Between two matches,
    ///   a run of unmatched items of `base` and a run of unmatched items of `new` of the same
    ///   length are paired in order and each pair is merged: the attributes and the text
    ///   change in place, and the child elements are merged by these same rules. Runs of
    ///   different lengths are removed and inserted. Pairing by position means that content
    ///   the document holds and `T` does not declare stays in the item at its position, which
    ///   is not always the item it was written for: when two items swap their keys and the
    ///   two runs have the same length, each item keeps its undeclared content and takes the
    ///   other's key.
    /// - An element that is a leaf in `base` and has children in `new`, or the reverse, is
    ///   merged in place when the document's element holds a child element, a comment or a
    ///   processing instruction, so that the content `T` does not declare stays; otherwise it
    ///   is replaced. When the text of such an element is added, any whitespace that ends its
    ///   content is removed, because text that stands next to whitespace reads as one text.
    ///   An element that is a leaf in `base`, in `new` and in the document is merged in place,
    ///   and its comments and processing instructions go with its text when the text changes.
    ///
    /// # Attributes
    ///
    /// The attributes of an element are merged one at a time, and the attributes of the root
    /// element like those of any element, except for the namespace declarations. An attribute
    /// of the document that `base` does not have is content `T` does not declare, and stays
    /// when the element is merged in place, when its text changes and when it is replaced:
    /// the replacement keeps it after the attributes of `new`. Attributes of the XML Schema
    /// instance namespace, such as `xsi:type` and `xsi:nil`, are matched by their local name,
    /// whatever prefix each of the three documents binds to that namespace, and are written
    /// with the prefix the document binds, or with the prefix of `new` and a declaration on
    /// the root when it binds none.
    ///
    /// # Layout of inserted elements
    ///
    /// An item is removed with the whitespace that precedes it, so a removal leaves no blank
    /// line. A new item is inserted after the element that precedes it in the order of the
    /// serialized value, or before the first child element when no element of a preceding
    /// name exists, or after the last comment or run of text of a parent that holds no child
    /// element. It follows a copy of the last line of the whitespace that precedes its
    /// neighbour, when that whitespace gives the layout. An inserted subtree is laid out in
    /// the style of the document: the line ending and the indentation unit are taken from the
    /// whitespace before the neighbour and the depth of the parent, and each level of the
    /// subtree is one unit deeper.
    ///
    /// When the line ending or the unit cannot be taken from the document, the insert is
    /// written on lines of its own with the line ending of the whitespace before the
    /// neighbour or else the first line ending that occurs in the document, and a unit of
    /// four spaces, the indentation Salesforce writes, at the depth of the parent plus one.
    /// This happens when whitespace stands before the neighbour and the parent holds no text,
    /// and the whitespace has no line ending, an indentation that is not a whole number of
    /// units for its depth or a unit longer than 16 bytes; and when the parent holds no child
    /// element and no text and either holds only whitespace or has whitespace before its last
    /// comment. The closing tag of a parent that had no child element is then put on a line
    /// of its own at the indentation of the parent. When no layout can be taken from the
    /// whitespace and none is written on lines of its own, as in a document that has no line
    /// ending anywhere, a neighbour with no whitespace before it, a parent that holds text, or
    /// a parent that holds a comment with no whitespace before it, the insert has no
    /// whitespace added: it is in the serializer's compact form, and no whitespace of the
    /// document is copied before it, wherever else in the document a line ending occurs.
    /// The subtree of a replaced element follows the same layout, below the
    /// whitespace that stood before the element, which is kept. The size of the result is
    /// therefore at most the sizes of the document and of the serialized value, and, for each
    /// element inserted or replaced, a line ending and an indentation of at most 16 bytes for
    /// each level of its depth. Two runs of text that a removal leaves side by side become
    /// one.
    ///
    /// # Namespaces
    ///
    /// The name of an inserted element is written in the namespace that the document uses for
    /// the elements of the type. It has no prefix when the root element of the document has
    /// the default namespace that the root element of the serialized value declares. Otherwise
    /// it has the prefix that the root element of the document binds to that namespace, the
    /// prefix of the name of the root first. When the document does not use that namespace at
    /// all, because the root has no `xmlns`, another default namespace or a prefix of another
    /// namespace, the name is written as the name of the root is, with the same prefix or
    /// none.
    ///
    /// The name and attributes of the root element are kept, and its declared attributes are
    /// merged. A prefix resolves where it is written, whether the attribute is merged into an
    /// element of the document or is part of a subtree that is inserted or replaces an element,
    /// in which case it is written inside the parent where the subtree lands. A subtree that
    /// replaces an element keeps the namespace declarations of that element, which the
    /// replacement does not set, so those declarations are in scope on the whole subtree. An
    /// attribute of the XML Schema instance namespace takes the prefix that the document binds
    /// to that namespace at its element. When the document binds none there, the prefix of the
    /// serialized value is declared on the root, and the same holds for the prefix in the value
    /// of a written `xsi:type` attribute, when the root of the serialized value declares it.
    /// The update declares on the root only the prefixes that the root of the serialized value
    /// declares, so a prefix that the serialized value does not declare is written as given,
    /// and where the document does not bind it either it is as unbound in the result as it is
    /// in the value.
    ///
    /// What the update writes lands in the namespace that it has in the serialized value, or
    /// the update fails with [`UpdateError::Namespace`]. This is checked where each inserted
    /// or replacing element and each attribute is written, in the scope of the document there:
    /// the declarations of the element it lands in and of its ancestors, and for a replacing
    /// element the declarations it keeps. It fails when
    ///
    /// - a prefix that the update writes, in the name of an element, in the name of an
    ///   attribute or in the value of `xsi:type`, is bound where it is written to another
    ///   namespace than the root of the serialized value binds it to;
    /// - the name of an inserted or replacing element has no prefix in the serialized value
    ///   and the default namespace where it lands is not the default namespace of the root of
    ///   the document, `xmlns=""` included, when the name is written without a prefix;
    /// - the name is written with the prefix that the root of the document binds, and that
    ///   prefix is bound where it lands to another namespace than at the root of the document;
    /// - the value of `xsi:type` has no prefix and the default namespace where it is written
    ///   is not the default namespace of the root of the serialized value.
    ///
    /// An element that is changed in place keeps its name, and a name that is already written
    /// in the document is not checked.
    ///
    /// # Checks on the result
    ///
    /// The result is built apart from the document and checked before it replaces the
    /// document:
    ///
    /// - The merge counts the comments, processing instructions, elements and attributes it
    ///   removes and the ones it adds, and the result must hold as many of each as the
    ///   document, less the removed, plus the added. Content of the document that the merge
    ///   did not remove, whether `T` declares it or not, is therefore in the result.
    /// - The result must be within the [`Limits`] the document was parsed under, which
    ///   [`limits`](Self::limits) returns: the length of its text, its nodes, its depth, its
    ///   names and its attributes for each element. The counts are made in one pass over the
    ///   nodes, without serializing the result. The merge also counts the bytes of text it
    ///   adds, and stops with [`UpdateError::ExceedsLimits`] as soon as they are more than
    ///   [`max_input_bytes`](Limits::max_input_bytes), before the rest of the result is built.
    ///   The bytes of the lines that lay out the children of one inserted element are counted
    ///   before they are written, and the copying of a subtree stops at the limit as well, so
    ///   what the merge has added exceeds the limit by at most one node, or one line.
    /// - The result must read as `T` and serialize to what `value` serializes to. When `value`
    ///   does not serialize to what it reads back as, for instance because of a carriage
    ///   return in a text, the result must serialize to what the serialized value reads back
    ///   as.
    ///
    /// # Memory
    ///
    /// At its peak an update holds four trees: the document, the copy that the merge changes
    /// and replaces the document with, and the trees parsed from the two serialized texts. The
    /// two parsed trees are read under the limits of the document, so each has at most
    /// [`max_nodes`](Limits::max_nodes) nodes, and the copy has the nodes of the document plus
    /// the nodes the merge adds, which its limits are checked against when the merge ends.
    pub fn update<T: MetadataType>(&mut self, value: &T) -> Result<(), UpdateError> {
        if self.root_local_name() != T::XML_ROOT_ELEMENT {
            return Err(UpdateError::RootMismatch {
                expected: T::XML_ROOT_ELEMENT.to_owned(),
            });
        }
        let current: T = self.read().map_err(UpdateError::Read)?;
        let base = current.to_metadata_xml().map_err(UpdateError::Serialize)?;
        let new = value.to_metadata_xml().map_err(UpdateError::Serialize)?;
        self.update_texts(&base, &new, |result| {
            result.read::<T>().ok()?.to_metadata_xml().ok()
        })
    }

    /// Reads the document with `read` after checking that the local name of the root element
    /// is `root` and that the document holds nothing the type described by `descriptor` does
    /// not declare.
    ///
    /// The text of the document is scanned once, by
    /// [`check_declared`](crate::descriptor::check_declared) under the limits the document
    /// was parsed under, which its text is within.
    pub(crate) fn read_as<T>(
        &self,
        root: &str,
        descriptor: &'static TypeDescriptor,
        read: impl FnOnce(&str, &Limits) -> Result<T, XmlError>,
    ) -> Result<T, XmlError> {
        if self.root_local_name() != root {
            return Err(XmlError::Deserialize(root_mismatch(root).into()));
        }
        let xml = self.to_xml();
        check_declared(descriptor, &xml, &self.limits)?;
        read(&xml, &self.limits)
    }
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Document")
            .field("root", &self.root_name())
            .field("nodes", &self.nodes.len())
            .finish()
    }
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_xml())
    }
}

impl FromStr for Document {
    type Err = DocumentError;

    /// Parses `xml` under [`Limits::DEFAULT`], as [`Document::parse`] does.
    fn from_str(xml: &str) -> Result<Self, DocumentError> {
        Self::parse(xml)
    }
}

/// The message for a document whose root element is not `expected`.
fn root_mismatch(expected: &str) -> String {
    format!("the root element is not named {expected}")
}
