//! The comparison and alignment of the items of one name in `base` and `new`: structural
//! hashes, equality of trees, grouping of child elements, and the matching of equal items.

use super::namespaces::Scopes;
use super::tree::decode;
use super::Merge;
use crate::document::node::NodeId;
use crate::document::Document;
use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher};
use std::ops::Range;

/// A document with the structural hash and the parent of each of its elements.
pub(super) struct Side<'a> {
    pub(super) doc: &'a Document,
    hashes: Vec<u64>,
    /// The prefix declarations in scope at each element of the document.
    pub(super) scopes: Scopes,
}

impl<'a> Side<'a> {
    pub(super) fn new(doc: &'a Document, state: &impl BuildHasher) -> Self {
        Self {
            hashes: structural_hashes(doc, state),
            scopes: Scopes::of(doc),
            doc,
        }
    }

    fn hash(&self, id: NodeId) -> u64 {
        self.hashes.get(id.0).copied().unwrap_or_default()
    }
}

/// The items of one name in the child elements of a triple.
pub(super) struct Group<'a> {
    pub(super) name: &'a str,
    /// The names before this one in the order of `new`.
    pub(super) preceding: &'a [String],
    pub(super) base: &'a [NodeId],
    pub(super) new: &'a [NodeId],
}

/// A run of items of one name between two matches: positions in `base` and in `new`.
pub(super) struct Run {
    pub(super) base: Range<usize>,
    pub(super) new: Range<usize>,
}

/// The child elements of an element, grouped by local name.
pub(super) struct Groups {
    /// The names in the order of their first item.
    pub(super) order: Vec<String>,
    pub(super) items: HashMap<String, Vec<NodeId>>,
}

impl Groups {
    pub(super) fn of(doc: &Document, id: NodeId) -> Self {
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
    pub(super) fn items_of(&self, name: &str) -> &[NodeId] {
        self.items.get(name).map_or(&[], Vec::as_slice)
    }
}

impl Merge<'_> {
    /// The pairs of positions of the items of `base` and `new` that are equal and keep their
    /// order: the common prefix, the items between matched in order by hash, and the common
    /// suffix.
    pub(super) fn align(&self, base: &[NodeId], new: &[NodeId]) -> Vec<(usize, usize)> {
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
            while queue.front().is_some_and(|&candidate| candidate < cursor) {
                queue.pop_front();
            }
            // The first item of the bucket that is equal, which is found by a walk, so the
            // matches do not depend on the hash function. The items before it stand before
            // the new cursor and cannot match a later item.
            let equal = queue
                .iter()
                .position(|&candidate| base.get(candidate).is_some_and(|&b| self.same(b, item)));
            if let Some(skipped) = equal {
                queue.drain(..skipped);
                if let Some(candidate) = queue.pop_front() {
                    matches.push((candidate, at));
                    cursor = candidate + 1;
                }
            }
        }
        matches.extend((0..suffix).map(|k| (base_middle.end + k, new_middle.end + k)));
        matches
    }

    /// Whether the items of two lists are equal in pairs.
    pub(super) fn all_same(&self, base: &[NodeId], new: &[NodeId]) -> bool {
        base.len() == new.len() && base.iter().zip(new).all(|(&b, &w)| self.same(b, w))
    }

    /// Whether two items are equal as trees: equal hashes, confirmed by a walk.
    pub(super) fn same(&self, base: NodeId, new: NodeId) -> bool {
        self.base.hash(base) == self.new.hash(new)
            && trees_equal(self.base.doc, base, self.new.doc, new)
    }
}

/// Computes the structural hash of every element of `doc`, children before parents. Two
/// elements that [`trees_equal`] hash alike.
///
/// The nodes of a parsed document are in document order, so the children of an element come
/// after it and one pass from the last node to the first sees every child before its parent.
fn structural_hashes(doc: &Document, state: &impl BuildHasher) -> Vec<u64> {
    let mut hashes = vec![0_u64; doc.nodes.len()];
    for index in (0..doc.nodes.len()).rev() {
        let id = NodeId(index);
        if !doc.is_element(id) {
            continue;
        }
        let mut hasher = state.build_hasher();
        doc.local_name(id).hash(&mut hasher);
        let attributes = doc
            .attributes(id)
            .into_iter()
            .map(|(key, raw)| {
                let mut attribute = state.build_hasher();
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
pub(super) fn same_attributes(a: &Document, x: NodeId, b: &Document, y: NodeId) -> bool {
    let (xs, ys) = (a.attributes(x), b.attributes(y));
    xs.len() == ys.len()
        && xs.iter().all(|&(key, raw)| {
            ys.iter()
                .any(|&(k, r)| k == key && decode(r) == decode(raw))
        })
}
