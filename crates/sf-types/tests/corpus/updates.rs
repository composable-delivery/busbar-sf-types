//! `update_component` over every fixture document that reads, and the six properties of an
//! update.
//!
//! - P1: updating a document with its own value leaves its text byte for byte.
//! - P2: within a fixture set, the documents of one type are ordered by path and each is paired
//!   with the next, the last with the first. Updating the document of one with the value of the
//!   other gives a document that reads, and the value it reads equals the value read back from
//!   the serialization of the other.
//! - P3: updating again with the same value leaves the text.
//! - P4: every comment whose nearest enclosing element was not removed or replaced is still
//!   there, and the root tag is the same, except for namespace declarations added to it that
//!   the root of the value holds and for the attributes the type declares, which are the
//!   value's.
//! - P5: every element the type does not declare (as `undeclared_elements` reports for the
//!   document) that is not inside a removed or replaced element is still there. The fixtures
//!   declare every element they hold, so a second pass gives P5 and P4 something to find: it
//!   injects an undeclared element and a comment as the first children of the first child
//!   element of the root that has a child element (of the root when none has), and both must be
//!   there after the update unless the element that holds them was removed or replaced.
//! - P6: updating the updated document with the value of the first gives a document that reads
//!   as that value and, when the first update changed only the text of leaf elements, has the
//!   text of the first document byte for byte.
//!
//! P4 and P5 need to know which elements of the document the update kept. They run on a copy of
//! the document in which every element carries an `id` attribute that no type declares; an
//! element that the update kept keeps its attribute, and one that it removed, replaced or
//! inserted has none.
//!
//! A failure prints paths, element paths and counts, never text of a document. A class of
//! documents that a property fails for because of how the generated struct serializes is pinned
//! in a table by fixture set, type and reason.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;
use std::thread;

use busbar_sf_types::descriptor::undeclared_elements;
use busbar_sf_types::document::{Document, UpdateError};
use busbar_sf_types::dyn_component::{
    read_component, update_component, DynComponent, UpdateComponentError,
};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::documents::texts;

/// `(corpus, [documents, pairs, pairs whose update changed the text, comments checked,
/// undeclared elements checked, pairs whose first update changed only leaf text, injected
/// undeclared elements checked, injected comments checked])`: the documents that read, which P1
/// updates with their own value; the pairs P2, P3, P4, P5 and P6 update; the pairs of them whose
/// update changed the text of the document; the comments of the documents that P4 looked for in
/// the result; the undeclared elements of the documents that P5 looked for in the result; the
/// pairs for which P6 compared the text byte for byte; the injected undeclared elements and
/// comments looked for in the result of an update that kept the element holding them.
///
/// The count of undeclared elements checked is 0 for every set because no fixture holds an
/// undeclared element. The injected-element pass is what exercises that property.
const EXPECTED_TESTED: &[(&str, [usize; 8])] = &[
    ("66.0", [6020, 5781, 4324, 4865, 0, 2427, 3793, 3793]),
    ("67.0", [6034, 5781, 4324, 4865, 0, 2427, 3793, 3793]),
    ("68.0", [6068, 5784, 4327, 4865, 0, 2428, 3796, 3796]),
];

/// `(property, corpus, root element, reason, count)` of the documents and pairs a property
/// fails for. Each row is a known loss of the struct, not an accepted behaviour.
const EXPECTED_EXCEPTIONS: &[(&str, &str, &str, &str, usize)] = &[];

/// A document of a fixture set that reads as the type of its root element.
struct Item {
    corpus: &'static str,
    path: String,
    root: String,
    document: Document,
    component: Box<dyn DynComponent>,
}

/// Every document of every fixture set that parses and reads, in the order of its path.
fn items() -> Vec<Item> {
    texts()
        .into_iter()
        .filter_map(|(corpus, file)| {
            let document = Document::parse(&file.xml).ok()?;
            let root = document.root_local_name().to_owned();
            let component = read_component(&root, &document).ok()?;
            Some(Item {
                corpus,
                path: file.path,
                root,
                document,
                component,
            })
        })
        .collect()
}

/// What a run found.
#[derive(Default)]
struct Run {
    /// `corpus -> [documents, pairs, pairs that changed the text, comments checked,
    /// undeclared elements checked, pairs compared byte for byte by P6, injected undeclared
    /// elements checked, injected comments checked]`.
    tested: BTreeMap<&'static str, [usize; 8]>,
    /// `(property, corpus, root, reason) -> details`, a detail being a path and, where it helps,
    /// an element path.
    failures: BTreeMap<(&'static str, &'static str, String, String), Vec<String>>,
}

