//! The changes the merge collects for the children of one parent, and their application to the
//! list of children in one pass.

use super::layout::{last_line, Layout};
use super::verify::Tally;
use crate::document::node::{Kind, NodeId};
use crate::document::Document;
use std::collections::{HashMap, HashSet};

/// Where to insert items that replace nothing.
#[derive(Clone, Copy)]
pub(super) enum Place {
    /// After this element of the parent, or after this inserted item.
    After(NodeId),
    /// Before this element of the parent.
    Before(NodeId),
    /// After the last child of the parent that is not whitespace.
    End,
}

/// The changes to the children of one parent of `old`, applied in one pass.
#[derive(Default)]
pub(super) struct Edits {
    /// The child elements to remove, each with the whitespace before it.
    pub(super) removed: HashSet<NodeId>,
    /// The child elements that are replaced, with their replacements.
    pub(super) replaced: HashMap<NodeId, NodeId>,
    /// The items to insert before an element, with a copy of the whitespace before it.
    before: HashMap<NodeId, Vec<NodeId>>,
    /// The items to insert after an element or after an inserted item.
    after: HashMap<NodeId, Vec<NodeId>>,
    /// The items to insert after the last child that is not whitespace.
    end: Vec<NodeId>,
    /// The line ending of `old`, when it has one.
    pub(super) newline: Option<&'static str>,
}

impl Edits {
    /// No changes, for a document whose line ending is `newline`.
    pub(super) fn new(newline: Option<&'static str>) -> Self {
        Self {
            newline,
            ..Self::default()
        }
    }

    fn is_empty(&self) -> bool {
        self.removed.is_empty()
            && self.replaced.is_empty()
            && self.before.is_empty()
            && self.after.is_empty()
            && self.end.is_empty()
    }

    pub(super) fn place(&mut self, place: Place, items: &[NodeId]) {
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
pub(super) struct Plan {
    pub(super) parent: NodeId,
    /// The depth of the parent itself: the root has depth 0, and the children of the parent
    /// have this depth plus one.
    pub(super) depth: usize,
    pub(super) edits: Edits,
    /// The items of each name that `old` has now, in document order, kept up to date.
    pub(super) current: HashMap<String, Vec<NodeId>>,
    /// The first child element of the parent in `old`.
    pub(super) first: Option<NodeId>,
}

impl Plan {
    /// The place for the first item of a name that `old` has no item of: after the last item
    /// of the nearest preceding name that `old` has, and before the first child element when
    /// it has none.
    pub(super) fn insertion_point(&self, preceding: &[String]) -> Place {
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

impl Document {
    /// Applies the collected changes to the children of `parent` in one pass over them.
    ///
    /// The content of every element the edits remove or replace is added to `dropped`.
    pub(super) fn apply_edits(
        &mut self,
        parent: NodeId,
        depth: usize,
        mut edits: Edits,
        dropped: &mut Tally,
    ) {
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
                    let accounts = (&mut edits, &mut *dropped);
                    self.apply_unit(&mut out, whitespace, element, depth, accounts);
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
        (edits, dropped): (&mut Edits, &mut Tally),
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
                .map(|ws| last_line(ws).to_owned())
        } else {
            None
        };
        if let Some(items) = before {
            self.emit_items(out, ws.as_deref(), items, depth, true, edits);
        }
        if kept != element || edits.removed.contains(&element) {
            dropped.add(Tally::of_subtree(self, element));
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
            .map(|ws| last_line(ws).to_owned());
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
    /// When neither gives a layout, an item is written with no whitespace added, as the
    /// serializer writes it, and `ws` is not copied.
    ///
    /// The items stop being written when the merge has added more bytes than the limits of the
    /// document allow.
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
            if self.over_budget() {
                break;
            }
            if let Some(fallback) = &fallback {
                let line = self.push_node(Kind::Text(fallback.line(0)));
                self.push_child(out, line);
            } else if let (Some(ws), Some(_)) = (ws, &layout) {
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
            if self.over_budget() {
                return;
            }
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
}
