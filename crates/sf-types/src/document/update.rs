//! The three-way merge of trees that [`Document::update`] applies.
//!
//! Three documents take part. `old` is the document as it stands. `base` is the text that the
//! typed view of `old` serializes to, and `new` is the text that the changed value serializes
//! to. The difference between `base` and `new` is what the caller changed, and [`Merge`]
//! applies exactly that difference to `old`.
//!
//! The merge walks the three trees together with an explicit stack of triples of elements, so
//! the depth of a document costs heap and no call stack. At each triple the child elements of
//! the three are grouped by local name and each group is merged on its own:
//!
//! 1. A group that is equal in `base` and `new` is left as `old` has it.
//! 2. When `old` has as many items of the group as `base`, item `i` of `old` stands for item
//!    `i` of `base`. A pair of items that differs is merged in place, and a group whose length
//!    changed keeps the common prefix and suffix of `base` and `new` and replaces what is
//!    between them.
//! 3. When `old` has another number of items, all of them are replaced by the items of `new`.
//!
//! Items are removed and inserted with the whitespace that precedes them, so a removal leaves
//! no blank line and an insertion is indented like its neighbours.

use super::node::{Kind, Node, NodeId};
use super::{Document, UpdateError};
use quick_xml::escape::unescape;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

impl Document {
    /// Applies to the document the difference between the documents of the texts `base` and
    /// `new`.
    ///
    /// `base` is what the typed view of the document serializes to, and `new` what the value
    /// to write serializes to. The document is unchanged when an error is returned.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::Serialized`] when `base` or `new` is not a document that
    /// [`Document::parse`] accepts.
    pub(crate) fn update_with(&mut self, base: &str, new: &str) -> Result<(), UpdateError> {
        let base = Document::parse(base).map_err(UpdateError::Serialized)?;
        let new = Document::parse(new).map_err(UpdateError::Serialized)?;
        Merge {
            old: self,
            base: &base,
            new: &new,
            prefixes: BTreeSet::new(),
        }
        .run();
        Ok(())
    }
}

/// An element in each of the three documents: `(old, base, new)`.
type Triple = (NodeId, NodeId, NodeId);

/// Where to insert items that replace nothing.
#[derive(Clone, Copy)]
enum Place {
    /// After this element of the parent.
    After(NodeId),
    /// Before this element of the parent.
    Before(NodeId),
    /// After the last child of the parent.
    End,
}

/// The state of one merge.
struct Merge<'a> {
    old: &'a mut Document,
    base: &'a Document,
    new: &'a Document,
    /// The namespace prefixes of the attributes written into `old`.
    prefixes: BTreeSet<String>,
}

