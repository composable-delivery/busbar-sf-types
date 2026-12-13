//! What an update checks of its result: the content the merge accounts for, the limits of the
//! document, and the first element at which a read-back differs from the serialized value.

use super::align::same_attributes;
use crate::document::node::{Kind, NodeId};
use crate::document::{Document, DocumentError, Limits, UpdateError};

/// The error for a result that lost content, or whose tree is not a tree.
pub(super) fn not_applied() -> UpdateError {
    UpdateError::NotApplied { path: Vec::new() }
}

/// What a document holds of the kinds of content that a merge accounts for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tally {
    pub(super) comments: usize,
    pub(super) instructions: usize,
    pub(super) elements: usize,
    pub(super) attributes: usize,
}

impl Tally {
    /// The content of the subtree at `id`, `id` included.
    pub(super) fn of_subtree(doc: &Document, id: NodeId) -> Self {
        let mut tally = Self::default();
        let mut stack = vec![id];
        while let Some(id) = stack.pop() {
            let Some(node) = doc.nodes.get(id.0) else {
                continue;
            };
            match &node.kind {
                Kind::Element { .. } => {
                    tally.elements += 1;
                    tally.attributes += doc.attributes(id).len();
                    stack.extend(node.children.iter().copied());
                }
                Kind::Comment(_) => tally.comments += 1,
                Kind::ProcessingInstruction(_) => tally.instructions += 1,
                Kind::Text(_) | Kind::CData(_) | Kind::Declaration(_) => {}
            }
        }
        tally
    }

    pub(super) fn add(&mut self, other: Self) {
        self.comments += other.comments;
        self.instructions += other.instructions;
        self.elements += other.elements;
        self.attributes += other.attributes;
    }

    /// `self - dropped + added`, or `None` when `dropped` is more than `self` has.
    fn balance(self, dropped: Self, added: Self) -> Option<Self> {
        let count = |have: usize, drop: usize, add: usize| have.checked_sub(drop)?.checked_add(add);
        Some(Self {
            comments: count(self.comments, dropped.comments, added.comments)?,
            instructions: count(self.instructions, dropped.instructions, added.instructions)?,
            elements: count(self.elements, dropped.elements, added.elements)?,
            attributes: count(self.attributes, dropped.attributes, added.attributes)?,
        })
    }
}

/// The bytes of text that a merge has added to `old`, and the most it may add.
///
/// The limit is [`Limits::max_input_bytes`] of the document. The result is at least as long as
/// what the merge has added, so a merge that has added more is refused before the rest of the
/// result is built.
#[derive(Debug)]
pub(super) struct Budget {
    limit: usize,
    added: usize,
}

impl Budget {
    /// A budget of `limit` bytes with nothing added.
    pub(super) const fn within(limit: usize) -> Self {
        Self { limit, added: 0 }
    }

    /// Counts `bytes` of text as added.
    pub(super) fn spend(&mut self, bytes: usize) {
        self.added = self.added.saturating_add(bytes);
    }

    /// Whether more than the limit has been added.
    pub(super) const fn exhausted(&self) -> bool {
        self.added > self.limit
    }

    /// Returns whether `bytes` more can be added within the limit. When they cannot, the budget
    /// is exhausted, and nothing is counted as added beyond one byte over the limit.
    pub(super) fn reserve(&mut self, bytes: usize) -> bool {
        if self.added.saturating_add(bytes) <= self.limit {
            return true;
        }
        self.added = self.added.max(self.limit.saturating_add(1));
        false
    }

    /// The bytes counted as added.
    #[cfg(test)]
    pub(super) const fn added(&self) -> usize {
        self.added
    }
}

/// What a merge knowingly removed from `old`, what it knowingly added to it, and how much text
/// it has added.
#[derive(Debug)]
pub(super) struct Accounts {
    pub(super) dropped: Tally,
    pub(super) added: Tally,
    pub(super) budget: Budget,
}

impl Accounts {
    /// Accounts of a merge that may add `limit` bytes of text.
    pub(super) fn within(limit: usize) -> Self {
        Self {
            dropped: Tally::default(),
            added: Tally::default(),
            budget: Budget::within(limit),
        }
    }

    /// Checks that the content of the result is the content of `old`, less what the merge
    /// dropped and plus what it added: comments, processing instructions, elements and
    /// attributes. A merge that loses any of them without saying so fails here, whether or not
    /// the type declares it.
    pub(super) fn verify(&self, before: &Census, after: &Census) -> Result<(), UpdateError> {
        match before.content.balance(self.dropped, self.added) {
            Some(expected) if expected == after.content => Ok(()),
            _ => Err(not_applied()),
        }
    }
}

