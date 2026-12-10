//! A read-only view of the elements of a [`Document`] for the rest of the crate.

use super::node::{Kind, NodeId};
use super::Document;

/// One element of a document.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Element<'d> {
    document: &'d Document,
    id: NodeId,
}

/// One child of an element, in document order.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Child<'d> {
    /// An element.
    Element(Element<'d>),
    /// Character data and references, as written.
    Text(&'d str),
    /// The content of a CDATA section, without `<![CDATA[` and `]]>`.
    CData(&'d str),
    /// A comment or a processing instruction.
    Other,
}

impl Document {
    /// Returns the root element.
    pub(crate) fn root_element(&self) -> Element<'_> {
        Element {
            document: self,
            id: self.root,
        }
    }
}

impl<'d> Element<'d> {
    fn open(&self) -> (&'d str, usize) {
        match &self.document.nodes[self.id.0].kind {
            Kind::Element { open, name_len, .. } => (open.as_str(), *name_len),
            _ => ("", 0),
        }
    }

    /// Returns the name as written, with its prefix.
    pub(crate) fn name(&self) -> &'d str {
        self.document.nodes[self.id.0].name()
    }

    /// Returns the start tag, or the empty-element tag, from `<` to `>`.
    pub(crate) fn open_tag(&self) -> &'d str {
        self.open().0
    }

    /// Returns the length in bytes of the name after the `<` of [`open_tag`](Self::open_tag).
    pub(crate) fn name_len(&self) -> usize {
        self.open().1
    }

    /// Returns the children, in document order.
    pub(crate) fn children(&self) -> impl Iterator<Item = Child<'d>> + 'd {
        let document = self.document;
        document.nodes[self.id.0]
            .children
            .iter()
            .map(move |&id| match &document.nodes[id.0].kind {
                Kind::Element { .. } => Child::Element(Element { document, id }),
                Kind::Text(raw) => Child::Text(raw),
                Kind::CData(raw) => Child::CData(
                    raw.strip_prefix("<![CDATA[")
                        .and_then(|inner| inner.strip_suffix("]]>"))
                        .expect("the scanner keeps a CDATA section with its delimiters"),
                ),
                Kind::Comment(_) | Kind::ProcessingInstruction(_) | Kind::Declaration(_) => {
                    Child::Other
                }
            })
    }
}