impl Merge<'_> {
    fn run(mut self) {
        let mut pending: Vec<Triple> = vec![(self.old.root, self.base.root, self.new.root)];
        while let Some(triple) = pending.pop() {
            self.merge_children(triple, &mut pending);
        }
        self.declare_prefixes();
        self.old.compact();
    }

    /// Merges the child elements of one triple, group by group, and pushes the triples of the
    /// children that are to be merged in turn.
    fn merge_children(&mut self, (old, base, new): Triple, pending: &mut Vec<Triple>) {
        let (base_doc, new_doc) = (self.base, self.new);
        let base_groups = base_doc.groups(base);
        let new_groups = new_doc.groups(new);
        let mut current = self.old.groups(old).items;
        for (index, name) in new_groups.order.iter().enumerate() {
            let preceding = new_groups.order.get(..index).unwrap_or_default();
            self.merge_group(
                old,
                Group {
                    name,
                    preceding,
                    base: base_groups.items_of(name),
                    new: new_groups.items_of(name),
                },
                &mut current,
                pending,
            );
        }
        for name in &base_groups.order {
            if !new_groups.items.contains_key(name) {
                self.merge_group(
                    old,
                    Group {
                        name,
                        preceding: &[],
                        base: base_groups.items_of(name),
                        new: &[],
                    },
                    &mut current,
                    pending,
                );
            }
        }
    }

    /// Merges the items of one name. `current` holds the items of each name that `old` has
    /// now, in document order, and is kept up to date.
    fn merge_group(
        &mut self,
        parent: NodeId,
        group: Group<'_>,
        current: &mut BTreeMap<String, Vec<NodeId>>,
        pending: &mut Vec<Triple>,
    ) {
        let Group {
            name,
            preceding,
            base,
            new,
        } = group;
        if self.all_same(base, new) {
            return;
        }
        let old = current.get(name).cloned().unwrap_or_default();
        let result = if old.len() != base.len() {
            let place = if old.is_empty() {
                self.insertion_point(parent, preceding, current)
            } else {
                Place::End
            };
            self.splice(parent, &old, place, new)
        } else if base.len() == new.len() {
            let mut result = Vec::with_capacity(old.len());
            for ((&o, &b), &w) in old.iter().zip(base).zip(new) {
                result.push(if self.same(b, w) {
                    o
                } else {
                    self.merge_item(parent, (o, b, w), pending)
                });
            }
            result
        } else {
            let prefix = (0..base.len().min(new.len()))
                .take_while(|&i| self.same(base[i], new[i]))
                .count();
            let room = base.len().min(new.len()) - prefix;
            let suffix = (0..room)
                .take_while(|&i| self.same(base[base.len() - 1 - i], new[new.len() - 1 - i]))
                .count();
            let removed = &old[prefix..old.len() - suffix];
            let added = &new[prefix..new.len() - suffix];
            let place = match (prefix.checked_sub(1), old.first()) {
                (Some(before), _) => Place::After(old[before]),
                (None, Some(&first)) => Place::Before(first),
                (None, None) => self.insertion_point(parent, preceding, current),
            };
            let inserted = self.splice(parent, removed, place, added);
            let mut result = old[..prefix].to_vec();
            result.extend(inserted);
            result.extend_from_slice(&old[old.len() - suffix..]);
            result
        };
        current.insert(name.to_owned(), result);
    }

    /// The place for the first item of a name that `old` has no item of: after the last item
    /// of the nearest preceding name that `old` has, and before the first child element when
    /// it has none.
    fn insertion_point(
        &self,
        parent: NodeId,
        preceding: &[String],
        current: &BTreeMap<String, Vec<NodeId>>,
    ) -> Place {
        for name in preceding.iter().rev() {
            if let Some(&last) = current.get(name).and_then(|items| items.last()) {
                return Place::After(last);
            }
        }
        match self.old.child_elements(parent).first() {
            Some(&first) => Place::Before(first),
            None => Place::End,
        }
    }

    /// Merges one item that differs between `base` and `new`, and returns the item of `old`
    /// that stands for it afterwards.
    fn merge_item(
        &mut self,
        parent: NodeId,
        (old, base, new): Triple,
        pending: &mut Vec<Triple>,
    ) -> NodeId {
        let (base_doc, new_doc) = (self.base, self.new);
        let leaves = (
            self.old.is_leaf(old),
            base_doc.is_leaf(base),
            new_doc.is_leaf(new),
        );
        match leaves {
            (true, true, true) => {
                self.merge_attributes((old, base, new));
                if base_doc.leaf_text(base) != new_doc.leaf_text(new) {
                    self.old
                        .set_content(old, (new_doc, new), &mut self.prefixes);
                }
                old
            }
            (false, false, false) => {
                self.merge_attributes((old, base, new));
                pending.push((old, base, new));
                old
            }
            _ => {
                let imported = self.old.import(new_doc, new, &mut self.prefixes);
                self.old.replace_child(parent, old, imported);
                imported
            }
        }
    }

    /// Applies the attribute differences between `base` and `new` to `old`, one attribute at
    /// a time.
    fn merge_attributes(&mut self, (old, base, new): Triple) {
        let (base_doc, new_doc) = (self.base, self.new);
        let base_attributes = base_doc.attributes(base);
        let new_attributes = new_doc.attributes(new);
        for &(key, raw) in &new_attributes {
            let unchanged = base_attributes
                .iter()
                .any(|&(k, r)| k == key && decode(r) == decode(raw));
            if !unchanged {
                track_prefix(&mut self.prefixes, key, raw);
                self.old.set_attribute(old, key, raw);
            }
        }
        for &(key, _) in &base_attributes {
            if !new_attributes.iter().any(|&(k, _)| k == key) {
                self.old.remove_attribute(old, key);
            }
        }
    }

    /// Removes `remove` from `parent` with the whitespace before each, then inserts copies of
    /// the `new` items, each after a copy of that whitespace, where the first removed item
    /// stood or, when nothing is removed, at `place`. Returns the inserted items.
    fn splice(
        &mut self,
        parent: NodeId,
        remove: &[NodeId],
        place: Place,
        new: &[NodeId],
    ) -> Vec<NodeId> {
        let (index, whitespace) = match remove.first() {
            Some(&first) => {
                let Some(index) = self.old.child_index(parent, first) else {
                    return Vec::new();
                };
                let whitespace = self.old.whitespace_before(parent, index);
                let mut start = index;
                for (position, &item) in remove.iter().enumerate() {
                    let removed_at = self.old.remove_with_whitespace(parent, item);
                    if position == 0 {
                        start = removed_at.unwrap_or(index);
                    }
                }
                (start, whitespace)
            }
            None => match place {
                Place::After(anchor) => {
                    let Some(index) = self.old.child_index(parent, anchor) else {
                        return Vec::new();
                    };
                    (index + 1, self.old.whitespace_before(parent, index))
                }
                Place::Before(anchor) => {
                    let Some(index) = self.old.child_index(parent, anchor) else {
                        return Vec::new();
                    };
                    let whitespace = self.old.whitespace_before(parent, index);
                    (index - usize::from(whitespace.is_some()), whitespace)
                }
                Place::End => {
                    self.old.expand_empty(parent);
                    (self.old.nodes[parent.0].children.len(), None)
                }
            },
        };
        let new_doc = self.new;
        self.old.insert_items(
            parent,
            index,
            whitespace.as_deref(),
            (new_doc, new),
            &mut self.prefixes,
        )
    }

    /// Adds to the root of `old` the declaration of each namespace prefix that an attribute
    /// written by the merge uses, or that the value of an `xsi:type` attribute written by the
    /// merge uses, when the root of `new` declares it and the root of `old` does not. The
    /// declarations are added in the order of the root of `new`.
    fn declare_prefixes(&mut self) {
        let new_doc = self.new;
        let root = self.old.root;
        let prefixes = std::mem::take(&mut self.prefixes);
        for &(key, raw) in &new_doc.attributes(new_doc.root) {
            let Some(prefix) = key.strip_prefix("xmlns:") else {
                continue;
            };
            if !prefixes.contains(prefix) {
                continue;
            }
            let declared = self.old.attributes(root).iter().any(|&(k, _)| k == key);
            if !declared {
                self.old.set_attribute(root, key, raw);
            }
        }
    }

    /// Whether the items of two lists are equal in pairs.
    fn all_same(&self, base: &[NodeId], new: &[NodeId]) -> bool {
        base.len() == new.len() && base.iter().zip(new).all(|(&b, &w)| self.same(b, w))
    }

    /// Whether two items are equal as trees.
    fn same(&self, base: NodeId, new: NodeId) -> bool {
        trees_equal(self.base, base, self.new, new)
    }
}

