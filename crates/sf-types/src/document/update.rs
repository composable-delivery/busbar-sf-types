//! The three-way merge of trees that [`Document::update`] applies.
//!
//! Three documents take part. `old` is the document as it stands. `base` is the text that the
//! typed view of `old` serializes to, and `new` is the text that the changed value serializes
//! to. The difference between `base` and `new` is what the caller changed, and [`Merge`]
//! applies exactly that difference to a copy of `old`.
//!
//! One structural hash is computed for every element of `base` and `new` before the merge, so
//! two subtrees are compared by hash first and walked only when the hashes agree.
//!
//! The merge walks the three trees together with an explicit stack of triples of elements, so
//! the depth of a document costs heap and no call stack. At each triple the child elements of
//! the three are grouped by local name and each group is merged on its own:
//!
//! 1. A group that is equal in `base` and `new` is left as `old` has it.
//! 2. When `old` has another number of items of the group than `base`, all of them are removed
//!    and the items of `new` are inserted where the first of them stood.
//! 3. Otherwise item `i` of `old` stands for item `i` of `base`, and the items of `base` and
//!    `new` are aligned. The common prefix and the common suffix of equal items are matched,
//!    and the items between are matched in order by hash, each `new` item taking the first
//!    unmatched equal `base` item that follows the previous match. A matched item keeps its
//!    nodes in `old`. Between two matches, a run of unmatched `base` items and a run of
//!    unmatched `new` items of the same length are paired in order and each pair is merged;
//!    runs of different lengths are removed and inserted.
//!
//! The changes to the children of one parent are collected first and applied to its list of
//! children in a single pass. Items are removed and inserted with the whitespace that precedes
//! them, so a removal leaves no blank line, and an inserted subtree is laid out in the
//! indentation of its neighbours.

use super::node::{Kind, Node, NodeId};
use super::{Document, UpdateError};
use quick_xml::escape::unescape;
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::iter;
use std::ops::Range;

/// The namespace of the `xsi:type` and `xsi:nil` attributes.
const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

impl Document {
    /// Applies to the document the difference between the documents of the texts `base` and
    /// `new`.
    ///
    /// `base` is what the typed view of the document serializes to, and `new` what the value
    /// to write serializes to. The merge is made on a copy of the document. `reread` reads the
    /// copy as the type of the value and returns the text that value serializes to, and the
    /// copy replaces the document only when that text is `new`.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::Serialized`] when `base` or `new` is not a document that
    /// [`Document::parse`] accepts, and [`UpdateError::NotApplied`] when `reread` does not
    /// return `new`. The document is unchanged when an error is returned.
    pub(crate) fn update_with(
        &mut self,
        base: &str,
        new: &str,
        reread: impl FnOnce(&Document) -> Option<String>,
    ) -> Result<(), UpdateError> {
        let base = Document::parse(base).map_err(UpdateError::Serialized)?;
        let written = Document::parse(new).map_err(UpdateError::Serialized)?;
        let mut result = self.clone();
        Merge::new(&mut result, &base, &written).run();
        if reread(&result).as_deref() != Some(new) {
            return Err(UpdateError::NotApplied);
        }
        *self = result;
        Ok(())
    }
}

/// An element in each of the three documents, with the depth of its children: the root has
/// depth 0.
struct Triple {
    old: NodeId,
    base: NodeId,
    new: NodeId,
    depth: usize,
}

/// Where to insert items that replace nothing.
#[derive(Clone, Copy)]
enum Place {
    /// After this element of the parent, or after this inserted item.
    After(NodeId),
    /// Before this element of the parent.
    Before(NodeId),
    /// After the last child of the parent that is not whitespace.
    End,
}

/// The changes to the children of one parent of `old`, applied in one pass.
#[derive(Default)]
struct Edits {
    /// The child elements to remove, each with the whitespace before it.
    removed: HashSet<NodeId>,
    /// The child elements that are replaced, with their replacements.
    replaced: HashMap<NodeId, NodeId>,
    /// The items to insert before an element, with a copy of the whitespace before it.
    before: HashMap<NodeId, Vec<NodeId>>,
    /// The items to insert after an element or after an inserted item.
    after: HashMap<NodeId, Vec<NodeId>>,
    /// The items to insert after the last child that is not whitespace.
    end: Vec<NodeId>,
    /// The line ending of `old`, when it has one.
    newline: Option<&'static str>,
}

impl Edits {
    fn is_empty(&self) -> bool {
        self.removed.is_empty()
            && self.replaced.is_empty()
            && self.before.is_empty()
            && self.after.is_empty()
            && self.end.is_empty()
    }

    fn place(&mut self, place: Place, items: &[NodeId]) {
        if items.is_empty() {
            return;
        }
        let list = match place {
            Place::After(anchor) => self.after.entry(anchor).or_default(),
            Place::Before(anchor) => self.before.entry(anchor).or_default(),
            Place::End => &mut self.end,
        };
        list.extend_from_slice(items);
    }
}

/// The merge of the children of one parent of `old`.
struct Plan {
    parent: NodeId,
    /// The depth of the children of the parent: the root has depth 0.
    depth: usize,
    edits: Edits,
    /// The items of each name that `old` has now, in document order, kept up to date.
    current: HashMap<String, Vec<NodeId>>,
    /// The first child element of the parent in `old`.
    first: Option<NodeId>,
}

