//! The operations of the merge on the node list of a [`Document`]: reading elements and text,
//! changing the content of an element, copying a subtree of another document, and compacting
//! the node list.

use super::layout::line_ending;
use super::namespaces::{with_name_prefix, Landing, NamePrefix, Prefixes};
use super::verify::{not_applied, Accounts, Budget};
use crate::document::node::{Kind, Node, NodeId};
use crate::document::{Document, UpdateError};
use quick_xml::escape::unescape;
use std::borrow::Cow;

/// What copying a subtree of `new` into `old` records and applies.
pub(super) struct Imports<'m> {
    /// The namespace prefixes of the attributes copied, and whether one of them is bound to
    /// another namespace where the copy lands.
    pub(super) prefixes: &'m mut Prefixes,
    /// How the names of the elements copied are written.
    pub(super) name_prefix: &'m NamePrefix,
    /// The element of `old` that the copies are placed in, with the prefix declarations in
    /// scope in `old` and in the document copied from.
    pub(super) landing: Landing<'m>,
    /// The content copied is added to `added`, and the content of `old` that copying replaces
    /// is added to `dropped`.
    pub(super) accounts: &'m mut Accounts,
}

/// Decodes the references of an attribute value or text as written; a reference that is not
/// one of the five predefined entities or a character reference is kept as written.
pub(super) fn decode(raw: &str) -> Cow<'_, str> {
    unescape(raw).unwrap_or(Cow::Borrowed(raw))
}

/// Whether `raw` is a run of XML whitespace.
pub(super) fn is_whitespace(raw: &str) -> bool {
    !raw.is_empty()
        && raw
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
}