/// The items of one name in the child elements of a triple.
struct Group<'a> {
    name: &'a str,
    /// The names before this one in the order of `new`.
    preceding: &'a [String],
    base: &'a [NodeId],
    new: &'a [NodeId],
}

/// The child elements of an element, grouped by local name.
struct Groups {
    /// The names in the order of their first item.
    order: Vec<String>,
    items: BTreeMap<String, Vec<NodeId>>,
}

impl Groups {
    /// The items of `name`, none when there is no child element of that name.
    fn items_of(&self, name: &str) -> &[NodeId] {
        self.items.get(name).map_or(&[], Vec::as_slice)
    }
}

/// Whether the trees at `x` of `a` and at `y` of `b` are equal: the same element names, the
/// same attributes as pairs of a name and a decoded value in any order, and, for an element
/// with no child element, the same decoded text.
fn trees_equal(a: &Document, x: NodeId, b: &Document, y: NodeId) -> bool {
    let mut pending = vec![(x, y)];
    while let Some((x, y)) = pending.pop() {
        if a.local_name(x) != b.local_name(y) || a.decoded_attributes(x) != b.decoded_attributes(y)
        {
            return false;
        }
        let (xs, ys) = (a.child_elements(x), b.child_elements(y));
        if xs.is_empty() && ys.is_empty() {
            if a.leaf_text(x) != b.leaf_text(y) {
                return false;
            }
        } else if xs.len() == ys.len() {
            pending.extend(xs.into_iter().zip(ys));
        } else {
            return false;
        }
    }
    true
}