impl Run {
    fn fail(&mut self, property: &'static str, item: &Item, reason: &str, detail: String) {
        self.failures
            .entry((property, item.corpus, item.root.clone(), reason.to_owned()))
            .or_default()
            .push(detail);
    }

    /// Adds what `later` found after what this run found.
    fn join(&mut self, later: Run) {
        for (corpus, counts) in later.tested {
            let total = self.tested.entry(corpus).or_default();
            for (sum, count) in total.iter_mut().zip(counts) {
                *sum += count;
            }
        }
        for (class, details) in later.failures {
            self.failures.entry(class).or_default().extend(details);
        }
    }
}

static RUN: LazyLock<Run> = LazyLock::new(run);

fn refusal(error: &UpdateComponentError) -> String {
    let variant = match error {
        UpdateComponentError::Update(UpdateError::Read(_)) => "read",
        UpdateComponentError::Update(UpdateError::Serialize(_)) => "serialize",
        UpdateComponentError::Update(UpdateError::RootMismatch { .. }) => "root mismatch",
        UpdateComponentError::Update(UpdateError::Serialized(_)) => "serialized",
        UpdateComponentError::Update(UpdateError::NotApplied { .. }) => "not applied",
        UpdateComponentError::UnknownType { .. } => "unknown type",
        _ => "other",
    };
    format!("update refused: {variant}")
}

/// Applies `check` to every element of `work` and returns what the checks found together, in
/// the order of `work`.
///
/// The checks run on as many threads as the machine has. Each thread takes the next element
/// that no thread has taken, so one large document does not hold back the others, and each
/// element is checked into a `Run` of its own, which are joined in the order of `work`: the
/// result is the one a single thread gives.
fn checked<T: Sync>(work: &[T], check: impl Fn(&mut Run, &T) + Sync) -> Run {
    let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let next = AtomicUsize::new(0);
    let mut found: Vec<(usize, Run)> = thread::scope(|scope| {
        let checking: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut found = Vec::new();
                    while let Some((index, element)) = {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        work.get(index).map(|element| (index, element))
                    } {
                        let mut run = Run::default();
                        check(&mut run, element);
                        found.push((index, run));
                    }
                    found
                })
            })
            .collect();
        checking
            .into_iter()
            .flat_map(|thread| thread.join().expect("a check does not panic"))
            .collect()
    });
    found.sort_by_key(|&(index, _)| index);
    let mut all = Run::default();
    for (_, run) in found {
        all.join(run);
    }
    all
}

/// Checks P1 for `item`.
fn own_value(run: &mut Run, item: &Item) {
    run.tested.entry(item.corpus).or_default()[0] += 1;
    let mut document = item.document.clone();
    match update_component(&mut document, &*item.component) {
        Err(error) => run.fail("P1", item, &refusal(&error), item.path.clone()),
        Ok(()) if document.to_xml() != item.document.to_xml() => {
            let at = first_divergence(&item.document.to_xml(), &document.to_xml());
            run.fail(
                "P1",
                item,
                "the text changed",
                format!("{} at {at}", item.path),
            );
        }
        Ok(()) => {}
    }
}

fn run() -> Run {
    let items = items();
    let mut run = checked(&items, own_value);
    let mut sets: BTreeMap<(&str, &str), Vec<&Item>> = BTreeMap::new();
    for item in &items {
        sets.entry((item.corpus, item.root.as_str()))
            .or_default()
            .push(item);
    }
    let mut pairs: Vec<(&Item, &Item)> = Vec::new();
    for set in sets.values_mut() {
        set.sort_by(|a, b| a.path.cmp(&b.path));
        if set.len() < 2 {
            continue;
        }
        for (index, &a) in set.iter().enumerate() {
            pairs.push((a, set[(index + 1) % set.len()]));
        }
    }
    run.join(checked(&pairs, |run, &(a, b)| {
        run.tested.entry(a.corpus).or_default()[1] += 1;
        pair(run, a, b);
    }));
    run
}

