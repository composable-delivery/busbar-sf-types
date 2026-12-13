//! The namespaces of an update: how the names of inserted elements are written, the namespace
//! declarations in scope at each element of a document, which prefix declarations the root of
//! `old` needs, which prefix is bound to the XML Schema instance namespace, and the checks that
//! what the update writes is in the same namespace where it lands as in the value.

use super::attributes::AttributeName;
use super::probe::{self, Probe};
use super::tree::decode;
use super::Merge;
use crate::document::node::{Kind, NodeId};
use crate::document::Document;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

/// The prefix that stands for the default namespace in the declarations of a document.
const DEFAULT_PREFIX: &str = "";

/// Orders the declarations that bind a prefix to the XML Schema instance namespace and are in
/// force at an element: the one on the element that comes later in the document is greater, and
/// of two on one element the one written first is greater.
type Rank = (usize, Reverse<usize>);

/// One namespace declaration of a start tag.
struct Declaration {
    prefix: String,
    /// The decoded namespace.
    namespace: String,
    /// The rank of the declaration when it binds a prefix to the instance namespace.
    rank: Option<Rank>,
}

/// From the place `at` in document order until the next change of the same list, a binding is in
/// force: an index into [`Scopes::declarations`], or none.
#[derive(Clone, Copy)]
struct Change {
    at: usize,
    value: Option<usize>,
}

/// What an element that declares a namespace changes, and what leaving it restores.
#[derive(Default)]
struct Frame {
    /// Each prefix the element declares, with the declaration that was in force before.
    restore: Vec<(String, Option<usize>)>,
    /// The declarations of the instance namespace the element adds.
    entered: Vec<Rank>,
    /// The declarations of the instance namespace that a declaration of the element hides.
    hidden: Vec<(Rank, usize)>,
}

/// A step of the walk that [`Scopes::of`] makes.
enum Step {
    Enter(NodeId),
    /// The subtree of the last element that declared a namespace has ended.
    Leave,
}

/// The namespace declarations in scope at each element of a document.
///
/// They are found in one walk over the document, in which every element has a place in document
/// order. For each prefix, a list records the places at which its binding changes: where an
/// element declares it, and where that element ends. A lookup is a binary search of the list
/// of one prefix, so it takes a number of steps in proportion to the logarithm of the
/// declarations of that prefix, however deep the element is and however many declarations its
/// ancestors hold. The prefix that is bound to the XML Schema instance namespace is kept in a
/// list of its own in the same way.
///
/// The memory held is in proportion to the declarations of the document: one entry in
/// [`declarations`](Self::declarations) for each, at most two changes for each, and a place for
/// each node. A copy of the bindings for each element is never made.
pub(super) struct Scopes {
    /// The place in document order of each node when the walk was made, by node index; none for
    /// a node that is not an element.
    places: Vec<Option<usize>>,
    /// Every declaration of the document, in document order.
    declarations: Vec<Declaration>,
    /// Where the binding of each prefix changes, in document order of the places. The default
    /// namespace is the prefix [`DEFAULT_PREFIX`].
    bindings: HashMap<String, Vec<Change>>,
    /// Where the prefix bound to the instance namespace changes, as an index into
    /// [`declarations`](Self::declarations).
    xsi: Vec<Change>,
}

impl Scopes {
    /// The declarations in scope at the elements of `doc`.
    pub(super) fn of(doc: &Document) -> Self {
        let mut scopes = Self {
            places: vec![None; doc.nodes.len()],
            declarations: Vec::new(),
            bindings: HashMap::new(),
            xsi: Vec::new(),
        };
        // The declarations of the instance namespace in force at the element being entered.
        let mut live: BTreeMap<Rank, usize> = BTreeMap::new();
        let mut frames: Vec<Frame> = Vec::new();
        let mut clock = 0_usize;
        let mut steps: Vec<Step> = doc.top.iter().rev().map(|&id| Step::Enter(id)).collect();
        while let Some(step) = steps.pop() {
            match step {
                Step::Enter(id) => {
                    let Some(node) = doc
                        .nodes
                        .get(id.0)
                        .filter(|node| matches!(node.kind, Kind::Element { .. }))
                    else {
                        continue;
                    };
                    let place = clock;
                    clock = clock.saturating_add(1);
                    if let Some(slot) = scopes.places.get_mut(id.0) {
                        *slot = Some(place);
                    }
                    let declared = declared_by(doc, id);
                    if !declared.is_empty() {
                        steps.push(Step::Leave);
                        frames.push(scopes.enter(place, &declared, &mut live));
                    }
                    steps.extend(node.children.iter().rev().map(|&child| Step::Enter(child)));
                }
                Step::Leave => {
                    if let Some(frame) = frames.pop() {
                        scopes.leave(clock, frame, &mut live);
                    }
                }
            }
        }
        scopes
    }