/// Decodes the references of an attribute value or text as written; a reference that is not
/// one of the five predefined entities or a character reference is kept as written.
fn decode(raw: &str) -> Cow<'_, str> {
    unescape(raw).unwrap_or(Cow::Borrowed(raw))
}

/// Records the namespace prefix of the attribute `key`, if it has one that is not `xmlns` or
/// `xml`, and, for `xsi:type`, the prefix of the qualified name in its value `raw`.
fn track_prefix(prefixes: &mut BTreeSet<String>, key: &str, raw: &str) {
    if let Some((prefix, local)) = key.split_once(':') {
        if prefix != "xmlns" && prefix != "xml" {
            prefixes.insert(prefix.to_owned());
        }
        if prefix == "xsi" && local == "type" {
            if let Some((value_prefix, _)) = decode(raw).trim().split_once(':') {
                if !value_prefix.is_empty() {
                    prefixes.insert(value_prefix.to_owned());
                }
            }
        }
    }
}

/// Whether `raw` is a run of XML whitespace.
fn is_whitespace(raw: &str) -> bool {
    !raw.is_empty()
        && raw
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
}

/// The position of one attribute in a start tag.
struct Span {
    key: Range<usize>,
    /// The value without its quotes.
    value: Range<usize>,
}

/// Finds the attributes of the start tag `open`, whose name is `name_len` bytes long.
///
/// The tag was scanned when the document was parsed, so it is well formed; a fault ends the
/// list.
fn attribute_spans(open: &str, name_len: usize) -> Vec<Span> {
    let bytes = open.as_bytes();
    let skip_whitespace = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        at
    };
    let mut spans = Vec::new();
    let mut at = 1 + name_len;
    loop {
        at = skip_whitespace(at);
        if matches!(bytes.get(at), None | Some(b'/' | b'>')) {
            break;
        }
        let key_start = at;
        while bytes
            .get(at)
            .is_some_and(|b| !b.is_ascii_whitespace() && *b != b'=')
        {
            at += 1;
        }
        let key_end = at;
        at = skip_whitespace(at);
        if bytes.get(at) != Some(&b'=') {
            break;
        }
        at = skip_whitespace(at + 1);
        let Some(&quote) = bytes.get(at) else { break };
        let value_start = at + 1;
        at = value_start;
        while bytes.get(at).is_some_and(|b| *b != quote) {
            at += 1;
        }
        if at >= bytes.len() {
            break;
        }
        spans.push(Span {
            key: key_start..key_end,
            value: value_start..at,
        });
        at += 1;
    }
    spans
}

/// Returns `open` with the attribute `key` set to the value `raw`, as written. An attribute
/// that the tag has keeps its quotes and its place, and a new one follows the last.
fn with_attribute(open: &str, name_len: usize, key: &str, raw: &str) -> String {
    let spans = attribute_spans(open, name_len);
    match spans
        .iter()
        .find(|span| open.get(span.key.clone()) == Some(key))
    {
        Some(span) => format!(
            "{}{raw}{}",
            &open[..span.value.start],
            &open[span.value.end..]
        ),
        None => {
            let at = spans.last().map_or(1 + name_len, |span| span.value.end + 1);
            format!("{} {key}=\"{raw}\"{}", &open[..at], &open[at..])
        }
    }
}

/// Returns `open` without the attribute `key` and the whitespace before it.
fn without_attribute(open: &str, name_len: usize, key: &str) -> String {
    let spans = attribute_spans(open, name_len);
    let Some(span) = spans
        .iter()
        .find(|span| open.get(span.key.clone()) == Some(key))
    else {
        return open.to_owned();
    };
    let start = open[..span.key.start].trim_end_matches(|c: char| c.is_ascii_whitespace());
    format!("{start}{}", &open[span.value.end + 1..])
}