/// The counts of a document that its limits and the accounts of a merge are checked against,
/// made in one pass over the nodes that are reachable from the top of the document.
#[derive(Debug, Default)]
pub(super) struct Census {
    content: Tally,
    nodes: usize,
    /// The length of the text of the document.
    bytes: usize,
    /// The most elements open at once.
    depth: usize,
    /// The longest name of an element or an attribute.
    name_len: usize,
    /// The most attributes of one element.
    attributes: usize,
}

impl Census {
    pub(super) fn of(doc: &Document) -> Self {
        let mut census = Self::default();
        if doc.bom {
            census.bytes += '\u{feff}'.len_utf8();
        }
        let mut stack: Vec<(NodeId, usize)> = doc.top.iter().rev().map(|&id| (id, 1)).collect();
        while let Some((id, level)) = stack.pop() {
            let Some(node) = doc.nodes.get(id.0) else {
                continue;
            };
            census.nodes += 1;
            match &node.kind {
                Kind::Element { open, close, .. } => {
                    census.bytes += open.len() + close.as_ref().map_or(0, String::len);
                    census.depth = census.depth.max(level);
                    census.content.elements += 1;
                    census.name_len = census.name_len.max(node.name().len());
                    let attributes = doc.attributes(id);
                    census.content.attributes += attributes.len();
                    census.attributes = census.attributes.max(attributes.len());
                    for (key, _) in attributes {
                        census.name_len = census.name_len.max(key.len());
                    }
                    stack.extend(node.children.iter().rev().map(|&child| (child, level + 1)));
                }
                Kind::Comment(raw) => {
                    census.bytes += raw.len();
                    census.content.comments += 1;
                }
                Kind::ProcessingInstruction(raw) => {
                    census.bytes += raw.len();
                    census.content.instructions += 1;
                }
                Kind::Text(raw) | Kind::CData(raw) | Kind::Declaration(raw) => {
                    census.bytes += raw.len();
                }
            }
        }
        census
    }

    /// Checks the counts against `limits`, as [`Document::parse_within`] checks a text.
    pub(super) fn within(&self, limits: &Limits) -> Result<(), UpdateError> {
        let exceeded = if self.bytes > limits.max_input_bytes() {
            DocumentError::InputTooLarge {
                limit: limits.max_input_bytes(),
            }
        } else if self.nodes > limits.max_nodes() {
            DocumentError::TooManyNodes {
                limit: limits.max_nodes(),
            }
        } else if self.depth > limits.max_depth() {
            DocumentError::TooDeep {
                limit: limits.max_depth(),
            }
        } else if self.name_len > limits.max_name_len() {
            DocumentError::NameTooLong {
                limit: limits.max_name_len(),
            }
        } else if self.attributes > limits.max_attributes() {
            DocumentError::TooManyAttributes {
                limit: limits.max_attributes(),
            }
        } else {
            return Ok(());
        };
        Err(UpdateError::ExceedsLimits(exceeded))
    }
}

/// The local names of the elements from the root to the first element, in document order, at
/// which the tree of `new` and the tree of the text `read_back` differ, at most
/// [`UpdateError::PATH_LIMIT`] of them. Empty when `read_back` is not a document or the two
/// trees are equal.
pub(super) fn difference_path(
    new: &Document,
    read_back: Option<&str>,
    limits: &Limits,
) -> Vec<String> {
    let Some(back) = read_back.and_then(|text| Document::parse_within(text, limits).ok()) else {
        return Vec::new();
    };
    // Each visited element of `new` with the position of its parent in the same list.
    let mut visited: Vec<(&str, Option<usize>)> = Vec::new();
    let mut stack = vec![(new.root, back.root, None::<usize>)];
    while let Some((x, y, parent)) = stack.pop() {
        let at = visited.len();
        visited.push((new.local_name(x), parent));
        let xs: Vec<NodeId> = new.child_elements(x).collect();
        let ys: Vec<NodeId> = back.child_elements(y).collect();
        let differs = new.local_name(x) != back.local_name(y)
            || !same_attributes(new, x, &back, y)
            || xs.len() != ys.len()
            || (xs.is_empty() && new.leaf_text(x) != back.leaf_text(y));
        if differs {
            let mut path = Vec::new();
            let mut cursor = Some(at);
            while let Some(position) = cursor {
                let Some(&(name, up)) = visited.get(position) else {
                    break;
                };
                path.push(name.to_owned());
                cursor = up;
            }
            path.reverse();
            path.truncate(UpdateError::PATH_LIMIT);
            return path;
        }
        stack.extend(xs.into_iter().zip(ys).rev().map(|(a, b)| (a, b, Some(at))));
    }
    Vec::new()
}
