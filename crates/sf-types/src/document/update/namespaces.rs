//! The namespaces of an update: how the names of inserted elements are written, which prefix
//! declarations the root of `old` needs, and which prefixes are bound to the XML Schema
//! instance namespace.

use super::attributes::AttributeName;
use super::tree::decode;
use super::Merge;
use crate::document::node::{Kind, NodeId};
use crate::document::Document;
use std::collections::{BTreeSet, HashSet};
use std::iter;

/// The namespace of the `xsi:type` and `xsi:nil` attributes.
const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// How the names of the elements that a merge inserts into `old` are written.
pub(super) enum NamePrefix {
    /// Without a prefix: the default namespace of the root of `old` is the namespace of the
    /// serialized value.
    Unqualified,
    /// With this prefix.
    Prefixed(String),
}

impl NamePrefix {
    /// How the names of `new` are written in `old`, in the namespace that `old` uses for the
    /// elements of the type:
    ///
    /// - without a prefix when the root of `old` has the default namespace that the root of
    ///   `new` declares;
    /// - otherwise with the prefix that the root of `old` binds to that namespace, preferring
    ///   the prefix of the name of the root;
    /// - otherwise `old` does not use that namespace, and a name is written as the name of the
    ///   root of `old` is: with its prefix, or without one.
    pub(super) fn of(old: &Document, new: &Document) -> Self {
        let default = |doc: &Document| {
            doc.attributes(doc.root)
                .into_iter()
                .find(|&(key, _)| key == "xmlns")
                .map(|(_, raw)| decode(raw).into_owned())
        };
        let own = old.root_name().split_once(':').map(|(prefix, _)| prefix);
        let own_name = || own.map_or(Self::Unqualified, |p| Self::Prefixed(p.to_owned()));
        let Some(wanted) = default(new) else {
            return own_name();
        };
        if default(old).as_ref() == Some(&wanted) {
            return Self::Unqualified;
        }
        let bound: Vec<&str> = old
            .attributes(old.root)
            .into_iter()
            .filter(|&(_, raw)| decode(raw) == wanted)
            .filter_map(|(key, _)| key.strip_prefix("xmlns:"))
            .collect();
        match bound
            .iter()
            .find(|&&prefix| Some(prefix) == own)
            .or(bound.first())
        {
            Some(&prefix) => Self::Prefixed(prefix.to_owned()),
            None => own_name(),
        }
    }
}

/// Returns `kind` with the prefix in front of the name of an element whose name has no prefix,
/// as `prefix` says.
pub(super) fn with_name_prefix(kind: &Kind, prefix: &NamePrefix) -> Kind {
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
    let prefix = match prefix {
        NamePrefix::Unqualified => return kind.clone(),
        NamePrefix::Prefixed(prefix) => prefix.as_str(),
    };
    Kind::Element {
        open: format!("<{prefix}:{}", open.get(1..).unwrap_or_default()),
        name_len: name_len + prefix.len() + 1,
        close: close
            .as_deref()
            .map(|close| format!("</{prefix}:{}", close.get(2..).unwrap_or_default())),
    }
}

/// One start tag's namespace declarations and the declarations in scope outside it.
struct Entry {
    /// The entry of the nearest ancestor that declares a prefix.
    outer: Option<usize>,
    /// Each prefix the start tag declares, with its decoded namespace.
    declared: Vec<(String, String)>,
}

/// The prefix declarations in scope at each element of a document.
///
/// They are found in one walk over the document, so a lookup does not scan a start tag: it
/// follows the elements that declare a prefix, from the nearest outward.
pub(super) struct Scopes {
    /// The entry in scope at each node of the document when the walk was made, by node index.
    at: Vec<Option<usize>>,
    entries: Vec<Entry>,
}

impl Scopes {
    /// The declarations in scope at the elements of `doc`.
    pub(super) fn of(doc: &Document) -> Self {
        let mut scopes = Self {
            at: vec![None; doc.nodes.len()],
            entries: Vec::new(),
        };
        let mut pending: Vec<(NodeId, Option<usize>)> =
            doc.top.iter().rev().map(|&id| (id, None)).collect();
        while let Some((id, outer)) = pending.pop() {
            let Some(node) = doc.nodes.get(id.0) else {
                continue;
            };
            if !matches!(node.kind, Kind::Element { .. }) {
                continue;
            }
            let declared: Vec<(String, String)> = doc
                .attributes(id)
                .into_iter()
                .filter_map(|(key, raw)| {
                    let prefix = key.strip_prefix("xmlns:")?;
                    Some((prefix.to_owned(), decode(raw).into_owned()))
                })
                .collect();
            let here = if declared.is_empty() {
                outer
            } else {
                scopes.entries.push(Entry { outer, declared });
                Some(scopes.entries.len() - 1)
            };
            if let Some(slot) = scopes.at.get_mut(id.0) {
                *slot = here;
            }
            pending.extend(node.children.iter().rev().map(|&child| (child, here)));
        }
        scopes
    }

