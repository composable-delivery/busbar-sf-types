//! The attributes of an element: finding them in a start tag, writing and removing one, and
//! merging the attributes of `base` and `new` into `old`.

use super::namespaces::{Landing, Scopes};
use super::probe::{self, Probe};
use super::tree::decode;
use super::{Merge, Triple};
use crate::document::node::{Kind, NodeId};
use crate::document::Document;
use std::borrow::Cow;
use std::ops::Range;

/// The identity of an attribute: its key, except that an attribute of the XML Schema instance
/// namespace is known by its local name, whatever prefix the document binds to the namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AttributeName {
    /// An attribute of the XML Schema instance namespace, with its local name.
    Xsi(String),
    /// Any other attribute, with its key as written.
    Plain(String),
}

/// Whether the attribute `key` declares a namespace.
fn is_declaration(key: &str) -> bool {
    key == "xmlns" || key.starts_with("xmlns:")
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
    probe::count(Probe::TagByte, open.len());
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

/// Returns `open` with the key `key` of an attribute written as `renamed`, and its value as it
/// is.
fn with_key(open: &str, name_len: usize, key: &str, renamed: &str) -> String {
    let spans = attribute_spans(open, name_len);
    match spans
        .iter()
        .find(|span| open.get(span.key.clone()) == Some(key))
    {
        Some(span) => format!(
            "{}{renamed}{}",
            open.get(..span.key.start).unwrap_or_default(),
            open.get(span.key.end..).unwrap_or_default()
        ),
        None => open.to_owned(),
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

impl Document {
    /// The attributes of an element as written: each name with its value before decoding.
    pub(super) fn attributes(&self, id: NodeId) -> Vec<(&str, &str)> {
        let Some(Kind::Element { open, name_len, .. }) = self.nodes.get(id.0).map(|n| &n.kind)
        else {
            return Vec::new();
        };
        attribute_spans(open, *name_len)
            .into_iter()
            .filter_map(|span| Some((open.get(span.key)?, open.get(span.value)?)))
            .collect()
    }

    /// The attributes of an element as written, each with its [`AttributeName`], key and raw
    /// value. `scopes` are the declarations in scope in this document.
    pub(super) fn named_attributes(
        &self,
        scopes: &Scopes,
        id: NodeId,
    ) -> Vec<(AttributeName, String, String)> {
        self.attributes(id)
            .into_iter()
            .map(|(key, raw)| {
                let name = match key.split_once(':') {
                    Some((prefix, local))
                        if !matches!(prefix, "xmlns" | "xml") && scopes.binds_xsi(id, prefix) =>
                    {
                        AttributeName::Xsi(local.to_owned())
                    }
                    _ => AttributeName::Plain(key.to_owned()),
                };
                (name, key.to_owned(), raw.to_owned())
            })
            .collect()
    }

    /// Sets the attribute `key` of an element to `raw`, a value as written. Returns whether
    /// the element had no such attribute before.
    pub(super) fn set_attribute(&mut self, id: NodeId, key: &str, raw: &str) -> bool {
        let Some(Kind::Element { open, name_len, .. }) =
            self.nodes.get_mut(id.0).map(|node| &mut node.kind)
        else {
            return false;
        };
        let had = attribute_spans(open, *name_len)
            .iter()
            .any(|span| open.get(span.key.clone()) == Some(key));
        *open = with_attribute(open, *name_len, key, raw);
        !had
    }

    /// Writes the key `key` of an attribute of an element as `renamed`.
    pub(super) fn rename_attribute(&mut self, id: NodeId, key: &str, renamed: &str) {
        if let Some(Kind::Element { open, name_len, .. }) =
            self.nodes.get_mut(id.0).map(|node| &mut node.kind)
        {
            *open = with_key(open, *name_len, key, renamed);
        }
    }

    /// Removes the attribute `key` of an element. Returns whether the element had it.
    pub(super) fn remove_attribute(&mut self, id: NodeId, key: &str) -> bool {
        let Some(Kind::Element { open, name_len, .. }) =
            self.nodes.get_mut(id.0).map(|node| &mut node.kind)
        else {
            return false;
        };
        let without = without_attribute(open, *name_len, key);
        let had = without != *open;
        *open = without;
        had
    }
}

impl Merge<'_> {
    /// Applies the attribute differences between `base` and `new` to `old`, one attribute at
    /// a time. An attribute of `old` that `base` does not have is not touched. Attributes
    /// are matched by name, except that those of the XML Schema instance namespace are matched
    /// by their local name whatever prefix each document binds to it. The namespace
    /// declarations of the root are left to [`declare_prefixes`](Self::declare_prefixes).
    pub(super) fn merge_attributes(&mut self, triple: Triple) {
        let (base_doc, new_doc) = (self.base.doc, self.new.doc);
        let base_attributes = base_doc.named_attributes(&self.base.scopes, triple.base);
        let new_attributes = new_doc.named_attributes(&self.new.scopes, triple.new);
        let skipped = |key: &str| triple.depth == 0 && is_declaration(key);
        for (name, key, raw) in &new_attributes {
            let unchanged = base_attributes
                .iter()
                .any(|(n, _, r)| n == name && decode(r) == decode(raw));
            if !unchanged && !skipped(key) {
                self.write_attribute(triple.old, name, (key, raw));
            }
        }
        for (name, key, _) in &base_attributes {
            if new_attributes.iter().any(|(n, ..)| n == name) || skipped(key) {
                continue;
            }
            let found = self.old_attribute(triple.old, name);
            if let Some(old_key) = found {
                if self.old.remove_attribute(triple.old, &old_key) {
                    self.accounts.dropped.attributes += 1;
                }
            }
        }
    }

    /// The key under which `old` has the attribute `name` at the element `id`.
    fn old_attribute(&self, id: NodeId, name: &AttributeName) -> Option<String> {
        self.old
            .named_attributes(&self.old_scopes, id)
            .into_iter()
            .find(|(n, ..)| n == name)
            .map(|(_, key, _)| key)
    }

    /// Sets the attribute `name` of the element `id` of `old` to the value `raw` as written
    /// in `new`, where `new` writes it with the key `key`. An attribute that `old` has keeps
    /// its key. A new attribute of the XML Schema instance namespace takes the prefix `old`
    /// binds to it at the element, and the key of `new` when `old` binds none, in which case
    /// the declaration of the prefix is added to the root. A prefix that the attribute writes
    /// and that `old` binds to another namespace at the element is a conflict.
    fn write_attribute(&mut self, id: NodeId, name: &AttributeName, (key, raw): (&str, &str)) {
        let existing = match name {
            AttributeName::Xsi(_) => self.old_attribute(id, name),
            AttributeName::Plain(_) => None,
        };
        let landing = Landing {
            old: &self.old_scopes,
            at: id,
            old_root: self.old.root,
            new: &self.new.scopes,
            new_root: self.new.doc.root,
            kept: None,
        };
        let target = self
            .prefixes
            .attribute_key(&landing, name, (key, raw), existing);
        if self.old.set_attribute(id, &target, raw) {
            self.accounts.added.attributes += 1;
        }
    }

    /// The attributes of the element `triple.old` that stay on the element that replaces it: the
    /// ones that `base` does not have and `new` does not set, each with its key and raw value.
    pub(super) fn kept_attributes(&self, triple: Triple) -> Vec<(String, String)> {
        let base = self
            .base
            .doc
            .named_attributes(&self.base.scopes, triple.base);
        let new = self.new.doc.named_attributes(&self.new.scopes, triple.new);
        self.old
            .named_attributes(&self.old_scopes, triple.old)
            .into_iter()
            .filter(|(name, ..)| {
                !base.iter().any(|(n, ..)| n == name) && !new.iter().any(|(n, ..)| n == name)
            })
            .map(|(_, key, raw)| (key, raw))
            .collect()
    }

    /// Writes onto `imported`, the copy of the element `triple.new` that replaces the element
    /// `triple.old`, the attributes `kept` of `old`.
    pub(super) fn keep_attributes(&mut self, imported: NodeId, kept: Vec<(String, String)>) {
        for (key, raw) in kept {
            if self.old.set_attribute(imported, &key, &raw) {
                self.accounts.added.attributes += 1;
            }
        }
    }
}