/// Checks P2 to P6 for the update of the document `a` with the value of `b`.
fn pair(run: &mut Run, a: &Item, b: &Item) {
    let detail = format!("{} <- {}", a.path, b.path);
    let mut updated = a.document.clone();
    if let Err(error) = update_component(&mut updated, &*b.component) {
        run.fail("P2", a, &refusal(&error), detail);
        return;
    }
    let after = match read_component(&a.root, &updated) {
        Ok(after) => after,
        Err(_) => {
            run.fail("P2", a, "the updated document does not read", detail);
            return;
        }
    };
    let expected = b
        .component
        .erased_to_metadata_xml()
        .ok()
        .and_then(|xml| Document::parse(&xml).ok())
        .and_then(|fresh| read_component(&b.root, &fresh).ok());
    match expected {
        Some(expected) if format!("{expected:?}") == format!("{after:?}") => {}
        Some(expected) => {
            let at = match (
                after.erased_to_metadata_xml(),
                expected.erased_to_metadata_xml(),
            ) {
                (Ok(x), Ok(y)) => first_divergence(&x, &y),
                _ => "not serializable".to_owned(),
            };
            run.fail(
                "P2",
                a,
                "the value read back differs",
                format!("{detail} at {at}"),
            );
        }
        None => run.fail(
            "P2",
            a,
            "the other value does not read back",
            detail.clone(),
        ),
    }

    let once = updated.to_xml();
    if once != a.document.to_xml() {
        run.tested.entry(a.corpus).or_default()[2] += 1;
    }
    let mut twice = updated.clone();
    match update_component(&mut twice, &*b.component) {
        Err(error) => run.fail("P3", a, &refusal(&error), detail.clone()),
        Ok(()) if twice.to_xml() != once => {
            let at = first_divergence(&once, &twice.to_xml());
            run.fail("P3", a, "the text changed", format!("{detail} at {at}"));
        }
        Ok(()) => {}
    }

    kept_content(run, a, b, &detail);
    injected_content(run, a, b, &detail);

    let written_root = b
        .component
        .erased_to_metadata_xml()
        .map(|xml| root_tag(&xml))
        .unwrap_or_default();
    let declared: Vec<&str> = b
        .component
        .descriptor()
        .fields()
        .iter()
        .filter_map(|field| field.attribute_name())
        .collect();
    if !root_tag_kept(&a.document.to_xml(), &once, &written_root, &declared) {
        run.fail("P4", a, "the root tag changed", detail.clone());
    }

    round_trip(run, a, &updated, &detail);
}

/// Checks the part of P4 about comments, and P5, on a copy of `a` in which every element has an
/// `id` attribute.
fn kept_content(run: &mut Run, a: &Item, b: &Item, detail: &str) {
    let Some(marked_text) = mark(&a.document.to_xml()) else {
        run.fail("P4", a, "the elements cannot be marked", detail.to_owned());
        return;
    };
    let Ok(mut marked) = Document::parse(&marked_text) else {
        run.fail(
            "P4",
            a,
            "the marked document does not parse",
            detail.to_owned(),
        );
        return;
    };
    if let Err(error) = update_component(&mut marked, &*b.component) {
        run.fail(
            "P4",
            a,
            &format!("the marked {}", refusal(&error)),
            detail.to_owned(),
        );
        return;
    }
    let before = facts(&marked_text);
    let after = facts(&marked.to_xml());
    let present: HashSet<u32> = after.elements.iter().filter_map(|e| e.id).collect();
    // No update removes the root element, so its mark proves that marks survive.
    if !present.contains(&0) {
        run.fail("P4", a, "the marks did not survive", detail.to_owned());
        return;
    }

    // P4: a comment stays when the element it is directly inside stays.
    run.tested.entry(a.corpus).or_default()[3] += before.comments.len();
    let mut available: HashMap<&(String, Option<u32>), usize> = HashMap::new();
    for comment in &after.comments {
        *available.entry(comment).or_default() += 1;
    }
    let leaf_text = |facts: &Facts, id: u32| -> Option<String> {
        facts
            .elements
            .iter()
            .find(|e| e.id == Some(id))
            .and_then(|e| e.leaf_text.clone())
    };
    for comment in &before.comments {
        if let Some(count) = available.get_mut(comment).filter(|count| **count > 0) {
            *count -= 1;
            continue;
        }
        // A comment goes with the element it is directly inside when the update removed or
        // replaced that element, and with the text of that element when it is a leaf whose
        // text the update replaced.
        let excused = comment.1.is_some_and(|id| {
            !present.contains(&id)
                || leaf_text(&before, id).is_some_and(|text| leaf_text(&after, id) != Some(text))
        });
        if !excused {
            run.fail("P4", a, "a comment was lost", detail.to_owned());
        }
    }

    // P5: an undeclared element stays when none of its ancestors was removed.
    let Ok(reported) = undeclared_elements(a.component.descriptor(), &marked_text) else {
        run.fail(
            "P5",
            a,
            "the undeclared elements cannot be listed",
            detail.to_owned(),
        );
        return;
    };
    let located = locate(&before, reported.iter().map(|u| u.path()));
    if located.len() != reported.len() {
        run.fail(
            "P5",
            a,
            "an undeclared element cannot be located",
            detail.to_owned(),
        );
        return;
    }
    let parents: HashMap<u32, Option<u32>> = before
        .elements
        .iter()
        .filter_map(|e| Some((e.id?, e.parent)))
        .collect();
    run.tested.entry(a.corpus).or_default()[4] += located.len();
    for &undeclared in &located {
        let mut chain = vec![undeclared];
        let mut at = parents.get(&undeclared).copied().flatten();
        while let Some(parent) = at {
            chain.push(parent);
            at = parents.get(&parent).copied().flatten();
        }
        let ancestors_stay = chain.iter().skip(1).all(|id| present.contains(id));
        if ancestors_stay && !present.contains(&undeclared) {
            let path = before
                .elements
                .iter()
                .find(|e| e.id == Some(undeclared))
                .map(|e| e.path.clone())
                .unwrap_or_default();
            run.fail(
                "P5",
                a,
                "an undeclared element was lost",
                format!("{detail} at {path}"),
            );
        }
    }
}

