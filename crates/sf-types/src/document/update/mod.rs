//! The three-way merge of trees that [`Document::update`] applies.
//!
//! Three documents take part. `old` is the document as it stands. `base` is the text that the
//! typed view of `old` serializes to, and `new` is the text that the changed value serializes
//! to. The difference between `base` and `new` is what the caller changed, and [`Merge`]
//! applies exactly that difference to a copy of `old`.
//!
//! One structural hash is computed for every element of `base` and `new` before the merge, so
//! two subtrees are compared by hash first and walked only when the hashes agree. The hashes
//! are made with a random state for each update, and the alignment confirms every match by a
//! walk, so the result does not depend on their values.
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
//!
//! The merge counts what it removes from `old` and what it adds to it, and the result is
//! checked against those counts and against the limits of the document before it replaces
//! the document.
//!
//! | Module | Holds |
//! |---|---|
//! | `align` | structural hashes, equality of trees, grouping and alignment of items |
//! | `attributes` | attributes of a start tag, and the merge of attributes |
//! | `edits` | the collected changes to the children of one parent, and their application |
//! | `layout` | line endings and indentation of inserted items |
//! | `namespaces` | prefixes of inserted names, the declarations in scope at each element, declarations on the root, `xsi` prefixes, and the checks of what lands in another namespace |
//! | `probe` | counts of lookups and scanned bytes that tests bound |
//! | `tree` | reading and changing the node list, copying subtrees, compaction |
//! | `verify` | the accounts of a merge, the budget of added text, the limits, and the path of a difference |

mod align;
mod attributes;
mod edits;
mod layout;
mod namespaces;
mod probe;
#[cfg(test)]
mod tests;
mod tree;
mod verify;

use super::node::NodeId;
use super::{Document, DocumentError, UpdateError};
use align::{Group, Groups, Run, Side};
use edits::{Edits, Place, Plan};
use namespaces::{declared_in, Declared, Landing, NamePrefix, Prefixes, Scopes};
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::iter;
use tree::Imports;
use verify::{difference_path, Accounts, Census};

impl Document {
    /// Applies to the document the difference between the documents of the texts `base` and
    /// `new`.
    ///
    /// `base` is what the typed view of the document serializes to, and `new` what the value
    /// to write serializes to. The merge is made on a copy of the document. `reread` reads a
    /// document as the type of the value and returns the text that value serializes to. The
    /// copy replaces the document only when `reread` of the copy is `new`, or, when the value
    /// does not read back as itself, `reread` of the document of `new`.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::Serialized`] when `base` or `new` is not a document that
    /// [`Document::parse_within`] accepts under the limits of the document,
    /// [`UpdateError::Namespace`] when a prefix the update writes is bound to another namespace in the
    /// document, [`UpdateError::ExceedsLimits`] when the result passes the limits of the
    /// document, and [`UpdateError::NotApplied`] when the result lost content it should
    /// have kept or `reread` does not return the text expected. The document is unchanged
    /// when an error is returned.
    pub(crate) fn update_texts(
        &mut self,
        base: &str,
        new: &str,
        reread: impl Fn(&Document) -> Option<String>,
    ) -> Result<(), UpdateError> {
        self.update_using(
            base,
            new,
            &reread,
            |written| reread(written),
            &RandomState::new(),
            |_| {},
        )
    }

    /// [`update_texts`](Self::update_texts) for a test that gives the text a read-back must
    /// have, which is `new`.
    #[cfg(test)]
    pub(crate) fn update_with(
        &mut self,
        base: &str,
        new: &str,
        reread: impl FnOnce(&Document) -> Option<String>,
    ) -> Result<(), UpdateError> {
        self.update_using(base, new, reread, |_| None, &RandomState::new(), |_| {})
    }

