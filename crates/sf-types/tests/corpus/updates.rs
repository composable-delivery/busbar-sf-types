//! `update_component` over every fixture document that reads, and the four properties of an
//! update.
//!
//! - P1: updating a document with its own value leaves its text byte for byte.
//! - P2: within a fixture set, the documents of one type are ordered by path and each is paired
//!   with the next, the last with the first. Updating the document of one with the value of the
//!   other gives a document that reads, and the value it reads equals the value read back from
//!   the serialization of the other.
//! - P3: updating again with the same value leaves the text.
//! - P4: every comment that is not inside a removed or replaced element is still there, and the
//!   root tag is the same, except for a namespace declaration added to it.
//!
//! A failure prints paths, element paths and counts, never text of a document. A class of
//! documents that a property fails for because of how the generated struct serializes is pinned
//! in a table by fixture set, type and reason.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use busbar_sf_types::document::{Document, UpdateError};
use busbar_sf_types::dyn_component::{read_component, update_component, DynComponent};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::documents::texts;

/// `(corpus, [documents, pairs, pairs whose update changed the text, comments checked])`: the
/// documents that read, which P1 updates with their own value; the pairs P2, P3 and P4
/// update; the pairs of them whose update changed the text of the document; and the comments
/// of the updated documents that P4 looked for in the result.
const EXPECTED_TESTED: &[(&str, [usize; 4])] = &[
    ("npsp-mdapi", [791, 779, 761, 11]),
    ("npsp-source", [9623, 9611, 8660, 1226]),
    ("sdr", [599, 597, 487, 213]),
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
    let (texts, _) = texts();
    texts
        .into_iter()
        .filter_map(|(corpus, path, text)| {
            let document = Document::parse(&text).ok()?;
            let root = document.root_local_name().to_owned();
            let component = read_component(&root, &document).ok()?;
            Some(Item {
                corpus,
                path,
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
    /// `corpus -> [documents, pairs, pairs that changed the text, comments checked]`.
    tested: BTreeMap<&'static str, [usize; 4]>,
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
}

static RUN: LazyLock<Run> = LazyLock::new(run);

fn refusal(error: &UpdateError) -> String {
    let variant = match error {
        UpdateError::Read(_) => "read",
        UpdateError::Serialize(_) => "serialize",
        UpdateError::RootMismatch { .. } => "root mismatch",
        UpdateError::Serialized(_) => "serialized",
        UpdateError::UnknownType { .. } => "unknown type",
        _ => "other",
    };
    format!("update refused: {variant}")
}

fn run() -> Run {
    let items = items();
    let mut run = Run::default();
    for item in &items {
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
    let mut sets: BTreeMap<(&str, &str), Vec<&Item>> = BTreeMap::new();
    for item in &items {
        sets.entry((item.corpus, item.root.as_str()))
            .or_default()
            .push(item);
    }
    for set in sets.values_mut() {
        set.sort_by(|a, b| a.path.cmp(&b.path));
        if set.len() < 2 {
            continue;
        }
        for (index, &a) in set.iter().enumerate() {
            let b = set[(index + 1) % set.len()];
            run.tested.entry(a.corpus).or_default()[1] += 1;
            pair(&mut run, a, b);
        }
    }
    run
}

/// Checks P2, P3 and P4 for the update of the document `a` with the value of `b`.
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

    let before = shape(&a.document.to_xml());
    run.tested.entry(a.corpus).or_default()[3] += before.comments.len();
    let result = shape(&once);
    let mut available: HashMap<&str, usize> = HashMap::new();
    for (text, _) in &result.comments {
        *available.entry(text.as_str()).or_default() += 1;
    }
    for (text, ancestors) in &before.comments {
        let present = available.get_mut(text.as_str()).filter(|count| **count > 0);
        if let Some(count) = present {
            *count -= 1;
            continue;
        }
        // A comment is excused when an element it is inside, below the root, is not in the
        // updated document as it was: that element was removed or replaced, or changed.
        let must_survive = ancestors.iter().all(|form| result.forms.contains(form));
        if must_survive {
            run.fail("P4", a, "a comment was lost", detail.clone());
        }
    }
    if !root_tag_kept(&a.document.to_xml(), &once) {
        run.fail("P4", a, "the root tag changed", detail);
    }
}

/// Whether the root tag of `after` is the root tag of `before` with only namespace
/// declarations added, and with the end of an empty-element tag turned into the end of a
/// start tag when the root received content.
fn root_tag_kept(before: &str, after: &str) -> bool {
    let (before, after) = (root_tag(before), root_tag(after));
    if before == after {
        return true;
    }
    let expanded = before
        .strip_suffix("/>")
        .map(|open| format!("{}>", open.trim_end()));
    let before = expanded.unwrap_or(before);
    if before == after {
        return true;
    }
    let Some(open) = before.strip_suffix('>') else {
        return false;
    };
    let Some(added) = after
        .strip_prefix(open)
        .and_then(|rest| rest.strip_suffix('>'))
    else {
        return false;
    };
    added.split(" xmlns:").skip(1).count() > 0 && added.starts_with(" xmlns:")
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

/// The comments of a document, each with the forms of the elements it is inside, and the form
/// of every element.
struct Shape {
    /// The text of each comment, with the form of each element it is inside except the root
    /// element, innermost first. A comment outside the root element or directly in it has
    /// none, because no update removes or replaces the root element.
    comments: Vec<(String, Vec<String>)>,
    /// The form of every element: its name, its attributes in sorted order, and its text and
    /// child elements, without whitespace between elements and without comments.
    forms: HashSet<String>,
}

fn shape(xml: &str) -> Shape {
    struct Frame {
        open: String,
        name: String,
        body: String,
        /// The comments inside the element, with the forms of the elements between each
        /// and this one.
        comments: Vec<(String, Vec<String>)>,
    }
    fn frame(start: &quick_xml::events::BytesStart<'_>) -> Frame {
        let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
        let mut attributes: Vec<String> = start
            .attributes()
            .flatten()
            .map(|a| {
                format!(
                    "{}={}",
                    String::from_utf8_lossy(a.key.as_ref()),
                    String::from_utf8_lossy(&a.value)
                )
            })
            .collect();
        attributes.sort();
        Frame {
            open: format!("<{name} {}>", attributes.join(" ")),
            name,
            body: String::new(),
            comments: Vec::new(),
        }
    }
    let mut shape = Shape {
        comments: Vec::new(),
        forms: HashSet::new(),
    };
    let mut frames: Vec<Frame> = Vec::new();
    let mut reader = Reader::from_str(xml);
    loop {
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(_) => return shape,
        };
        let mut closed: Option<Frame> = None;
        match event {
            Event::Start(start) => frames.push(frame(&start)),
            Event::Empty(start) => closed = Some(frame(&start)),
            Event::End(_) => closed = frames.pop(),
            Event::Text(text) => {
                let raw = String::from_utf8_lossy(&text).into_owned();
                if let Some(top) = frames.last_mut() {
                    if !raw.trim().is_empty() {
                        top.body.push_str(&raw);
                    }
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(top) = frames.last_mut() {
                    top.body
                        .push_str(&format!("&{};", String::from_utf8_lossy(&reference)));
                }
            }
            Event::CData(data) => {
                if let Some(top) = frames.last_mut() {
                    top.body.push_str(&String::from_utf8_lossy(&data));
                }
            }
            Event::Comment(comment) => {
                let text = String::from_utf8_lossy(&comment).into_owned();
                match frames.last_mut() {
                    Some(top) => top.comments.push((text, Vec::new())),
                    None => shape.comments.push((text, Vec::new())),
                }
            }
            Event::Eof => return shape,
            _ => {}
        }
        if let Some(done) = closed {
            let form = format!("{}{}</{}>", done.open, done.body, done.name);
            shape.forms.insert(form.clone());
            match frames.last_mut() {
                Some(parent) => {
                    parent.body.push_str(&form);
                    for (text, mut chain) in done.comments {
                        chain.push(form.clone());
                        parent.comments.push((text, chain));
                    }
                }
                // The root element: its own form is not a condition of its comments.
                None => shape.comments.extend(done.comments),
            }
        }
    }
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
                    let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
                    out.push((format!("<{name}"), at));
                    path.push(name);
                }
                Event::Empty(start) => {
                    let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
                    out.push((format!("<{name}"), at.clone()));
                    out.push(("end".to_owned(), at));
                }
                Event::End(_) => {
                    out.push(("end".to_owned(), at));
                    path.pop();
                }
                Event::Text(text) => {
                    let raw = String::from_utf8_lossy(&text).into_owned();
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
fn the_documents_and_pairs_tested_are_pinned() {
    let computed: Vec<(String, [usize; 4])> = RUN
        .tested
        .iter()
        .map(|(corpus, &counts)| ((*corpus).to_owned(), counts))
        .collect();
    let pinned: Vec<(String, [usize; 4])> = EXPECTED_TESTED
        .iter()
        .map(|&(corpus, counts)| (corpus.to_owned(), counts))
        .collect();
    assert_eq!(
        computed, pinned,
        "documents and pairs tested per fixture set"
    );
}