    /// The entries in scope at the element `id`, nearest first.
    fn chain(&self, id: NodeId) -> impl Iterator<Item = &Entry> + '_ {
        let mut next = self.at.get(id.0).copied().flatten();
        iter::from_fn(move || {
            let entry = self.entries.get(next?)?;
            next = entry.outer;
            Some(entry)
        })
    }

    /// The namespace that `prefix` is bound to at the element `id`: the value of its nearest
    /// declaration, on the element or an ancestor.
    pub(super) fn declaration(&self, id: NodeId, prefix: &str) -> Option<&str> {
        self.chain(id).find_map(|entry| {
            entry
                .declared
                .iter()
                .find(|(declared, _)| declared == prefix)
                .map(|(_, namespace)| namespace.as_str())
        })
    }

    /// Whether `prefix` is bound to the XML Schema instance namespace at the element `id`.
    pub(super) fn binds_xsi(&self, id: NodeId, prefix: &str) -> bool {
        self.declaration(id, prefix) == Some(XSI_NAMESPACE)
    }

    /// A prefix that is bound to the XML Schema instance namespace at the element `id`: the
    /// nearest declaration of such a prefix that no nearer declaration of the same prefix
    /// binds to another namespace.
    pub(super) fn xsi_prefix(&self, id: NodeId) -> Option<&str> {
        let mut shadowed: HashSet<&str> = HashSet::new();
        for entry in self.chain(id) {
            let found = entry
                .declared
                .iter()
                .find(|(prefix, namespace)| {
                    namespace == XSI_NAMESPACE && !shadowed.contains(prefix.as_str())
                })
                .map(|(prefix, _)| prefix.as_str());
            if found.is_some() {
                return found;
            }
            shadowed.extend(entry.declared.iter().map(|(prefix, _)| prefix.as_str()));
        }
        None
    }
}

/// The element of `old` that a prefix is written at, with the declarations in scope in `old`
/// and in the document `new` that the value serializes to.
#[derive(Clone, Copy)]
pub(super) struct Landing<'a> {
    pub(super) old: &'a Scopes,
    /// The element of `old` that is the parent of what is written, or that is written on.
    pub(super) at: NodeId,
    pub(super) new: &'a Scopes,
    pub(super) new_root: NodeId,
}

/// The prefixes that the merge needs declared on the root of `old`, and whether it needs a
/// binding that `old` does not allow.
#[derive(Default)]
pub(super) struct Prefixes {
    /// The prefixes that nothing declares where they are written.
    pub(super) needed: BTreeSet<String>,
    /// Set when a prefix that is written is bound to another namespace where it is written.
    pub(super) conflict: bool,
}

impl Prefixes {
    /// Checks the prefix `prefix`, which the update writes at `landing`, against the namespace
    /// that the root of `new` binds it to. A declaration in scope that binds another namespace
    /// is a conflict, one that binds the same namespace needs nothing, and when none is in
    /// scope the prefix is to be declared on the root, if the root of `new` declares it.
    fn check(&mut self, landing: &Landing<'_>, prefix: &str) {
        let nearest = landing.old.declaration(landing.at, prefix);
        let wanted = landing.new.declaration(landing.new_root, prefix);
        match (nearest, wanted) {
            (Some(nearest), Some(wanted)) if nearest != wanted => self.conflict = true,
            (Some(_), _) => {}
            (None, _) => {
                self.needed.insert(prefix.to_owned());
            }
        }
    }

    /// Checks the namespace prefix of the attribute `key`, if it has one that is not `xmlns`
    /// or `xml`.
    fn check_key(&mut self, landing: &Landing<'_>, key: &str) {
        if let Some((prefix, _)) = key.split_once(':') {
            if prefix != "xmlns" && prefix != "xml" {
                self.check(landing, prefix);
            }
        }
    }

    /// Checks the prefix of the qualified name in `raw`, the value of an `xsi:type` attribute.
    fn check_type_value(&mut self, landing: &Landing<'_>, raw: &str) {
        if let Some((prefix, _)) = decode(raw).trim().split_once(':') {
            if !prefix.is_empty() {
                self.check(landing, prefix);
            }
        }
    }

    /// Returns the key under which the attribute `name`, which `new` writes as `key` with the
    /// value `raw`, is written at `landing`, and checks the prefixes the attribute needs.
    ///
    /// An attribute of the XML Schema instance namespace keeps the key `existing` that `old`
    /// has for it, and otherwise takes the prefix that `old` binds to that namespace at the
    /// element, and the key of `new` when it binds none. Any other attribute keeps its key.
    /// The prefix of a key of `new`, and the prefix in the value of an `xsi:type` attribute,
    /// resolve where they are written.
    pub(super) fn attribute_key(
        &mut self,
        landing: &Landing<'_>,
        name: &AttributeName,
        (key, raw): (&str, &str),
        existing: Option<String>,
    ) -> String {
        let target = match name {
            AttributeName::Xsi(local) => match existing {
                Some(existing) => existing,
                None => match landing.old.xsi_prefix(landing.at) {
                    Some(prefix) => format!("{prefix}:{local}"),
                    None => {
                        self.check_key(landing, key);
                        key.to_owned()
                    }
                },
            },
            AttributeName::Plain(_) => {
                self.check_key(landing, key);
                key.to_owned()
            }
        };
        if matches!(name, AttributeName::Xsi(local) if local == "type") {
            self.check_type_value(landing, raw);
        }
        target
    }
}

impl Merge<'_> {
    /// Adds to the root of `old` the declaration of each namespace prefix that an attribute
    /// written by the merge uses, or that the value of an `xsi:type` attribute written by the
    /// merge uses, when nothing declares it where it is written and the root of `new` declares
    /// it. The declarations are added in the order of the root of `new`.
    pub(super) fn declare_prefixes(&mut self) {
        let new_doc = self.new.doc;
        let root = self.old.root;
        let needed = std::mem::take(&mut self.prefixes.needed);
        for &(key, raw) in &new_doc.attributes(new_doc.root) {
            let Some(prefix) = key.strip_prefix("xmlns:") else {
                continue;
            };
            if needed.contains(prefix)
                && self.old_scopes.declaration(root, prefix).is_none()
                && self.old.set_attribute(root, key, raw)
            {
                self.accounts.added.attributes += 1;
            }
        }
    }
}