impl Plan {
    /// The place for the first item of a name that `old` has no item of: after the last item
    /// of the nearest preceding name that `old` has, and before the first child element when
    /// it has none.
    fn insertion_point(&self, preceding: &[String]) -> Place {
        for name in preceding.iter().rev() {
            if let Some(&last) = self.current.get(name).and_then(|items| items.last()) {
                return Place::After(last);
            }
        }
        match self.first {
            Some(first) => Place::Before(first),
            None => Place::End,
        }
    }
}

/// A document with the structural hash of each of its elements.
struct Side<'a> {
    doc: &'a Document,
    hashes: Vec<u64>,
}

impl<'a> Side<'a> {
    fn new(doc: &'a Document) -> Self {
        Self {
            hashes: structural_hashes(doc),
            doc,
        }
    }

    fn hash(&self, id: NodeId) -> u64 {
        self.hashes.get(id.0).copied().unwrap_or_default()
    }
}

/// What copying a subtree of `new` into `old` records and applies.
struct Imports<'m> {
    /// The namespace prefixes of the attributes copied.
    prefixes: &'m mut BTreeSet<String>,
    /// The prefixes that `new` binds to the XML Schema instance namespace.
    xsi: &'m BTreeSet<String>,
    /// The prefix that `old` gives the names of the metadata namespace.
    name_prefix: Option<&'m str>,
}

/// The state of one merge.
struct Merge<'a> {
    old: &'a mut Document,
    base: Side<'a>,
    new: Side<'a>,
    /// The namespace prefixes of the attributes written into `old`.
    prefixes: BTreeSet<String>,
    /// The prefixes that the root of `new` binds to the XML Schema instance namespace.
    xsi: BTreeSet<String>,
    /// The prefix of the root element of `old`, which names of the metadata namespace take.
    name_prefix: Option<String>,
    /// The line ending of `old` before the merge, when it has one.
    newline: Option<&'static str>,
}

/// The items of one name in the child elements of a triple.
struct Group<'a> {
    name: &'a str,
    /// The names before this one in the order of `new`.
    preceding: &'a [String],
    base: &'a [NodeId],
    new: &'a [NodeId],
}

/// A run of items of one name between two matches: positions in `base` and in `new`.
struct Run {
    base: Range<usize>,
    new: Range<usize>,
}

impl<'a> Merge<'a> {
    fn new(old: &'a mut Document, base: &'a Document, new: &'a Document) -> Self {
        let xsi = new
            .attributes(new.root)
            .into_iter()
            .filter_map(|(key, raw)| {
                let prefix = key.strip_prefix("xmlns:")?;
                (decode(raw) == XSI_NAMESPACE).then(|| prefix.to_owned())
            })
            .collect();
        let name_prefix = old
            .root_name()
            .split_once(':')
            .map(|(prefix, _)| prefix.to_owned());
        let newline = old.line_ending();
        Self {
            old,
            base: Side::new(base),
            new: Side::new(new),
            prefixes: BTreeSet::new(),
            xsi,
            name_prefix,
            newline,
        }
    }

    fn run(mut self) {
        let root = Triple {
            old: self.old.root,
            base: self.base.doc.root,
            new: self.new.doc.root,
            depth: 0,
        };
        let mut pending = vec![root];
        while let Some(triple) = pending.pop() {
            self.merge_children(triple, &mut pending);
        }
        self.declare_prefixes();
        self.old.compact();
    }

    /// Splits the merge into the document that is written and what writing copies.
    fn parts(&mut self) -> (&mut Document, Imports<'_>) {
        (
            &mut *self.old,
            Imports {
                prefixes: &mut self.prefixes,
                xsi: &self.xsi,
                name_prefix: self.name_prefix.as_deref(),
            },
        )
    }

    /// Copies the subtree at `id` of `new` into `old`, without a parent.
    fn import(&mut self, id: NodeId) -> NodeId {
        let from = self.new.doc;
        let (old, mut imports) = self.parts();
        old.import(from, id, &mut imports)
    }

    /// Merges the child elements of one triple, group by group, applies the changes to the
    /// children of the parent in one pass, and pushes the triples of the children that are to
    /// be merged in turn.
    fn merge_children(&mut self, triple: Triple, pending: &mut Vec<Triple>) {
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let base_groups = Groups::of(base_doc, triple.base);
        let new_groups = Groups::of(new_doc, triple.new);
        let old_groups = Groups::of(self.old, triple.old);
        let mut plan = Plan {
            parent: triple.old,
            depth: triple.depth,
            edits: Edits {
                newline: self.newline,
                ..Edits::default()
            },
            current: old_groups.items,
            first: self.old.child_elements(triple.old).next(),
        };
        for (index, name) in new_groups.order.iter().enumerate() {
            let preceding = new_groups.order.get(..index).unwrap_or_default();
            let group = Group {
                name,
                preceding,
                base: base_groups.items_of(name),
                new: new_groups.items_of(name),
            };
            self.merge_group(&mut plan, group, pending);
        }
        for name in &base_groups.order {
            if !new_groups.items.contains_key(name) {
                let group = Group {
                    name,
                    preceding: &[],
                    base: base_groups.items_of(name),
                    new: &[],
                };
                self.merge_group(&mut plan, group, pending);
            }
        }
        let Plan {
            parent,
            depth,
            edits,
            ..
        } = plan;
        self.old.apply_edits(parent, depth, edits);
    }