impl Document {
    /// The first line ending that occurs anywhere in the document: in a run of text, a
    /// comment, a CDATA section, a processing instruction, the declaration or a tag.
    pub(super) fn line_ending(&self) -> Option<&'static str> {
        self.nodes.iter().find_map(|node| match &node.kind {
            Kind::Element { open, close, .. } => {
                line_ending(open).or_else(|| close.as_deref().and_then(line_ending))
            }
            Kind::Text(raw)
            | Kind::CData(raw)
            | Kind::Comment(raw)
            | Kind::ProcessingInstruction(raw)
            | Kind::Declaration(raw) => line_ending(raw),
        })
    }

    /// Whether `children` hold a run of text that is not whitespace, or a CDATA section.
    pub(super) fn holds_text(&self, children: &[NodeId]) -> bool {
        children
            .iter()
            .any(|&id| match self.nodes.get(id.0).map(|node| &node.kind) {
                Some(Kind::Text(raw)) => !is_whitespace(raw),
                Some(Kind::CData(_)) => true,
                _ => false,
            })
    }

    /// The child elements of an element, in document order.
    pub(super) fn child_elements(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes[id.0]
            .children
            .iter()
            .copied()
            .filter(|&child| self.is_element(child))
    }

    pub(super) fn is_element(&self, id: NodeId) -> bool {
        self.nodes
            .get(id.0)
            .is_some_and(|node| matches!(node.kind, Kind::Element { .. }))
    }

    /// The raw text of a node that is a run of whitespace.
    pub(super) fn whitespace(&self, id: NodeId) -> Option<&str> {
        match &self.nodes.get(id.0)?.kind {
            Kind::Text(raw) if is_whitespace(raw) => Some(raw),
            _ => None,
        }
    }

    pub(super) fn is_text(&self, id: NodeId) -> bool {
        self.nodes
            .get(id.0)
            .is_some_and(|node| matches!(node.kind, Kind::Text(_)))
    }

    /// Whether an element has no child element.
    pub(super) fn is_leaf(&self, id: NodeId) -> bool {
        self.child_elements(id).next().is_none()
    }

    /// Whether an element has a child that is a comment or a processing instruction.
    pub(super) fn holds_comment_or_instruction(&self, id: NodeId) -> bool {
        self.nodes[id.0].children.iter().any(|&child| {
            matches!(
                self.nodes[child.0].kind,
                Kind::Comment(_) | Kind::ProcessingInstruction(_)
            )
        })
    }

    /// The name of an element without its namespace prefix.
    pub(super) fn local_name(&self, id: NodeId) -> &str {
        let name = self.nodes[id.0].name();
        name.split_once(':').map_or(name, |(_, local)| local)
    }

    /// The decoded text of an element: its runs of text and the contents of its CDATA
    /// sections, without its comments and instructions.
    pub(super) fn leaf_text(&self, id: NodeId) -> Cow<'_, str> {
        let mut text: Option<Cow<'_, str>> = None;
        for child in &self.nodes[id.0].children {
            let piece = match &self.nodes[child.0].kind {
                Kind::Text(raw) => decode(raw),
                Kind::CData(raw) => Cow::Borrowed(
                    raw.strip_prefix("<![CDATA[")
                        .and_then(|inner| inner.strip_suffix("]]>"))
                        .unwrap_or(raw),
                ),
                _ => continue,
            };
            text = Some(match text {
                None => piece,
                Some(mut so_far) => {
                    so_far.to_mut().push_str(&piece);
                    so_far
                }
            });
        }
        text.unwrap_or(Cow::Borrowed(""))
    }

    /// Replaces the content of the element `id` by copies of the content of `source` in
    /// `from`.
    pub(super) fn set_content(
        &mut self,
        id: NodeId,
        (from, source): (&Document, NodeId),
        imports: &mut Imports<'_>,
    ) {
        let content = self.import_all(from, &from.nodes[source.0].children, imports);
        let has_content = !content.is_empty();
        for &child in &self.nodes[id.0].children {
            match self.nodes.get(child.0).map(|node| &node.kind) {
                Some(Kind::Comment(_)) => imports.accounts.dropped.comments += 1,
                Some(Kind::ProcessingInstruction(_)) => imports.accounts.dropped.instructions += 1,
                _ => {}
            }
        }
        self.nodes[id.0].children = content;
        if has_content {
            self.expand_empty(id);
        }
    }

    /// Appends copies of the content of `source` in `from` to the children of the element
    /// `id`.
    ///
    /// A run of whitespace that ends the children is removed first when there is content to
    /// append: the text that follows it would otherwise be read as one run with it, and the
    /// element would read back with the whitespace in its text.
    pub(super) fn append_content(
        &mut self,
        id: NodeId,
        (from, source): (&Document, NodeId),
        imports: &mut Imports<'_>,
    ) {
        let content = self.import_all(from, &from.nodes[source.0].children, imports);
        if content.is_empty() {
            return;
        }
        self.expand_empty(id);
        let mut children = std::mem::take(&mut self.nodes[id.0].children);
        while children
            .last()
            .is_some_and(|&last| self.whitespace(last).is_some())
        {
            children.pop();
        }
        children.extend(content);
        self.nodes[id.0].children = children;
    }

    /// Removes the runs of text, other than whitespace, and the CDATA sections that are
    /// children of the element `id`.
    pub(super) fn remove_text(&mut self, id: NodeId) {
        let children = std::mem::take(&mut self.nodes[id.0].children);
        let kept: Vec<NodeId> = children
            .into_iter()
            .filter(
                |&child| match self.nodes.get(child.0).map(|node| &node.kind) {
                    Some(Kind::Text(raw)) => is_whitespace(raw),
                    Some(Kind::CData(_)) => false,
                    _ => true,
                },
            )
            .collect();
        self.nodes[id.0].children = kept;
    }

    /// Turns an empty-element tag into a start tag and an end tag; any other element is kept.
    pub(super) fn expand_empty(&mut self, id: NodeId) {
        if let Kind::Element {
            open,
            name_len,
            close: close @ None,
        } = &mut self.nodes[id.0].kind
        {
            let end = format!("</{}>", open.get(1..1 + *name_len).unwrap_or_default());
            let start = open
                .strip_suffix("/>")
                .unwrap_or(open.as_str())
                .trim_end()
                .to_owned();
            *open = format!("{start}>");
            *close = Some(end);
        }
    }

    /// Adds a node that has no children and no parent yet, and counts its text in `budget` as
    /// added.
    pub(super) fn push_node(&mut self, kind: Kind, budget: &mut Budget) -> NodeId {
        budget.spend(kind.text_len());
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            kind,
            children: Vec::new(),
        });
        id
    }

    /// Copies each of the subtrees at `items` of `from` into the node list, as
    /// [`import`](Self::import) does, and returns the copies. The copying stops when the budget
    /// of `imports` is spent, so the copies are fewer than the items then.
    pub(super) fn import_all(
        &mut self,
        from: &Document,
        items: &[NodeId],
        imports: &mut Imports<'_>,
    ) -> Vec<NodeId> {
        let mut copies = Vec::new();
        for &item in items {
            if imports.accounts.budget.exhausted() {
                break;
            }
            copies.push(self.import(from, item, imports));
        }
        copies
    }

    /// Copies the subtree at `id` of `from` into the node list, without a parent, and
    /// returns the copy of `id`. The namespace prefixes of the attributes copied are recorded
    /// in `imports`, and an element name without a prefix is written as `imports` says.
    ///
    /// The copying stops after the first node when the budget of `imports` is spent, so the
    /// copy is then a part of the subtree.
    pub(super) fn import(
        &mut self,
        from: &Document,
        id: NodeId,
        imports: &mut Imports<'_>,
    ) -> NodeId {
        let root = NodeId(self.nodes.len());
        let mut pending = vec![(id, None::<NodeId>)];
        let mut renamed: Vec<(String, String)> = Vec::new();
        while let Some((source, parent)) = pending.pop() {
            if self.nodes.len() > root.0 && imports.accounts.budget.exhausted() {
                break;
            }
            let Some(node) = from.nodes.get(source.0) else {
                continue;
            };
            let added = &mut imports.accounts.added;
            match &node.kind {
                Kind::Element { .. } => {
                    imports
                        .prefixes
                        .check_name(&imports.landing, imports.name_prefix, node.name());
                    added.elements += 1;
                    for (name, key, raw) in from.named_attributes(imports.landing.new, source) {
                        added.attributes += 1;
                        let written = imports.prefixes.attribute_key(
                            &imports.landing,
                            &name,
                            (&key, &raw),
                            None,
                        );
                        if written != key {
                            renamed.push((key, written));
                        }
                    }
                }
                Kind::Comment(_) => added.comments += 1,
                Kind::ProcessingInstruction(_) => added.instructions += 1,
                Kind::Text(_) | Kind::CData(_) | Kind::Declaration(_) => {}
            }
            let kind = with_name_prefix(&node.kind, imports.name_prefix);
            let copy = self.push_node(kind, &mut imports.accounts.budget);
            for (key, written) in renamed.drain(..) {
                self.rename_attribute(copy, &key, &written);
            }
            if let Some(parent) = parent {
                self.nodes[parent.0].children.push(copy);
            }
            pending.extend(node.children.iter().rev().map(|&child| (child, Some(copy))));
        }
        root
    }

    /// Rebuilds the node list without the nodes that were removed, in document order, so a
    /// document that was updated is equal to the document parsed from its text. The nodes are
    /// moved, not copied.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::NotApplied`] when a node is reached twice from the top of the
    /// document, or when the root element is not reached.
    pub(in crate::document) fn compact(&mut self) -> Result<(), UpdateError> {
        let mut old: Vec<Option<Node>> = std::mem::take(&mut self.nodes)
            .into_iter()
            .map(Some)
            .collect();
        let top = std::mem::take(&mut self.top);
        self.nodes.reserve(old.len());
        let mut root = None;
        let mut pending: Vec<(NodeId, Option<NodeId>)> =
            top.into_iter().rev().map(|id| (id, None)).collect();
        while let Some((source, parent)) = pending.pop() {
            // A node that was taken already was reached twice, or is not a node of the tree.
            let Some(Node { kind, children }) = old.get_mut(source.0).and_then(Option::take) else {
                return Err(not_applied());
            };
            let copy = NodeId(self.nodes.len());
            pending.extend(children.into_iter().rev().map(|child| (child, Some(copy))));
            self.nodes.push(Node {
                kind,
                children: Vec::new(),
            });
            match parent {
                Some(parent) => {
                    if let Some(node) = self.nodes.get_mut(parent.0) {
                        node.children.push(copy);
                    }
                }
                None => self.top.push(copy),
            }
            if source == self.root {
                root = Some(copy);
            }
        }
        self.root = root.ok_or_else(not_applied)?;
        Ok(())
    }
}