/// The `zz-mark` of the element that [`inject`] adds.
const INJECTED_ELEMENT_MARK: u32 = 4_000_000_000;

/// The text of the comment that [`inject`] adds.
const INJECTED_COMMENT: &str = "zz-injected";

/// The `zz-mark` of a start tag.
fn mark_of(start: &quick_xml::events::BytesStart<'_>) -> Option<u32> {
    start
        .attributes()
        .flatten()
        .find(|a| a.key.as_ref() == MARK)
        .and_then(|a| a.value.parse().ok())
}

/// Returns the marked document `marked` with an undeclared element and a comment added as the
/// first children of the first child element of the root that has a child element, or of the
/// root when no child of the root has one, with the mark of the element that holds them. `None`
/// when the root is an empty-element tag.
fn inject(marked: &str) -> Option<(String, u32)> {
    let (bom, body) = match marked.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", marked),
    };
    let mut reader = Reader::from_str(body);
    let mut depth = 0_usize;
    // The end of the start tag of the root, and of the latest child element of the root.
    let mut root: Option<(usize, u32)> = None;
    let mut child: Option<(usize, u32)> = None;
    let mut holder: Option<(usize, u32)> = None;
    loop {
        let event = reader.read_event().ok()?;
        let to = usize::try_from(reader.buffer_position()).ok()?;
        match event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let is_start = matches!(event, Event::Start(_));
                if depth == 0 && is_start {
                    root = Some((to, mark_of(start)?));
                } else if depth == 1 && is_start {
                    child = Some((to, mark_of(start)?));
                } else if depth == 2 && child.is_some() {
                    // The latest child of the root has a child element: it is the holder.
                    holder = child;
                    break;
                }
                if is_start {
                    depth += 1;
                }
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Eof => break,
            _ => {}
        }
    }
    let (at, id) = holder.or(root)?;
    let added =
        format!("<zzUndeclared {MARK}=\"{INJECTED_ELEMENT_MARK}\"/><!--{INJECTED_COMMENT}-->");
    Some((
        format!("{bom}{}{added}{}", body.get(..at)?, body.get(at..)?),
        id,
    ))
}

/// Checks P5 and the part of P4 about comments on a copy of `a` in which every element has an
/// `id` attribute and which holds an injected undeclared element and an injected comment.
fn injected_content(run: &mut Run, a: &Item, b: &Item, detail: &str) {
    let Some((injected, holder)) = mark(&a.document.to_xml()).as_deref().and_then(inject) else {
        return;
    };
    let Ok(mut document) = Document::parse(&injected) else {
        run.fail(
            "P5",
            a,
            "the document with injected content does not parse",
            detail.to_owned(),
        );
        return;
    };
    if let Err(error) = update_component(&mut document, &*b.component) {
        run.fail(
            "P5",
            a,
            &format!("the injected {}", refusal(&error)),
            detail.to_owned(),
        );
        return;
    }
    let after = facts(&document.to_xml());
    let present: HashSet<u32> = after.elements.iter().filter_map(|e| e.id).collect();
    // The holder is the root or an element the update may have removed or replaced.
    if !present.contains(&holder) {
        return;
    }
    let counts = run.tested.entry(a.corpus).or_default();
    counts[6] += 1;
    counts[7] += 1;
    if !present.contains(&INJECTED_ELEMENT_MARK) {
        run.fail(
            "P5",
            a,
            "an injected undeclared element was lost",
            detail.to_owned(),
        );
    }
    let comment = (INJECTED_COMMENT.to_owned(), Some(holder));
    if !after.comments.contains(&comment) {
        run.fail("P4", a, "an injected comment was lost", detail.to_owned());
    }
}