    /// Merges the items of one name.
    fn merge_group(&mut self, plan: &mut Plan, group: Group<'_>, pending: &mut Vec<Triple>) {
        let Group {
            name,
            preceding,
            base,
            new,
        } = group;
        if self.all_same(base, new) {
            return;
        }
        let old = plan.current.get(name).cloned().unwrap_or_default();
        let result = if old.len() == base.len() {
            self.align_group(plan, (old.as_slice(), base, new), preceding, pending)
        } else {
            self.replace_group(plan, &old, new, preceding)
        };
        plan.current.insert(name.to_owned(), result);
    }

    /// Removes all of `old` and inserts the items `new` where the first of them stood, or at
    /// the insertion point when there is none. Returns the items that stand for `new`.
    fn replace_group(
        &mut self,
        plan: &mut Plan,
        old: &[NodeId],
        new: &[NodeId],
        preceding: &[String],
    ) -> Vec<NodeId> {
        let inserted: Vec<NodeId> = new.iter().map(|&item| self.import(item)).collect();
        let place = match old.first() {
            Some(&first) => Place::Before(first),
            None => plan.insertion_point(preceding),
        };
        plan.edits.removed.extend(old.iter().copied());
        plan.edits.place(place, &inserted);
        inserted
    }

    /// Merges the items of one name when `old` has as many as `base`: matched items keep their
    /// nodes, and the runs between matches are merged, removed or inserted. Returns the items
    /// that stand for `new`.
    fn align_group(
        &mut self,
        plan: &mut Plan,
        (old, base, new): (&[NodeId], &[NodeId], &[NodeId]),
        preceding: &[String],
        pending: &mut Vec<Triple>,
    ) -> Vec<NodeId> {
        let matches = self.align(base, new);
        let end = (base.len(), new.len());
        let mut result = Vec::with_capacity(new.len());
        let (mut base_at, mut new_at) = (0, 0);
        for &(base_match, new_match) in matches.iter().chain(iter::once(&end)) {
            let run = Run {
                base: base_at..base_match,
                new: new_at..new_match,
            };
            self.merge_run(plan, (old, base, new), run, preceding, &mut result, pending);
            if let Some(&kept) = old.get(base_match) {
                result.push(kept);
            }
            base_at = base_match + 1;
            new_at = new_match + 1;
        }
        result
    }

    /// The pairs of positions of the items of `base` and `new` that are equal and keep their
    /// order: the common prefix, the items between matched in order by hash, and the common
    /// suffix.
    fn align(&self, base: &[NodeId], new: &[NodeId]) -> Vec<(usize, usize)> {
        let limit = base.len().min(new.len());
        let prefix = base
            .iter()
            .zip(new)
            .take_while(|&(&b, &w)| self.same(b, w))
            .count();
        let suffix = base
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(limit - prefix)
            .take_while(|&(&b, &w)| self.same(b, w))
            .count();
        let base_middle = prefix..base.len().saturating_sub(suffix);
        let new_middle = prefix..new.len().saturating_sub(suffix);

        let mut matches: Vec<(usize, usize)> = (0..prefix).map(|at| (at, at)).collect();
        let mut queues: HashMap<u64, VecDeque<usize>> = HashMap::new();
        for at in base_middle.clone() {
            if let Some(&item) = base.get(at) {
                queues
                    .entry(self.base.hash(item))
                    .or_default()
                    .push_back(at);
            }
        }
        let mut cursor = base_middle.start;
        for at in new_middle.clone() {
            let Some(&item) = new.get(at) else { continue };
            let Some(queue) = queues.get_mut(&self.new.hash(item)) else {
                continue;
            };
            while let Some(candidate) = queue.pop_front() {
                if candidate < cursor {
                    continue;
                }
                if base.get(candidate).is_some_and(|&b| self.same(b, item)) {
                    matches.push((candidate, at));
                    cursor = candidate + 1;
                    break;
                }
            }
        }
        matches.extend((0..suffix).map(|k| (base_middle.end + k, new_middle.end + k)));
        matches
    }

    /// Merges the unmatched items between two matches. Runs of the same length are paired in
    /// order and each pair is merged. Otherwise the `base` run is removed and the `new` run is
    /// inserted where the removed run stood, or after the previous item when nothing is
    /// removed.
    fn merge_run(
        &mut self,
        plan: &mut Plan,
        (old, base, new): (&[NodeId], &[NodeId], &[NodeId]),
        run: Run,
        preceding: &[String],
        result: &mut Vec<NodeId>,
        pending: &mut Vec<Triple>,
    ) {
        let old_run = old.get(run.base.clone()).unwrap_or_default();
        let base_run = base.get(run.base.clone()).unwrap_or_default();
        let new_run = new.get(run.new.clone()).unwrap_or_default();
        if base_run.len() == new_run.len() {
            for ((&o, &b), &w) in old_run.iter().zip(base_run).zip(new_run) {
                result.push(if self.same(b, w) {
                    o
                } else {
                    self.merge_item(plan, (o, b, w), pending)
                });
            }
            return;
        }
        let inserted: Vec<NodeId> = new_run.iter().map(|&item| self.import(item)).collect();
        let previous = run.base.start.checked_sub(1).and_then(|at| old.get(at));
        let place = match (old_run.first(), previous) {
            (Some(&first), _) => Place::Before(first),
            (None, Some(&previous)) => Place::After(previous),
            (None, None) => match old.first() {
                Some(&first) => Place::Before(first),
                None => plan.insertion_point(preceding),
            },
        };
        plan.edits.removed.extend(old_run.iter().copied());
        plan.edits.place(place, &inserted);
        result.extend(inserted);
    }