    /// The merge of [`update_texts`](Self::update_texts), with `canonical` giving the text
    /// that the document of `new` reads back as, the hashes of the alignment made by `state`,
    /// and `after_merge` run on the merged copy before it is checked.
    pub(crate) fn update_using<S: BuildHasher>(
        &mut self,
        base: &str,
        new: &str,
        reread: impl FnOnce(&Document) -> Option<String>,
        canonical: impl FnOnce(&Document) -> Option<String>,
        state: &S,
        after_merge: impl FnOnce(&mut Document),
    ) -> Result<(), UpdateError> {
        let base = Document::parse_within(base, &self.limits).map_err(UpdateError::Serialized)?;
        let written = Document::parse_within(new, &self.limits).map_err(UpdateError::Serialized)?;
        let before = Census::of(self);
        let mut result = self.clone();
        let mut merge = Merge::new(&mut result, &base, &written, state);
        merge.run()?;
        let accounts = merge.accounts;
        after_merge(&mut result);
        let after = Census::of(&result);
        accounts.verify(&before, &after)?;
        after.within(&self.limits)?;
        let read_back = reread(&result);
        if read_back.as_deref() != Some(new) {
            // A value that does not read back as itself, such as a text with a carriage
            // return, is written correctly when the result reads back as `new` reads.
            let expected = canonical(&written);
            if expected.is_none() || read_back != expected {
                let against = expected
                    .as_deref()
                    .and_then(|text| Document::parse_within(text, &self.limits).ok());
                return Err(UpdateError::NotApplied {
                    path: difference_path(
                        against.as_ref().unwrap_or(&written),
                        read_back.as_deref(),
                        &self.limits,
                    ),
                });
            }
        }
        *self = result;
        Ok(())
    }
}

/// An element in each of the three documents, with its own depth.
#[derive(Clone, Copy)]
struct Triple {
    old: NodeId,
    base: NodeId,
    new: NodeId,
    /// The depth of the element itself: the root has depth 0 and its children depth 1.
    depth: usize,
}

/// The state of one merge.
struct Merge<'a> {
    old: &'a mut Document,
    base: Side<'a>,
    new: Side<'a>,
    /// The prefix declarations in scope at the elements that `old` had before the merge.
    old_scopes: Scopes,
    /// The namespace prefixes that the merge needs declared on the root of `old`, and whether
    /// it needs a binding that `old` does not allow.
    prefixes: Prefixes,
    /// How the names of inserted elements are written.
    name_prefix: NamePrefix,
    /// What the merge removed from `old` and added to it.
    accounts: Accounts,
    /// The line ending of `old` before the merge, when it has one.
    newline: Option<&'static str>,
}

impl<'a> Merge<'a> {
    fn new(
        old: &'a mut Document,
        base: &'a Document,
        new: &'a Document,
        state: &impl BuildHasher,
    ) -> Self {
        let name_prefix = NamePrefix::of(old, new);
        let newline = old.line_ending();
        let old_scopes = Scopes::of(old);
        let accounts = Accounts::within(old.limits.max_input_bytes());
        Self {
            old,
            base: Side::new(base, state),
            new: Side::new(new, state),
            old_scopes,
            prefixes: Prefixes::default(),
            name_prefix,
            accounts,
            newline,
        }
    }

    /// Applies the difference between `base` and `new` to `old` and compacts `old`. What the
    /// merge removed and added is in [`accounts`](Self::accounts) afterwards, also when the
    /// merge is refused.
    fn run(&mut self) -> Result<(), UpdateError> {
        let root = Triple {
            old: self.old.root,
            base: self.base.doc.root,
            new: self.new.doc.root,
            depth: 0,
        };
        self.merge_attributes(root);
        let mut pending = vec![root];
        while let Some(triple) = pending.pop() {
            self.merge_children(triple, &mut pending);
            self.within_budget()?;
        }
        self.declare_prefixes();
        if self.prefixes.conflict {
            return Err(UpdateError::Namespace);
        }
        self.old.compact()
    }