/// Checks P6: the document updated with the value of `b` is updated with the value of `a`.
fn round_trip(run: &mut Run, a: &Item, updated: &Document, detail: &str) {
    let mut back = updated.clone();
    if let Err(error) = update_component(&mut back, &*a.component) {
        run.fail("P6", a, &refusal(&error), detail.to_owned());
        return;
    }
    let reads_as_a = read_component(&a.root, &back)
        .is_ok_and(|read| format!("{read:?}") == format!("{:?}", a.component));
    if !reads_as_a {
        run.fail(
            "P6",
            a,
            "the document does not read as the first value",
            detail.to_owned(),
        );
    }
    let (original, once, restored) = (a.document.to_xml(), updated.to_xml(), back.to_xml());
    let (Some(original), Some(once), Some(restored)) =
        (shapes(&original), shapes(&once), shapes(&restored))
    else {
        run.fail("P6", a, "a text cannot be read", detail.to_owned());
        return;
    };
    if original.skeleton != once.skeleton {
        return;
    }
    // The first update changed only the text of leaf elements. Everything but the content of
    // the leaf elements must come back byte for byte. A leaf whose content the first update
    // left as written must come back as written; one that it changed comes back as the
    // serializer spells the text, so it must decode to the text it had.
    run.tested.entry(a.corpus).or_default()[5] += 1;
    if restored.skeleton != original.skeleton || restored.leaves.len() != original.leaves.len() {
        let at = first_divergence(&a.document.to_xml(), &back.to_xml());
        run.fail(
            "P6",
            a,
            "the text outside the leaf elements did not come back",
            format!("{detail} at {at}"),
        );
        return;
    }
    for (index, leaf) in original.leaves.iter().enumerate() {
        let changed = once.leaves.get(index).is_some_and(|l| l.raw != leaf.raw);
        let came_back = restored.leaves.get(index).is_some_and(|l| {
            if changed {
                l.decoded == leaf.decoded
            } else {
                l.raw == leaf.raw
            }
        });
        if !came_back {
            run.fail(
                "P6",
                a,
                "the text of a leaf element did not come back",
                format!("{detail} at leaf {index}"),
            );
        }
    }
}

/// The text ` name="value"` of the attribute `name` of the tag `tag`, when it has one.
fn attribute_text<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let start = tag.find(&format!(" {name}=\""))?;
    let value = start + name.len() + 3;
    let end = value + tag.get(value..)?.find('"')?;
    tag.get(start..=end)
}

/// Whether the root tag of `after` is the root tag of `before`, except that namespace
/// declarations `xmlns:prefix="uri"` that the root tag `written` of the value holds were
/// added, that each attribute of `declared`, which the type declares, is as `written` has it,
/// and that the end of an empty-element tag may have become the end of a start tag when the
/// root received content.
fn root_tag_kept(before: &str, after: &str, written: &str, declared: &[&str]) -> bool {
    let (mut before, mut after) = (root_tag(before), root_tag(after));
    for name in declared {
        let of_value = attribute_text(written, name);
        if attribute_text(&after, name) != of_value {
            return false;
        }
        for tag in [&mut before, &mut after] {
            if let Some(text) = attribute_text(tag, name).map(str::to_owned) {
                *tag = tag.replacen(&text, "", 1);
            }
        }
    }
    if before == after {
        return true;
    }
    let before = match before.strip_suffix("/>") {
        Some(open) => format!("{}>", open.trim_end()),
        None => before,
    };
    let Some(open) = before.strip_suffix('>') else {
        return false;
    };
    let Some(mut added) = after
        .strip_prefix(open)
        .and_then(|rest| rest.strip_suffix('>'))
    else {
        return false;
    };
    while !added.is_empty() {
        let Some((prefix, rest)) = added
            .strip_prefix(" xmlns:")
            .and_then(|rest| rest.split_once("=\""))
        else {
            return false;
        };
        let Some((uri, rest)) = rest.split_once('"') else {
            return false;
        };
        let well_formed = !prefix.is_empty()
            && prefix
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
            && !uri.is_empty()
            && !uri.contains(['<', '&']);
        if !well_formed || !written.contains(&format!(" xmlns:{prefix}=\"{uri}\"")) {
            return false;
        }
        added = rest;
    }
    true
}