    /// Records the declarations of the element at `place`. When an element declares a prefix
    /// twice, the first declaration is the one in force.
    fn enter(
        &mut self,
        place: usize,
        declared: &[(String, String)],
        live: &mut BTreeMap<Rank, usize>,
    ) -> Frame {
        let mut frame = Frame::default();
        let mut seen: HashSet<&str> = HashSet::new();
        for (index, (prefix, namespace)) in declared.iter().enumerate() {
            if !seen.insert(prefix.as_str()) {
                continue;
            }
            let id = self.declarations.len();
            let changes = self.bindings.entry(prefix.clone()).or_default();
            let previous = changes.last().and_then(|change| change.value);
            changes.push(Change {
                at: place,
                value: Some(id),
            });
            frame.restore.push((prefix.clone(), previous));
            let hidden = previous.and_then(|before| {
                let rank = self.declarations.get(before)?.rank?;
                live.remove(&rank).map(|_| (rank, before))
            });
            frame.hidden.extend(hidden);
            let rank = (prefix != DEFAULT_PREFIX && namespace == XSI_NAMESPACE)
                .then_some((place, Reverse(index)));
            if let Some(rank) = rank {
                live.insert(rank, id);
                frame.entered.push(rank);
            }
            self.declarations.push(Declaration {
                prefix: prefix.clone(),
                namespace: namespace.clone(),
                rank,
            });
        }
        self.note_xsi(place, live);
        frame
    }

    /// Restores what the element that ended at `place` had changed.
    fn leave(&mut self, place: usize, frame: Frame, live: &mut BTreeMap<Rank, usize>) {
        for (prefix, previous) in frame.restore {
            if let Some(changes) = self.bindings.get_mut(&prefix) {
                changes.push(Change {
                    at: place,
                    value: previous,
                });
            }
        }
        for rank in frame.entered {
            live.remove(&rank);
        }
        for (rank, id) in frame.hidden {
            live.insert(rank, id);
        }
        self.note_xsi(place, live);
    }

    /// Records the change of the prefix bound to the instance namespace at `place`, if there is
    /// one.
    fn note_xsi(&mut self, place: usize, live: &BTreeMap<Rank, usize>) {
        let nearest = live.last_key_value().map(|(_, &id)| id);
        if self.xsi.last().and_then(|change| change.value) != nearest {
            self.xsi.push(Change {
                at: place,
                value: nearest,
            });
        }
    }

    /// The namespace that `prefix` is bound to at the element `id`: the value of its nearest
    /// declaration, on the element or an ancestor.
    pub(super) fn declaration(&self, id: NodeId, prefix: &str) -> Option<&str> {
        probe::count(Probe::Lookup, 1);
        let place = self.places.get(id.0).copied().flatten()?;
        let value = self
            .bindings
            .get(prefix)
            .and_then(|changes| in_force(changes, place))?;
        self.declarations
            .get(value)
            .map(|declaration| declaration.namespace.as_str())
    }

    /// The namespace that names without a prefix are in at the element `id`; the empty string
    /// when there is none.
    pub(super) fn default_namespace(&self, id: NodeId) -> &str {
        self.declaration(id, DEFAULT_PREFIX).unwrap_or_default()
    }

    /// Whether `prefix` is bound to the XML Schema instance namespace at the element `id`.
    pub(super) fn binds_xsi(&self, id: NodeId, prefix: &str) -> bool {
        self.declaration(id, prefix) == Some(XSI_NAMESPACE)
    }

    /// A prefix that is bound to the XML Schema instance namespace at the element `id`: the
    /// nearest declaration of such a prefix that no nearer declaration of the same prefix
    /// binds to another namespace.
    pub(super) fn xsi_prefix(&self, id: NodeId) -> Option<&str> {
        probe::count(Probe::Lookup, 1);
        let place = self.places.get(id.0).copied().flatten()?;
        let value = in_force(&self.xsi, place)?;
        self.declarations
            .get(value)
            .map(|declaration| declaration.prefix.as_str())
    }
}

/// The binding that is in force at `place` in a list of changes in order of their places.
fn in_force(changes: &[Change], place: usize) -> Option<usize> {
    let upto = changes.partition_point(|change| {
        probe::count(Probe::Comparison, 1);
        change.at <= place
    });
    changes.get(upto.checked_sub(1)?)?.value
}

/// The namespaces that the start tag of the element `id` declares: each prefix, with the
/// decoded namespace.
fn declared_by(doc: &Document, id: NodeId) -> Vec<(String, String)> {
    doc.attributes(id)
        .into_iter()
        .filter_map(|(key, raw)| declaration_of(key, raw))
        .collect()
}

/// The prefix and the decoded namespace that the attribute `key` declares with the raw value
/// `raw`, when it declares one.
fn declaration_of(key: &str, raw: &str) -> Option<(String, String)> {
    let prefix = if key == "xmlns" {
        DEFAULT_PREFIX
    } else {
        key.strip_prefix("xmlns:")?
    };
    Some((prefix.to_owned(), decode(raw).into_owned()))
}

