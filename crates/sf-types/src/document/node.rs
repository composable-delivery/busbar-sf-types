//! The nodes of a [`Document`](super::Document) and the [`Sink`] that builds them.

use super::scan::{Sink, Token};
use super::DocumentError;

/// The index of a node in the node list of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct NodeId(pub(super) usize);

/// One node of a document: the text of its token as written, and its children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Node {
    pub(super) kind: Kind,
    /// The children of an element, in document order; empty for every other kind.
    pub(super) children: Vec<NodeId>,
}

/// What a node is, with the text of its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// An element.
    Element {
        /// The start tag or empty-element tag, from `<` to `>`.
        open: String,
        /// The length in bytes of the name after the `<` of `open`.
        name_len: usize,
        /// The end tag; `None` for an empty-element tag.
        close: Option<String>,
    },
    /// A run of character data and references.
    Text(String),
    /// A CDATA section.
    CData(String),
    /// A comment.
    Comment(String),
    /// A processing instruction other than the declaration.
    ProcessingInstruction(String),
    /// The XML declaration.
    Declaration(String),
}

impl Kind {
    /// The length in bytes of the text of the token, tags included.
    pub(super) fn text_len(&self) -> usize {
        match self {
            Self::Element { open, close, .. } => open.len() + close.as_ref().map_or(0, String::len),
            Self::Text(raw)
            | Self::CData(raw)
            | Self::Comment(raw)
            | Self::ProcessingInstruction(raw)
            | Self::Declaration(raw) => raw.len(),
        }
    }
}

impl Node {
    /// Returns the name of an element as written, with its prefix; empty for any other kind.
    pub(super) fn name(&self) -> &str {
        match &self.kind {
            Kind::Element { open, name_len, .. } => open.get(1..1 + name_len).unwrap_or_default(),
            _ => "",
        }
    }
}

/// A [`Sink`] that keeps every token as a [`Node`].
#[derive(Default)]
pub(super) struct Builder {
    pub(super) nodes: Vec<Node>,
    /// The nodes that are not inside an element, in document order.
    pub(super) top: Vec<NodeId>,
    /// The root element.
    pub(super) root: Option<NodeId>,
    /// The elements that are open now, outermost first.
    open: Vec<NodeId>,
}

impl Builder {
    /// Adds `kind` as the next child of the innermost open element, or at the top.
    fn push(&mut self, kind: Kind) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            kind,
            children: Vec::new(),
        });
        match self.open.last() {
            Some(parent) => self.nodes[parent.0].children.push(id),
            None => self.top.push(id),
        }
        id
    }
}

impl Sink for Builder {
    type Error = DocumentError;

    fn token(&mut self, token: Token<'_>, offset: usize) -> Result<(), DocumentError> {
        match token {
            Token::Declaration(raw) => {
                self.push(Kind::Declaration(raw.to_owned()));
            }
            Token::Open {
                raw,
                name_len,
                empty,
                ..
            } => {
                let id = self.push(Kind::Element {
                    open: raw.to_owned(),
                    name_len,
                    close: None,
                });
                if self.open.is_empty() {
                    self.root = Some(id);
                }
                if !empty {
                    self.open.push(id);
                }
            }
            Token::Close(raw) => {
                let id = self
                    .open
                    .pop()
                    .ok_or(DocumentError::NotWellFormed { offset })?;
                if let Kind::Element { close, .. } = &mut self.nodes[id.0].kind {
                    *close = Some(raw.to_owned());
                }
            }
            Token::Text(raw) => {
                self.push(Kind::Text(raw.to_owned()));
            }
            Token::CData(raw) => {
                self.push(Kind::CData(raw.to_owned()));
            }
            Token::Comment(raw) => {
                self.push(Kind::Comment(raw.to_owned()));
            }
            Token::ProcessingInstruction(raw) => {
                self.push(Kind::ProcessingInstruction(raw.to_owned()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Node;

    /// The memory statement of `Limits::max_nodes` holds 80 bytes of node storage per node.
    #[test]
    fn a_node_is_at_most_80_bytes() {
        assert!(
            std::mem::size_of::<Node>() <= 80,
            "a node is {} bytes",
            std::mem::size_of::<Node>()
        );
    }
}