/// The text of the first start tag of `xml`.
fn root_tag(xml: &str) -> String {
    let body = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let mut reader = Reader::from_str(body);
    loop {
        let from = usize::try_from(reader.buffer_position()).unwrap_or(0);
        match reader.read_event() {
            Ok(Event::Start(_) | Event::Empty(_)) => {
                let to = usize::try_from(reader.buffer_position()).unwrap_or(0);
                return body.get(from..to).unwrap_or_default().to_owned();
            }
            Ok(Event::Eof) | Err(_) => return String::new(),
            Ok(_) => {}
        }
    }
}

/// The name of the attribute that [`mark`] adds to every element.
const MARK: &str = "zz-mark";

/// Returns `xml` with the attribute `id="N"` added to every start tag and empty-element tag,
/// `N` being the position of the element in document order, or `None` when `xml` cannot be
/// read.
fn mark(xml: &str) -> Option<String> {
    let (bom, body) = match xml.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", xml),
    };
    let mut out = String::with_capacity(body.len() + body.len() / 8);
    out.push_str(bom);
    let mut reader = Reader::from_str(body);
    let mut count = 0_u32;
    loop {
        let from = usize::try_from(reader.buffer_position()).ok()?;
        let event = reader.read_event().ok()?;
        let to = usize::try_from(reader.buffer_position()).ok()?;
        let raw = body.get(from..to)?;
        match event {
            Event::Start(ref start) | Event::Empty(ref start) => {
                let name_end = 1 + start.name().as_ref().len();
                out.push_str(raw.get(..name_end)?);
                out.push_str(&format!(" {MARK}=\"{count}\""));
                out.push_str(raw.get(name_end..)?);
                count += 1;
            }
            Event::Eof => return Some(out),
            _ => out.push_str(raw),
        }
    }
}

/// An element of a marked document.
struct ElementFact {
    /// The `id` the element carries, if it has one.
    id: Option<u32>,
    /// The `id` of its parent.
    parent: Option<u32>,
    /// The local names from the root to the element, joined by `/`.
    path: String,
    /// The text between the tags of the element as written, without its comments, when it has
    /// no child element.
    leaf_text: Option<String>,
}

/// What a marked document holds.
struct Facts {
    /// Every element, in document order.
    elements: Vec<ElementFact>,
    /// Each comment, with the `id` of the element it is directly inside.
    comments: Vec<(String, Option<u32>)>,
}

/// Reads the elements and comments of the marked document `xml`.
fn facts(xml: &str) -> Facts {
    let mut facts = Facts {
        elements: Vec::new(),
        comments: Vec::new(),
    };
    let mut open: Vec<(Option<u32>, String)> = Vec::new();
    let mut reader = Reader::from_str(xml);
    let element = |start: &quick_xml::events::BytesStart<'_>,
                   open: &[(Option<u32>, String)]|
     -> ElementFact {
        let id = start
            .attributes()
            .flatten()
            .find(|a| a.key.as_ref() == MARK)
            .and_then(|a| a.value.parse().ok());
        let local = start.local_name().as_ref().to_owned();
        let path = open
            .iter()
            .map(|(_, name)| name.as_str())
            .chain(std::iter::once(local.as_str()))
            .collect::<Vec<_>>()
            .join("/");
        ElementFact {
            id,
            parent: open.last().and_then(|(id, _)| *id),
            path,
            leaf_text: None,
        }
    };
    // The open elements: the index of each in `facts.elements`, and its text so far; `None`
    // once it has a child element.
    let mut texts: Vec<(usize, Option<String>)> = Vec::new();
    while let Ok(event) = reader.read_event() {
        match event {
            Event::Start(start) => {
                let fact = element(&start, &open);
                open.push((fact.id, start.local_name().as_ref().to_owned()));
                if let Some(parent) = texts.last_mut() {
                    parent.1 = None;
                }
                texts.push((facts.elements.len(), Some(String::new())));
                facts.elements.push(fact);
            }
            Event::Empty(start) => {
                let mut fact = element(&start, &open);
                if let Some(parent) = texts.last_mut() {
                    parent.1 = None;
                }
                fact.leaf_text = Some(String::new());
                facts.elements.push(fact);
            }
            Event::End(_) => {
                open.pop();
                if let Some((index, text)) = texts.pop() {
                    if let Some(element) = facts.elements.get_mut(index) {
                        element.leaf_text = text;
                    }
                }
            }
            Event::Text(text) => {
                if let Some((_, Some(so_far))) = texts.last_mut() {
                    so_far.push_str(&text);
                }
            }
            Event::GeneralRef(reference) => {
                if let Some((_, Some(so_far))) = texts.last_mut() {
                    so_far.push_str(&format!("&{};", &*reference));
                }
            }
            Event::CData(data) => {
                if let Some((_, Some(so_far))) = texts.last_mut() {
                    so_far.push_str(&format!("<![CDATA[{}]]>", &*data));
                }
            }
            Event::Comment(comment) => facts
                .comments
                .push(((*comment).to_owned(), open.last().and_then(|(id, _)| *id))),
            Event::Eof => break,
            _ => {}
        }
    }
    facts
}