    /// Merges one item that differs between `base` and `new`, and returns the item of `old`
    /// that stands for it afterwards.
    fn merge_item(
        &mut self,
        plan: &mut Plan,
        (old, base, new): (NodeId, NodeId, NodeId),
        pending: &mut Vec<Triple>,
    ) -> NodeId {
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let old_leaf = self.old.is_leaf(old);
        let (base_leaf, new_leaf) = (base_doc.is_leaf(base), new_doc.is_leaf(new));
        if old_leaf && base_leaf && new_leaf {
            self.merge_attributes((old, base, new));
            if base_doc.leaf_text(base) != new_doc.leaf_text(new) {
                let (document, mut imports) = self.parts();
                document.set_content(old, (new_doc, new), &mut imports);
            }
            return old;
        }
        if old_leaf && !self.old.holds_comment(old) {
            let imported = self.import(new);
            plan.edits.replaced.insert(old, imported);
            return imported;
        }
        self.merge_attributes((old, base, new));
        self.merge_text((old, base, new));
        pending.push(Triple {
            old,
            base,
            new,
            depth: plan.depth + 1,
        });
        old
    }

    /// Applies the change of the text of an element that keeps the content of `old` it does
    /// not declare: the text of `old` changes when the text of `base` and `new` differ, or
    /// when the element is a leaf in one and not in the other.
    fn merge_text(&mut self, (old, base, new): (NodeId, NodeId, NodeId)) {
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let (base_leaf, new_leaf) = (base_doc.is_leaf(base), new_doc.is_leaf(new));
        let base_text = base_doc.leaf_text(base);
        let new_text = new_doc.leaf_text(new);
        let (remove, append) = match (base_leaf, new_leaf) {
            (true, true) => (base_text != new_text, base_text != new_text),
            (true, false) => (!base_text.is_empty(), false),
            (false, true) => (false, !new_text.is_empty()),
            (false, false) => (false, false),
        };
        if remove {
            self.old.remove_text(old);
        }
        if append {
            let (document, mut imports) = self.parts();
            document.append_content(old, (new_doc, new), &mut imports);
        }
    }

    /// Applies the attribute differences between `base` and `new` to `old`, one attribute at
    /// a time.
    fn merge_attributes(&mut self, (old, base, new): (NodeId, NodeId, NodeId)) {
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let base_attributes = base_doc.attributes(base);
        let new_attributes = new_doc.attributes(new);
        for &(key, raw) in &new_attributes {
            let unchanged = base_attributes
                .iter()
                .any(|&(k, r)| k == key && decode(r) == decode(raw));
            if !unchanged {
                track_prefix(&mut self.prefixes, &self.xsi, &new_attributes, (key, raw));
                self.old.set_attribute(old, key, raw);
            }
        }
        for &(key, _) in &base_attributes {
            if !new_attributes.iter().any(|&(k, _)| k == key) {
                self.old.remove_attribute(old, key);
            }
        }
    }

    /// Adds to the root of `old` the declaration of each namespace prefix that an attribute
    /// written by the merge uses, or that the value of an `xsi:type` attribute written by the
    /// merge uses, when the root of `new` declares it and the root of `old` does not. The
    /// declarations are added in the order of the root of `new`.
    fn declare_prefixes(&mut self) {
        let new_doc = self.new.doc;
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

    /// Whether two items are equal as trees: equal hashes, confirmed by a walk.
    fn same(&self, base: NodeId, new: NodeId) -> bool {
        self.base.hash(base) == self.new.hash(new)
            && trees_equal(self.base.doc, base, self.new.doc, new)
    }
}

/// The child elements of an element, grouped by local name.
struct Groups {
    /// The names in the order of their first item.
    order: Vec<String>,
    items: HashMap<String, Vec<NodeId>>,
}

impl Groups {
    fn of(doc: &Document, id: NodeId) -> Self {
        let mut groups = Self {
            order: Vec::new(),
            items: HashMap::new(),
        };
        for child in doc.child_elements(id) {
            let name = doc.local_name(child);
            match groups.items.get_mut(name) {
                Some(items) => items.push(child),
                None => {
                    groups.order.push(name.to_owned());
                    groups.items.insert(name.to_owned(), vec![child]);
                }
            }
        }
        groups
    }

