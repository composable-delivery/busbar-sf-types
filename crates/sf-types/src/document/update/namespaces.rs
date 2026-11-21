//! The namespaces of an update: how the names of inserted elements are written, which prefix
//! declarations the root of `old` needs, and which prefixes are bound to the XML Schema
//! instance namespace.

use super::tree::decode;
use super::Merge;
use crate::document::node::{Kind, NodeId};
use crate::document::Document;
use std::collections::BTreeSet;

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

/// Records the namespace prefix of the attribute `key`, if it has one that is not `xmlns` or
/// `xml`.
pub(super) fn track_key_prefix(prefixes: &mut BTreeSet<String>, key: &str) {
    if let Some((prefix, _)) = key.split_once(':') {
        if prefix != "xmlns" && prefix != "xml" {
            prefixes.insert(prefix.to_owned());
        }
    }
}

/// Records the prefix of the qualified name in `raw`, the value of an `xsi:type` attribute.
pub(super) fn track_type_prefix(prefixes: &mut BTreeSet<String>, raw: &str) {
    if let Some((prefix, _)) = decode(raw).trim().split_once(':') {
        if !prefix.is_empty() {
            prefixes.insert(prefix.to_owned());
        }
    }
}

impl Document {
    /// Whether `prefix` is bound to the XML Schema instance namespace at the element `id`: its
    /// nearest declaration, on the element or an ancestor, is of that namespace.
    pub(super) fn binds_xsi(&self, parents: &[Option<NodeId>], id: NodeId, prefix: &str) -> bool {
        let wanted = format!("xmlns:{prefix}");
        let mut at = Some(id);
        while let Some(element) = at {
            if let Some((_, raw)) = self
                .attributes(element)
                .into_iter()
                .find(|&(key, _)| key == wanted)
            {
                return decode(raw) == XSI_NAMESPACE;
            }
            at = parents.get(element.0).copied().flatten();
        }
        false
    }

    /// The decoded values of the declarations of `prefix` on the element `id` and its
    /// ancestors, nearest first.
    pub(super) fn declarations(
        &self,
        parents: &[Option<NodeId>],
        id: NodeId,
        prefix: &str,
    ) -> Vec<String> {
        let wanted = format!("xmlns:{prefix}");
        let mut found = Vec::new();
        let mut at = Some(id);
        while let Some(element) = at {
            found.extend(
                self.attributes(element)
                    .into_iter()
                    .filter(|&(key, _)| key == wanted)
                    .map(|(_, raw)| decode(raw).into_owned()),
            );
            at = parents.get(element.0).copied().flatten();
        }
        found
    }

    /// A prefix that is bound to the XML Schema instance namespace at the element `id`.
    pub(super) fn xsi_prefix(&self, parents: &[Option<NodeId>], id: NodeId) -> Option<String> {
        let mut at = Some(id);
        while let Some(element) = at {
            let found = self.attributes(element).into_iter().find_map(|(key, raw)| {
                let prefix = key.strip_prefix("xmlns:")?;
                (decode(raw) == XSI_NAMESPACE && self.binds_xsi(parents, id, prefix))
                    .then(|| prefix.to_owned())
            });
            if found.is_some() {
                return found;
            }
            at = parents.get(element.0).copied().flatten();
        }
        None
    }
}

impl Merge<'_> {
    /// Adds to the root of `old` the declaration of each namespace prefix that an attribute
    /// written by the merge uses, or that the value of an `xsi:type` attribute written by the
    /// merge uses, when the root of `new` declares it and the root of `old` does not. The
    /// declarations are added in the order of the root of `new`. A prefix that the root of
    /// `old` binds to another namespace is a conflict.
    pub(super) fn declare_prefixes(&mut self) {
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
            let declared = self
                .old
                .attributes(root)
                .into_iter()
                .find(|&(k, _)| k == key)
                .map(|(_, existing)| decode(existing) == decode(raw));
            match declared {
                Some(true) => {}
                Some(false) => self.conflict = true,
                None => {
                    if self.old.set_attribute(root, key, raw) {
                        self.accounts.added.attributes += 1;
                    }
                }
            }
        }
    }
}