/// The ids of the elements whose paths are `paths`, which are in document order: each path is
/// matched to the first element after the previous match that has it.
fn locate<'p>(facts: &Facts, paths: impl Iterator<Item = &'p str>) -> Vec<u32> {
    let mut located = Vec::new();
    let mut elements = facts.elements.iter();
    for path in paths {
        if let Some(found) = elements.find(|element| element.path == path) {
            located.extend(found.id);
        }
    }
    located
}

/// The content of a leaf element in a text.
struct Leaf {
    /// Everything between the tags as written, comments included.
    raw: String,
    /// The text between the tags with its references decoded, without comments.
    decoded: String,
}

/// A text seen as its skeleton and its leaf elements.
struct Shapes {
    /// The text with the content of every leaf element replaced by a placeholder, and every
    /// empty-element tag written as a start tag and an end tag, so that two texts that differ
    /// only in the text of leaf elements have the same skeleton.
    skeleton: String,
    /// The leaf elements in document order.
    leaves: Vec<Leaf>,
}

/// Reads the skeleton and the leaf elements of `xml`. `None` when `xml` cannot be read.
fn shapes(xml: &str) -> Option<Shapes> {
    enum Token {
        Start(String, String),
        End(String),
        Empty(String, String),
        /// Text, a reference or a CDATA section.
        Content(String),
        Other(String),
    }
    let (bom, body) = match xml.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", xml),
    };
    let mut tokens = Vec::new();
    let mut reader = Reader::from_str(body);
    loop {
        let from = usize::try_from(reader.buffer_position()).ok()?;
        let event = reader.read_event().ok()?;
        let to = usize::try_from(reader.buffer_position()).ok()?;
        let raw = body.get(from..to)?.to_owned();
        tokens.push(match event {
            Event::Start(start) => Token::Start(raw, start.name().as_ref().to_owned()),
            Event::End(end) => Token::End(end.name().as_ref().to_owned()),
            Event::Empty(start) => Token::Empty(raw, start.name().as_ref().to_owned()),
            Event::Eof => break,
            Event::Text(_) | Event::GeneralRef(_) | Event::CData(_) => Token::Content(raw),
            _ => Token::Other(raw),
        });
    }
    // An element is a leaf when no start tag or empty-element tag stands between its start tag
    // and its end tag.
    let mut out = String::from(bom);
    let mut leaves = Vec::new();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        match token {
            Token::Start(raw, name) => {
                let end = tokens
                    .iter()
                    .skip(at + 1)
                    .position(|t| !matches!(t, Token::Content(_) | Token::Other(_)))?
                    + at
                    + 1;
                if matches!(tokens.get(end), Some(Token::End(_))) {
                    let inside = tokens.get(at + 1..end)?;
                    let mut leaf = Leaf {
                        raw: String::new(),
                        decoded: String::new(),
                    };
                    for token in inside {
                        match token {
                            Token::Content(content) => {
                                leaf.raw.push_str(content);
                                match content
                                    .strip_prefix("<![CDATA[")
                                    .and_then(|inner| inner.strip_suffix("]]>"))
                                {
                                    Some(inner) => leaf.decoded.push_str(inner),
                                    None => leaf.decoded.push_str(
                                        &quick_xml::escape::unescape(content)
                                            .map_or_else(|_| content.clone(), |c| c.into_owned()),
                                    ),
                                }
                            }
                            Token::Other(other) => leaf.raw.push_str(other),
                            _ => {}
                        }
                    }
                    leaves.push(leaf);
                    out.push_str(raw);
                    out.push('…');
                    out.push_str(&format!("</{name}>"));
                    at = end + 1;
                    continue;
                }
                out.push_str(raw);
            }
            Token::Empty(raw, name) => {
                leaves.push(Leaf {
                    raw: String::new(),
                    decoded: String::new(),
                });
                out.push_str(
                    raw.strip_suffix("/>")
                        .map(str::trim_end)
                        .unwrap_or(raw.as_str()),
                );
                out.push_str(">…");
                out.push_str(&format!("</{name}>"));
            }
            Token::End(name) => out.push_str(&format!("</{name}>")),
            Token::Content(raw) | Token::Other(raw) => out.push_str(raw),
        }
        at += 1;
    }
    Some(Shapes {
        skeleton: out,
        leaves,
    })
}