    /// The items of `name`, none when there is no child element of that name.
    fn items_of(&self, name: &str) -> &[NodeId] {
        self.items.get(name).map_or(&[], Vec::as_slice)
    }
}

/// Computes the structural hash of every element of `doc`, children before parents. Two
/// elements that [`trees_equal`] hash alike.
///
/// The nodes of a parsed document are in document order, so the children of an element come
/// after it and one pass from the last node to the first sees every child before its parent.
fn structural_hashes(doc: &Document) -> Vec<u64> {
    let mut hashes = vec![0_u64; doc.nodes.len()];
    for index in (0..doc.nodes.len()).rev() {
        let id = NodeId(index);
        if !doc.is_element(id) {
            continue;
        }
        let mut hasher = DefaultHasher::new();
        doc.local_name(id).hash(&mut hasher);
        let attributes = doc
            .attributes(id)
            .into_iter()
            .map(|(key, raw)| {
                let mut attribute = DefaultHasher::new();
                key.hash(&mut attribute);
                decode(raw).hash(&mut attribute);
                attribute.finish()
            })
            .fold(0_u64, u64::wrapping_add);
        attributes.hash(&mut hasher);
        if doc.is_leaf(id) {
            0_u8.hash(&mut hasher);
            doc.leaf_text(id).hash(&mut hasher);
        } else {
            1_u8.hash(&mut hasher);
            for child in doc.child_elements(id) {
                hashes
                    .get(child.0)
                    .copied()
                    .unwrap_or_default()
                    .hash(&mut hasher);
            }
        }
        if let Some(slot) = hashes.get_mut(index) {
            *slot = hasher.finish();
        }
    }
    hashes
}

/// Whether the trees at `x` of `a` and at `y` of `b` are equal: the same element names, the
/// same attributes as pairs of a name and a decoded value in any order, and, for an element
/// with no child element, the same decoded text.
fn trees_equal(a: &Document, x: NodeId, b: &Document, y: NodeId) -> bool {
    let mut pending = vec![(x, y)];
    while let Some((x, y)) = pending.pop() {
        if a.local_name(x) != b.local_name(y) || !same_attributes(a, x, b, y) {
            return false;
        }
        let (mut xs, mut ys) = (a.child_elements(x), b.child_elements(y));
        let mut any = false;
        loop {
            match (xs.next(), ys.next()) {
                (Some(left), Some(right)) => {
                    any = true;
                    pending.push((left, right));
                }
                (None, None) => break,
                _ => return false,
            }
        }
        if !any && a.leaf_text(x) != b.leaf_text(y) {
            return false;
        }
    }
    true
}

/// Whether two elements have the same attributes, as pairs of a name and a decoded value in
/// any order.
fn same_attributes(a: &Document, x: NodeId, b: &Document, y: NodeId) -> bool {
    let (xs, ys) = (a.attributes(x), b.attributes(y));
    xs.len() == ys.len()
        && xs.iter().all(|&(key, raw)| {
            ys.iter()
                .any(|&(k, r)| k == key && decode(r) == decode(raw))
        })
}

/// Decodes the references of an attribute value or text as written; a reference that is not
/// one of the five predefined entities or a character reference is kept as written.
fn decode(raw: &str) -> Cow<'_, str> {
    unescape(raw).unwrap_or(Cow::Borrowed(raw))
}