    /// Checks that the text the merge has added to `old` is not more than the limits of the
    /// document allow the whole text. The result is at least that long, so a merge that has
    /// added more is stopped before the rest of the result is built.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateError::ExceedsLimits`] with [`DocumentError::InputTooLarge`].
    fn within_budget(&self) -> Result<(), UpdateError> {
        if self.accounts.budget.exhausted() {
            return Err(UpdateError::ExceedsLimits(DocumentError::InputTooLarge {
                limit: self.old.limits.max_input_bytes(),
            }));
        }
        Ok(())
    }

    /// Splits the merge into the document that is written and what writing copies, for copies
    /// that land in the element `at` of `old`. `kept` holds the declarations that stay on the
    /// element that replaces an element of `old`, when the copies are that element.
    fn parts<'k>(
        &'k mut self,
        at: NodeId,
        kept: Option<&'k Declared>,
    ) -> (&'k mut Document, Imports<'k>) {
        let old_root = self.old.root;
        (
            &mut *self.old,
            Imports {
                prefixes: &mut self.prefixes,
                name_prefix: &self.name_prefix,
                landing: Landing {
                    old: &self.old_scopes,
                    at,
                    old_root,
                    new: &self.new.scopes,
                    new_root: self.new.doc.root,
                    kept,
                },
                accounts: &mut self.accounts,
            },
        )
    }

    /// Copies each of the subtrees at `items` of `new` into `old`, without a parent, for
    /// places in the element `at` of `old`. The copying stops when the budget is spent.
    fn import_items(&mut self, at: NodeId, items: &[NodeId]) -> Vec<NodeId> {
        let from = self.new.doc;
        let (old, mut imports) = self.parts(at, None);
        old.import_all(from, items, &mut imports)
    }

    /// Copies the subtree at `id` of `new` into `old` as the element that replaces an element
    /// of `old` in the element `at`, which keeps the declarations `kept`.
    fn import_replacing(&mut self, at: NodeId, id: NodeId, kept: &Declared) -> NodeId {
        let from = self.new.doc;
        let (old, mut imports) = self.parts(at, Some(kept));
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
            edits: Edits::new(self.newline),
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
        self.old
            .apply_edits(parent, depth, edits, &mut self.accounts);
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
        let inserted = self.import_items(plan.parent, new);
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
                    let triple = Triple {
                        old: o,
                        base: b,
                        new: w,
                        depth: plan.depth + 1,
                    };
                    self.merge_item(plan, triple, pending)
                });
            }
            return;
        }
        let inserted = self.import_items(plan.parent, new_run);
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
    fn merge_item(&mut self, plan: &mut Plan, triple: Triple, pending: &mut Vec<Triple>) -> NodeId {
        let Triple { old, base, new, .. } = triple;
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let old_leaf = self.old.is_leaf(old);
        let (base_leaf, new_leaf) = (base_doc.is_leaf(base), new_doc.is_leaf(new));
        if old_leaf && base_leaf && new_leaf {
            self.merge_attributes(triple);
            if base_doc.leaf_text(base) != new_doc.leaf_text(new) {
                let (document, mut imports) = self.parts(old, None);
                document.set_content(old, (new_doc, new), &mut imports);
            }
            return old;
        }
        if old_leaf && !self.old.holds_comment_or_instruction(old) {
            let kept = self.kept_attributes(triple);
            let imported = self.import_replacing(plan.parent, new, &declared_in(&kept));
            self.keep_attributes(imported, kept);
            plan.edits.replaced.insert(old, imported);
            return imported;
        }
        self.merge_attributes(triple);
        self.merge_text(triple);
        pending.push(triple);
        old
    }

    /// Applies the change of the text of an element that keeps the content of `old` it does
    /// not declare: the text of `old` changes when the text of `base` and `new` differ, or
    /// when the element is a leaf in one and not in the other.
    fn merge_text(&mut self, Triple { old, base, new, .. }: Triple) {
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
            let (document, mut imports) = self.parts(old, None);
            document.append_content(old, (new_doc, new), &mut imports);
        }
    }
}