/// The namespaces that a replaced element keeps declaring on the element that replaces it,
/// by prefix, with the decoded namespace.
pub(super) type Declared = HashMap<String, String>;

/// The namespace declarations among the attributes `attributes`, each a key and a raw value.
pub(super) fn declared_in(attributes: &[(String, String)]) -> Declared {
    attributes
        .iter()
        .filter_map(|(key, raw)| declaration_of(key, raw))
        .collect()
}

/// The element of `old` that a name or a prefix is written at, with the declarations in scope in
/// `old` and in the document `new` that the value serializes to.
#[derive(Clone, Copy)]
pub(super) struct Landing<'a> {
    pub(super) old: &'a Scopes,
    /// The element of `old` that is the parent of what is written, or that is written on.
    pub(super) at: NodeId,
    pub(super) old_root: NodeId,
    pub(super) new: &'a Scopes,
    pub(super) new_root: NodeId,
    /// The declarations that stay on the element that replaces an element of `old`, and are in
    /// scope on it and below it.
    pub(super) kept: Option<&'a Declared>,
}

impl Landing<'_> {
    /// The namespace that `prefix` is bound to where the update writes.
    fn bound(&self, prefix: &str) -> Option<&str> {
        match self.kept.and_then(|kept| kept.get(prefix)) {
            Some(namespace) => Some(namespace.as_str()),
            None => self.old.declaration(self.at, prefix),
        }
    }

    /// The namespace that names without a prefix are in where the update writes.
    fn default_namespace(&self) -> &str {
        self.bound(DEFAULT_PREFIX).unwrap_or_default()
    }
}

/// The prefixes that the merge needs declared on the root of `old`, and whether it needs a
/// binding that `old` does not allow.
#[derive(Default)]
pub(super) struct Prefixes {
    /// The prefixes that nothing declares where they are written.
    pub(super) needed: BTreeSet<String>,
    /// Set when a prefix that is written is bound to another namespace where it is written, or
    /// a name or the value of an `xsi:type` attribute without a prefix is in another namespace
    /// where it is written.
    pub(super) conflict: bool,
}

impl Prefixes {
    /// Checks the prefix `prefix`, which the update writes at `landing`, against the namespace
    /// that the root of `new` binds it to. A declaration in scope that binds another namespace
    /// is a conflict, one that binds the same namespace needs nothing, and when none is in
    /// scope the prefix is to be declared on the root, if the root of `new` declares it.
    fn check(&mut self, landing: &Landing<'_>, prefix: &str) {
        let nearest = landing.bound(prefix);
        let wanted = landing.new.declaration(landing.new_root, prefix);
        match (nearest, wanted) {
            (Some(nearest), Some(wanted)) if nearest != wanted => self.conflict = true,
            (Some(_), _) => {}
            (None, _) => {
                self.needed.insert(prefix.to_owned());
            }
        }
    }

    /// Checks the name `name` of an element that the update writes at `landing`, as `new`
    /// writes it. A name with a prefix is checked as the prefix of an attribute is. A name
    /// without one is written as `name_prefix` says, and lands in the namespace of the elements
    /// of the document only when what `name_prefix` leaves to the document is what it is at the
    /// root of `old`: the default namespace for a name without a prefix, and the binding of the
    /// prefix otherwise.
    pub(super) fn check_name(
        &mut self,
        landing: &Landing<'_>,
        name_prefix: &NamePrefix,
        name: &str,
    ) {
        if let Some((prefix, _)) = name.split_once(':') {
            self.check(landing, prefix);
            return;
        }
        let (here, at_root) = match name_prefix {
            NamePrefix::Unqualified => (
                Some(landing.default_namespace()),
                Some(landing.old.default_namespace(landing.old_root)),
            ),
            NamePrefix::Prefixed(prefix) => (
                landing.bound(prefix),
                landing.old.declaration(landing.old_root, prefix),
            ),
        };
        if here != at_root {
            self.conflict = true;
        }
    }

    /// Checks that a name without a prefix, in the value of an `xsi:type` attribute that the
    /// update writes at `landing`, is in the namespace there that it is in the value.
    fn check_default(&mut self, landing: &Landing<'_>) {
        if landing.default_namespace() != landing.new.default_namespace(landing.new_root) {
            self.conflict = true;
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

    /// Checks the qualified name in `raw`, the value of an `xsi:type` attribute: its prefix, or
    /// the default namespace when it has none.
    fn check_type_value(&mut self, landing: &Landing<'_>, raw: &str) {
        let decoded = decode(raw);
        let value = decoded.trim();
        match value.split_once(':') {
            Some((prefix, _)) if !prefix.is_empty() => self.check(landing, prefix),
            Some(_) => {}
            None if value.is_empty() => {}
            None => self.check_default(landing),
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