/// Records the namespace prefix of the attribute `key`, if it has one that is not `xmlns` or
/// `xml`, and, for an attribute of the XML Schema instance namespace named `type`, the prefix
/// of the qualified name in its value `raw`.
///
/// `attributes` are the attributes of the element the attribute belongs to; `xsi` holds the
/// prefixes that the document binds to the XML Schema instance namespace, and the element may
/// bind more.
fn track_prefix(
    prefixes: &mut BTreeSet<String>,
    xsi: &BTreeSet<String>,
    attributes: &[(&str, &str)],
    (key, raw): (&str, &str),
) {
    let Some((prefix, local)) = key.split_once(':') else {
        return;
    };
    if prefix == "xmlns" || prefix == "xml" {
        return;
    }
    prefixes.insert(prefix.to_owned());
    if local != "type" {
        return;
    }
    let bound_here = attributes
        .iter()
        .any(|&(k, r)| k.strip_prefix("xmlns:") == Some(prefix) && decode(r) == XSI_NAMESPACE);
    if !(xsi.contains(prefix) || bound_here) {
        return;
    }
    if let Some((value_prefix, _)) = decode(raw).trim().split_once(':') {
        if !value_prefix.is_empty() {
            prefixes.insert(value_prefix.to_owned());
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
/// that the tag has keeps its quotes and its place, and a new one follows the last. The quote
/// character of the attribute is written as a reference when `raw` holds it.
fn with_attribute(open: &str, name_len: usize, key: &str, raw: &str) -> String {
    let spans = attribute_spans(open, name_len);
    match spans
        .iter()
        .find(|span| open.get(span.key.clone()) == Some(key))
    {
        Some(span) => {
            let quote = open
                .get(span.value.start.saturating_sub(1)..span.value.start)
                .unwrap_or("\"");
            let value = escape_quote(raw, quote);
            format!(
                "{}{value}{}",
                open.get(..span.value.start).unwrap_or_default(),
                open.get(span.value.end..).unwrap_or_default()
            )
        }
        None => {
            let at = spans.last().map_or(1 + name_len, |span| span.value.end + 1);
            let value = escape_quote(raw, "\"");
            format!(
                "{} {key}=\"{value}\"{}",
                open.get(..at).unwrap_or_default(),
                open.get(at..).unwrap_or_default()
            )
        }
    }
}

/// Returns `raw` with the quote character `quote` written as a reference.
fn escape_quote<'r>(raw: &'r str, quote: &str) -> Cow<'r, str> {
    let reference = if quote == "'" { "&apos;" } else { "&quot;" };
    if raw.contains(quote) {
        Cow::Owned(raw.replace(quote, reference))
    } else {
        Cow::Borrowed(raw)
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
    let start = open
        .get(..span.key.start)
        .unwrap_or_default()
        .trim_end_matches(|c: char| c.is_ascii_whitespace());
    format!(
        "{start}{}",
        open.get(span.value.end + 1..).unwrap_or_default()
    )
}

/// The indentation unit of an inserted item when the document gives none: four spaces, the
/// indentation Salesforce writes.
const FALLBACK_UNIT: &str = "    ";

/// The first line ending in `text`: `"\r\n"` when a carriage return precedes it.
fn line_ending(text: &str) -> Option<&'static str> {
    let at = text.find('\n')?;
    Some(if text.get(..at)?.ends_with('\r') {
        "\r\n"
    } else {
        "\n"
    })
}

/// The line ending and the indentation of a document, taken from the whitespace before an
/// item.
struct Layout {
    newline: &'static str,
    /// The indentation of the item the whitespace stands before.
    indent: String,
    /// The indentation of one level of depth.
    unit: String,
}

impl Layout {
    /// The layout of the whitespace `ws` that stands before an item at depth `level`, where
    /// the root has depth 0 and its children depth 1. `None` when `ws` has no line ending, or
    /// its indentation is not `level` times one unit of spaces and tabs.
    fn of(ws: &str, level: usize) -> Option<Self> {
        let at = ws.rfind('\n')?;
        let indent = ws.get(at + 1..)?;
        if level == 0
            || !indent.bytes().all(|b| matches!(b, b' ' | b'\t'))
            || indent.len() % level != 0
        {
            return None;
        }
        let unit = indent.get(..indent.len() / level)?;
        if unit.repeat(level) != indent {
            return None;
        }
        let newline = if ws.get(..at)?.ends_with('\r') {
            "\r\n"
        } else {
            "\n"
        };
        Some(Self {
            newline,
            indent: indent.to_owned(),
            unit: unit.to_owned(),
        })
    }

    /// The layout of an item at depth `depth + 1` (the root has depth 0) when the whitespace
    /// `ws` before its neighbour gives none: the line ending of `ws` or else of the document,
    /// and [`FALLBACK_UNIT`]. `None` when neither has a line ending.
    fn fallback(ws: Option<&str>, document: Option<&'static str>, depth: usize) -> Option<Self> {
        Some(Self {
            newline: ws.and_then(line_ending).or(document)?,
            indent: FALLBACK_UNIT.repeat(depth + 1),
            unit: FALLBACK_UNIT.to_owned(),
        })
    }

    /// The whitespace that starts the line of a parent whose children have this layout, which
    /// is one unit shallower than the item.
    fn parent_line(&self) -> String {
        let indent = self.indent.strip_suffix(self.unit.as_str());
        format!("{}{}", self.newline, indent.unwrap_or_default())
    }

    /// The whitespace that starts a line `levels` units deeper than the item.
    fn line(&self, levels: usize) -> String {
        format!(
            "{}{}{}",
            self.newline,
            self.indent,
            self.unit.repeat(levels)
        )
    }
}

impl Document {
    /// The first line ending that occurs anywhere in the document: in a run of text, a
    /// comment, a CDATA section, a processing instruction, the declaration or a tag.
    fn line_ending(&self) -> Option<&'static str> {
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
    fn holds_text(&self, children: &[NodeId]) -> bool {
        children
            .iter()
            .any(|&id| match self.nodes.get(id.0).map(|node| &node.kind) {
                Some(Kind::Text(raw)) => !is_whitespace(raw),
                Some(Kind::CData(_)) => true,
                _ => false,
            })
    }

    /// The child elements of an element, in document order.
    fn child_elements(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes[id.0]
            .children
            .iter()
            .copied()
            .filter(|&child| self.is_element(child))
    }

    fn is_element(&self, id: NodeId) -> bool {
        self.nodes
            .get(id.0)
            .is_some_and(|node| matches!(node.kind, Kind::Element { .. }))
    }

    /// The raw text of a node that is a run of whitespace.
    fn whitespace(&self, id: NodeId) -> Option<&str> {
        match &self.nodes.get(id.0)?.kind {
            Kind::Text(raw) if is_whitespace(raw) => Some(raw),
            _ => None,
        }
    }

    fn is_text(&self, id: NodeId) -> bool {
        self.nodes
            .get(id.0)
            .is_some_and(|node| matches!(node.kind, Kind::Text(_)))
    }

    /// Whether an element has no child element.
    fn is_leaf(&self, id: NodeId) -> bool {
        self.child_elements(id).next().is_none()
    }

    /// Whether an element has a child that is a comment.
    fn holds_comment(&self, id: NodeId) -> bool {
        self.nodes[id.0]
            .children
            .iter()
            .any(|&child| matches!(self.nodes[child.0].kind, Kind::Comment(_)))
    }

    /// The name of an element without its namespace prefix.
    fn local_name(&self, id: NodeId) -> &str {
        let name = self.nodes[id.0].name();
        name.split_once(':').map_or(name, |(_, local)| local)
    }

    /// The attributes of an element as written: each name with its value before decoding.
    fn attributes(&self, id: NodeId) -> Vec<(&str, &str)> {
        let Some(Kind::Element { open, name_len, .. }) = self.nodes.get(id.0).map(|n| &n.kind)
        else {
            return Vec::new();
        };
        attribute_spans(open, *name_len)
            .into_iter()
            .filter_map(|span| Some((open.get(span.key)?, open.get(span.value)?)))
            .collect()
    }

    /// The decoded text of an element: its runs of text and the contents of its CDATA
    /// sections, without its comments and instructions.
    fn leaf_text(&self, id: NodeId) -> Cow<'_, str> {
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

    /// Applies the collected changes to the children of `parent` in one pass over them.
    fn apply_edits(&mut self, parent: NodeId, depth: usize, mut edits: Edits) {
        if edits.is_empty() {
            return;
        }
        if !edits.end.is_empty() {
            self.expand_empty(parent);
        }
        let children = std::mem::take(&mut self.nodes[parent.0].children);
        let mut out: Vec<NodeId> = Vec::with_capacity(children.len());
        let mut rest = children.into_iter().peekable();
        while let Some(child) = rest.next() {
            let unit = if self.whitespace(child).is_some()
                && rest.peek().is_some_and(|&next| self.is_element(next))
            {
                rest.next().map(|element| (Some(child), element))
            } else if self.is_element(child) {
                Some((None, child))
            } else {
                None
            };
            match unit {
                Some((whitespace, element)) => {
                    self.apply_unit(&mut out, whitespace, element, depth, &mut edits);
                }
                None => self.push_child(&mut out, child),
            }
        }
        self.apply_end(&mut out, depth, &mut edits);
        self.nodes[parent.0].children = out;
    }

    /// Writes one child element and the whitespace before it, with the changes that name it.
    fn apply_unit(
        &mut self,
        out: &mut Vec<NodeId>,
        whitespace: Option<NodeId>,
        element: NodeId,
        depth: usize,
        edits: &mut Edits,
    ) {
        let before = edits.before.remove(&element);
        let replacement = edits.replaced.remove(&element);
        let kept = replacement.unwrap_or(element);
        let mut after = edits.after.remove(&element).unwrap_or_default();
        if kept != element {
            after.extend(edits.after.remove(&kept).unwrap_or_default());
        }
        let ws: Option<String> = if before.is_some() || replacement.is_some() || !after.is_empty() {
            whitespace
                .and_then(|id| self.whitespace(id))
                .map(str::to_owned)
        } else {
            None
        };
        if let Some(items) = before {
            self.emit_items(out, ws.as_deref(), items, depth, true, edits);
        }
        if !edits.removed.contains(&element) {
            if let Some(whitespace) = whitespace {
                self.push_child(out, whitespace);
            }
            if replacement.is_some() {
                let layout = ws
                    .as_deref()
                    .and_then(|ws| Layout::of(ws, depth + 1))
                    .or_else(|| Layout::fallback(ws.as_deref(), edits.newline, depth));
                if let Some(layout) = layout {
                    self.relayout(kept, &layout);
                }
            }
            out.push(kept);
        }
        self.emit_items(out, ws.as_deref(), after, depth, true, edits);
    }

    /// Writes the items that stand after the last child that is not whitespace, before the
    /// whitespace that ends the parent.
    fn apply_end(&mut self, out: &mut Vec<NodeId>, depth: usize, edits: &mut Edits) {
        if edits.end.is_empty() {
            return;
        }
        let closing = match out.last() {
            Some(&last) if self.whitespace(last).is_some() => out.pop(),
            _ => None,
        };
        let ws: Option<String> = out
            .len()
            .checked_sub(2)
            .and_then(|at| out.get(at))
            .and_then(|&id| self.whitespace(id))
            .map(str::to_owned);
        let items = std::mem::take(&mut edits.end);
        let allow_fallback = !self.holds_text(out) && (ws.is_some() || out.is_empty());
        let fallback = self.emit_items(out, ws.as_deref(), items, depth, allow_fallback, edits);
        match fallback {
            Some(layout) => {
                let line = self.push_node(Kind::Text(layout.parent_line()));
                self.push_child(out, line);
            }
            None => out.extend(closing),
        }
    }

    /// Writes each of `items` after a copy of `ws`, laid out in the style of `ws`, followed by
    /// the items that are to stand after it.
    ///
    /// When `ws` gives no layout and `fallback` allows it, each item is written on a line of
    /// its own in the layout of [`Layout::fallback`] instead, and that layout is returned.
    fn emit_items(
        &mut self,
        out: &mut Vec<NodeId>,
        ws: Option<&str>,
        items: Vec<NodeId>,
        depth: usize,
        fallback: bool,
        edits: &mut Edits,
    ) -> Option<Layout> {
        let layout = ws.and_then(|ws| Layout::of(ws, depth + 1));
        let fallback = match layout {
            None if fallback => Layout::fallback(ws, edits.newline, depth),
            _ => None,
        };
        let mut stack: Vec<NodeId> = items.into_iter().rev().collect();
        while let Some(item) = stack.pop() {
            if let Some(fallback) = &fallback {
                let line = self.push_node(Kind::Text(fallback.line(0)));
                self.push_child(out, line);
            } else if let Some(ws) = ws {
                let copy = self.push_node(Kind::Text(ws.to_owned()));
                self.push_child(out, copy);
            }
            if let Some(layout) = layout.as_ref().or(fallback.as_ref()) {
                self.relayout(item, layout);
            }
            out.push(item);
            if let Some(chain) = edits.after.remove(&item) {
                stack.extend(chain.into_iter().rev());
            }
        }
        fallback
    }

    /// Appends `child` to `out`; a run of text that follows a run of text becomes part of it,
    /// so that no two runs of text stand side by side.
    fn push_child(&mut self, out: &mut Vec<NodeId>, child: NodeId) {
        let last = out.last().copied().filter(|&last| self.is_text(last));
        let (Some(last), true) = (last, self.is_text(child)) else {
            out.push(child);
            return;
        };
        let moved = match self.nodes.get_mut(child.0).map(|node| &mut node.kind) {
            Some(Kind::Text(raw)) => std::mem::take(raw),
            _ => String::new(),
        };
        if let Some(Kind::Text(raw)) = self.nodes.get_mut(last.0).map(|node| &mut node.kind) {
            raw.push_str(&moved);
        }
    }

    /// Puts the children of the imported subtree at `root` on lines of their own, in `layout`,
    /// at one unit of indentation per level below `root`. An element that holds text is left
    /// as it is.
    fn relayout(&mut self, root: NodeId, layout: &Layout) {
        let mut stack = vec![(root, 0_usize)];
        while let Some((id, level)) = stack.pop() {
            let Some(children) = self
                .nodes
                .get_mut(id.0)
                .map(|n| std::mem::take(&mut n.children))
            else {
                continue;
            };
            stack.extend(
                children
                    .iter()
                    .filter(|&&child| self.is_element(child))
                    .map(|&child| (child, level + 1)),
            );
            let has_element = children.iter().any(|&child| self.is_element(child));
            let has_text = children.iter().any(|&child| {
                self.nodes
                    .get(child.0)
                    .is_some_and(|node| matches!(node.kind, Kind::Text(_) | Kind::CData(_)))
            });
            if !has_element || has_text {
                self.nodes[id.0].children = children;
                continue;
            }
            let inner = layout.line(level + 1);
            let mut laid = Vec::with_capacity(2 * children.len() + 1);
            for child in children {
                laid.push(self.push_node(Kind::Text(inner.clone())));
                laid.push(child);
            }
            laid.push(self.push_node(Kind::Text(layout.line(level))));
            self.nodes[id.0].children = laid;
        }
    }

    /// Replaces the content of the element `id` by copies of the content of `source` in
    /// `from`.
    fn set_content(
        &mut self,
        id: NodeId,
        (from, source): (&Document, NodeId),
        imports: &mut Imports<'_>,
    ) {
        let content: Vec<NodeId> = from.nodes[source.0]
            .children
            .iter()
            .map(|&child| self.import(from, child, imports))
            .collect();
        let has_content = !content.is_empty();
        self.nodes[id.0].children = content;
        if has_content {
            self.expand_empty(id);
        }
    }

    /// Appends copies of the content of `source` in `from` to the children of the element
    /// `id`.
    fn append_content(
        &mut self,
        id: NodeId,
        (from, source): (&Document, NodeId),
        imports: &mut Imports<'_>,
    ) {
        let content: Vec<NodeId> = from.nodes[source.0]
            .children
            .iter()
            .map(|&child| self.import(from, child, imports))
            .collect();
        if content.is_empty() {
            return;
        }
        self.expand_empty(id);
        self.nodes[id.0].children.extend(content);
    }

    /// Removes the runs of text, other than whitespace, and the CDATA sections that are
    /// children of the element `id`.
    fn remove_text(&mut self, id: NodeId) {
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
    /// returns the copy of `id`. The namespace prefixes of the attributes copied are recorded
    /// in `imports`, and an element name without a prefix takes the prefix that `old` gives
    /// the names of the metadata namespace.
    fn import(&mut self, from: &Document, id: NodeId, imports: &mut Imports<'_>) -> NodeId {
        let root = NodeId(self.nodes.len());
        let mut pending = vec![(id, None::<NodeId>)];
        while let Some((source, parent)) = pending.pop() {
            let attributes = from.attributes(source);
            for &attribute in &attributes {
                track_prefix(imports.prefixes, imports.xsi, &attributes, attribute);
            }
            let Some(node) = from.nodes.get(source.0) else {
                continue;
            };
            let kind = match imports.name_prefix {
                Some(prefix) => with_name_prefix(&node.kind, prefix),
                None => node.kind.clone(),
            };
            let copy = self.push_node(kind);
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
    fn compact(&mut self) {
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
            let Some(Node { kind, children }) = old.get_mut(source.0).and_then(Option::take) else {
                continue;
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
        self.root = root.unwrap_or(NodeId(0));
    }
}

/// Returns `kind` with `prefix` in front of the name of an element whose name has no prefix.
fn with_name_prefix(kind: &Kind, prefix: &str) -> Kind {
    let Kind::Element {
        open,
        name_len,
        close,
    } = kind
    else {
        return kind.clone();
    };
    let name = open.get(1..1 + name_len).unwrap_or_default();
    if name.contains(':') {
        return kind.clone();
    }
    Kind::Element {
        open: format!("<{prefix}:{}", open.get(1..).unwrap_or_default()),
        name_len: name_len + prefix.len() + 1,
        close: close
            .as_deref()
            .map(|close| format!("</{prefix}:{}", close.get(2..).unwrap_or_default())),
    }
}