impl Document {
    /// The child elements of an element, in document order.
    fn child_elements(&self, id: NodeId) -> Vec<NodeId> {
        self.nodes[id.0]
            .children
            .iter()
            .copied()
            .filter(|child| matches!(self.nodes[child.0].kind, Kind::Element { .. }))
            .collect()
    }

    /// Whether an element has no child element.
    fn is_leaf(&self, id: NodeId) -> bool {
        self.nodes[id.0]
            .children
            .iter()
            .all(|child| !matches!(self.nodes[child.0].kind, Kind::Element { .. }))
    }

    /// The name of an element without its namespace prefix.
    fn local_name(&self, id: NodeId) -> &str {
        let name = self.nodes[id.0].name();
        name.split_once(':').map_or(name, |(_, local)| local)
    }

    /// The child elements of an element grouped by local name.
    fn groups(&self, id: NodeId) -> Groups {
        let mut groups = Groups {
            order: Vec::new(),
            items: BTreeMap::new(),
        };
        for child in self.child_elements(id) {
            let name = self.local_name(child);
            if !groups.items.contains_key(name) {
                groups.order.push(name.to_owned());
            }
            groups.items.entry(name.to_owned()).or_default().push(child);
        }
        groups
    }

    /// The attributes of an element as written: each name with its value before decoding.
    fn attributes(&self, id: NodeId) -> Vec<(&str, &str)> {
        let Kind::Element { open, name_len, .. } = &self.nodes[id.0].kind else {
            return Vec::new();
        };
        attribute_spans(open, *name_len)
            .into_iter()
            .filter_map(|span| Some((open.get(span.key)?, open.get(span.value)?)))
            .collect()
    }

    /// The attributes of an element sorted by name, with their values decoded.
    fn decoded_attributes(&self, id: NodeId) -> Vec<(&str, Cow<'_, str>)> {
        let mut attributes: Vec<_> = self
            .attributes(id)
            .into_iter()
            .map(|(key, raw)| (key, decode(raw)))
            .collect();
        attributes.sort();
        attributes
    }

    /// The decoded text of an element: its runs of text and the contents of its CDATA
    /// sections, without its comments and instructions.
    fn leaf_text(&self, id: NodeId) -> String {
        let mut text = String::new();
        for child in &self.nodes[id.0].children {
            match &self.nodes[child.0].kind {
                Kind::Text(raw) => text.push_str(&decode(raw)),
                Kind::CData(raw) => text.push_str(
                    raw.strip_prefix("<![CDATA[")
                        .and_then(|inner| inner.strip_suffix("]]>"))
                        .unwrap_or(raw),
                ),
                _ => {}
            }
        }
        text
    }

    /// The position of `child` among the children of `parent`.
    fn child_index(&self, parent: NodeId, child: NodeId) -> Option<usize> {
        self.nodes[parent.0]
            .children
            .iter()
            .position(|&candidate| candidate == child)
    }

    /// The whitespace that stands right before the child at `index`, if the child before it
    /// is a run of whitespace.
    fn whitespace_before(&self, parent: NodeId, index: usize) -> Option<String> {
        let previous = *self.nodes[parent.0].children.get(index.checked_sub(1)?)?;
        match &self.nodes[previous.0].kind {
            Kind::Text(raw) if is_whitespace(raw) => Some(raw.clone()),
            _ => None,
        }
    }

    /// Removes a child with the whitespace right before it, and returns the position the
    /// removal started at.
    fn remove_with_whitespace(&mut self, parent: NodeId, child: NodeId) -> Option<usize> {
        let index = self.child_index(parent, child)?;
        let start = index - usize::from(self.whitespace_before(parent, index).is_some());
        self.nodes[parent.0].children.drain(start..=index);
        Some(start)
    }

    /// Puts `new` in the place of the child `old`.
    fn replace_child(&mut self, parent: NodeId, old: NodeId, new: NodeId) {
        if let Some(index) = self.child_index(parent, old) {
            self.nodes[parent.0].children[index] = new;
        }
    }