/// The element path at which the event streams of two texts first differ, or `none`.
fn first_divergence(a: &str, b: &str) -> String {
    fn tokens(xml: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut path: Vec<String> = Vec::new();
        let mut reader = Reader::from_str(xml);
        while let Ok(event) = reader.read_event() {
            let at = format!("/{}", path.join("/"));
            match event {
                Event::Start(start) => {
                    let name = start.name().as_ref().to_owned();
                    out.push((format!("<{name}"), at));
                    path.push(name);
                }
                Event::Empty(start) => {
                    let name = start.name().as_ref().to_owned();
                    out.push((format!("<{name}"), at.clone()));
                    out.push(("end".to_owned(), at));
                }
                Event::End(_) => {
                    out.push(("end".to_owned(), at));
                    path.pop();
                }
                Event::Text(text) => {
                    let raw = (*text).to_owned();
                    if !raw.trim().is_empty() {
                        out.push((raw, at));
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        out
    }
    let (a, b) = (tokens(a), tokens(b));
    for (x, y) in a.iter().zip(&b) {
        if x.0 != y.0 {
            return x.1.clone();
        }
    }
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => "none".to_owned(),
        std::cmp::Ordering::Less => b[a.len()].1.clone(),
        std::cmp::Ordering::Greater => a[b.len()].1.clone(),
    }
}

/// The rows of one property, as `(corpus, root, reason, count)`.
fn rows(property: &str) -> Vec<(String, String, String, usize)> {
    RUN.failures
        .iter()
        .filter(|((p, ..), _)| *p == property)
        .map(|((_, corpus, root, reason), details)| {
            (
                (*corpus).to_owned(),
                root.clone(),
                reason.clone(),
                details.len(),
            )
        })
        .collect()
}

fn expected(property: &str) -> Vec<(String, String, String, usize)> {
    let mut rows: Vec<_> = EXPECTED_EXCEPTIONS
        .iter()
        .filter(|row| row.0 == property)
        .map(|&(_, corpus, root, reason, count)| {
            (corpus.to_owned(), root.to_owned(), reason.to_owned(), count)
        })
        .collect();
    rows.sort();
    rows
}

fn check(property: &str) {
    let computed = rows(property);
    let pinned = expected(property);
    if computed == pinned {
        return;
    }
    let mut report = format!("{property}: expected {pinned:?}\n          found    {computed:?}\n");
    for ((p, corpus, root, reason), details) in &RUN.failures {
        if *p == property {
            report.push_str(&format!("  {corpus} {root} {reason}: {} \n", details.len()));
            for detail in details.iter().take(5) {
                report.push_str(&format!("      {detail}\n"));
            }
        }
    }
    panic!("{report}");
}

#[test]
fn p1_a_document_updated_with_its_own_value_is_unchanged() {
    check("P1");
}

#[test]
fn p2_a_document_updated_with_the_value_of_another_reads_as_that_value() {
    check("P2");
}

#[test]
fn p3_updating_again_with_the_same_value_changes_nothing() {
    check("P3");
}

#[test]
fn p4_comments_outside_removed_elements_and_the_root_tag_are_kept() {
    check("P4");
}

#[test]
fn p5_undeclared_elements_outside_removed_elements_are_kept() {
    check("P5");
}

#[test]
fn p6_updating_with_the_value_of_another_and_back_restores_the_document() {
    check("P6");
}

#[test]
fn the_documents_and_pairs_tested_are_pinned() {
    let computed: Vec<(String, [usize; 8])> = RUN
        .tested
        .iter()
        .map(|(corpus, &counts)| ((*corpus).to_owned(), counts))
        .collect();
    for (corpus, counts) in &computed {
        assert!(
            counts[6] > 0 && counts[7] > 0,
            "{corpus}: the injected content was looked for in no result: {counts:?}"
        );
    }
    let pinned: Vec<(String, [usize; 8])> = EXPECTED_TESTED
        .iter()
        .map(|&(corpus, counts)| (corpus.to_owned(), counts))
        .collect();
    assert_eq!(
        computed, pinned,
        "documents and pairs tested per fixture set"
    );
}