    /// Copies each of the nodes `items` of `from` into the children of `parent` at `index`,
    /// each after a copy of `whitespace`, and returns the copies.
    fn insert_items(
        &mut self,
        parent: NodeId,
        index: usize,
        whitespace: Option<&str>,
        (from, items): (&Document, &[NodeId]),
        prefixes: &mut BTreeSet<String>,
    ) -> Vec<NodeId> {
        let mut inserted = Vec::with_capacity(items.len());
        let mut children = Vec::with_capacity(2 * items.len());
        for &item in items {
            if let Some(whitespace) = whitespace {
                children.push(self.push_node(Kind::Text(whitespace.to_owned())));
            }
            let copy = self.import(from, item, prefixes);
            children.push(copy);
            inserted.push(copy);
        }
        self.nodes[parent.0].children.splice(index..index, children);
        inserted
    }

    /// Replaces the content of the element `id` by copies of the content of `source` in
    /// `from`.
    fn set_content(
        &mut self,
        id: NodeId,
        (from, source): (&Document, NodeId),
        prefixes: &mut BTreeSet<String>,
    ) {
        let content: Vec<NodeId> = from.nodes[source.0]
            .children
            .iter()
            .map(|&child| self.import(from, child, prefixes))
            .collect();
        let has_content = !content.is_empty();
        self.nodes[id.0].children = content;
        if has_content {
            self.expand_empty(id);
        }
    }

    /// Turns an empty-element tag into a start tag and an end tag; any other element is kept.
    fn expand_empty(&mut self, id: NodeId) {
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

    /// Sets the attribute `key` of an element to `raw`, a value as written.
    fn set_attribute(&mut self, id: NodeId, key: &str, raw: &str) {
        if let Kind::Element { open, name_len, .. } = &mut self.nodes[id.0].kind {
            *open = with_attribute(open, *name_len, key, raw);
        }
    }

    /// Removes the attribute `key` of an element.
    fn remove_attribute(&mut self, id: NodeId, key: &str) {
        if let Kind::Element { open, name_len, .. } = &mut self.nodes[id.0].kind {
            *open = without_attribute(open, *name_len, key);
        }
    }

    /// Adds a node that has no children and no parent yet.
    fn push_node(&mut self, kind: Kind) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            kind,
            children: Vec::new(),
        });
        id
    }

    /// Copies the subtree at `id` of `from` into the node list, without a parent, and
    /// returns the copy of `id`. The namespace prefixes of the attributes copied are added to
    /// `prefixes`.
    fn import(&mut self, from: &Document, id: NodeId, prefixes: &mut BTreeSet<String>) -> NodeId {
        let root = NodeId(self.nodes.len());
        let mut pending = vec![(id, None::<NodeId>)];
        while let Some((source, parent)) = pending.pop() {
            for (key, raw) in from.attributes(source) {
                track_prefix(prefixes, key, raw);
            }
            let node = &from.nodes[source.0];
            let copy = self.push_node(node.kind.clone());
            if let Some(parent) = parent {
                self.nodes[parent.0].children.push(copy);
            }
            pending.extend(node.children.iter().rev().map(|&child| (child, Some(copy))));
        }
        root
    }

    /// Rebuilds the node list without the nodes that were removed, in document order, so a
    /// document that was updated is equal to the document parsed from its text.
    fn compact(&mut self) {
        let old = std::mem::take(&mut self.nodes);
        let top = std::mem::take(&mut self.top);
        let mut root = None;
        let mut pending: Vec<(NodeId, Option<NodeId>)> =
            top.iter().rev().map(|&id| (id, None)).collect();
        while let Some((source, parent)) = pending.pop() {
            let node = &old[source.0];
            let copy = self.push_node(node.kind.clone());
            match parent {
                Some(parent) => self.nodes[parent.0].children.push(copy),
                None => self.top.push(copy),
            }
            if source == self.root {
                root = Some(copy);
            }
            pending.extend(node.children.iter().rev().map(|&child| (child, Some(copy))));
        }
        if let Some(root) = root {
            self.root = root;
        }
    }
}
