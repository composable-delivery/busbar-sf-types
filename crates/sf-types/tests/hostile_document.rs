//! Documents built to make a parser do much work, read through [`Document::parse`] and
//! [`Document::parse_within`]: how long a bounded read takes, and that a bound refuses a document
//! before the work grows with the size of what it refuses.

use busbar_sf_types::document::{Document, DocumentError, Limits};
use std::time::{Duration, Instant};

/// The time within which each read here finishes, in the dev profile. A read of the documents
/// below takes a few milliseconds; the bound is generous so that a loaded machine passes and a
/// read whose work grows with the square of its input does not.
const TIME_BOUND: Duration = Duration::from_secs(8);

/// An empty element named `root` with `count` attributes of distinct names.
fn element_with_attributes(count: usize) -> String {
    let attributes: String = (0..count)
        .map(|index| format!(" attribute{index}=\"v\""))
        .collect();
    format!("<root{attributes}/>")
}

/// `count` namespace declarations of distinct prefixes.
fn declarations(count: usize) -> String {
    (0..count)
        .map(|index| format!(" xmlns:p{index}=\"u{index}\""))
        .collect()
}

/// An element with `count` namespace declarations of distinct prefixes, and `children` empty
/// elements inside it that each declare `count` namespaces as well.
fn declaring_namespaces(count: usize, children: usize) -> String {
    let declarations = declarations(count);
    let child = format!("<child{declarations}/>");
    format!("<root{declarations}>{}</root>", child.repeat(children))
}

/// `depth` elements inside each other, each declaring `count` namespaces.
fn nested_declaring_namespaces(count: usize, depth: usize) -> String {
    let declarations = declarations(count);
    format!(
        "{}{}",
        format!("<n{declarations}>").repeat(depth),
        "</n>".repeat(depth)
    )
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = work();
    (result, start.elapsed())
}

#[test]
fn an_element_with_the_most_attributes_the_limits_allow_is_read_quickly() {
    let limit = Limits::DEFAULT.max_attributes();
    let xml = element_with_attributes(limit);
    let (parsed, elapsed) = timed(|| Document::parse(&xml));
    assert!(parsed.is_ok(), "{limit} attributes: {parsed:?}");
    assert!(elapsed < TIME_BOUND, "{limit} attributes took {elapsed:?}");
}

#[test]
fn an_element_with_far_more_attributes_than_the_limit_is_refused_quickly() {
    let limit = Limits::DEFAULT.max_attributes();
    let xml = element_with_attributes(1_000_000);
    let (parsed, elapsed) = timed(|| Document::parse(&xml));
    assert_eq!(
        parsed.err(),
        Some(DocumentError::TooManyAttributes { limit }),
        "one million attributes"
    );
    assert!(
        elapsed < TIME_BOUND,
        "one million attributes took {elapsed:?}"
    );
}

#[test]
fn many_attributes_are_read_in_time_that_does_not_grow_with_the_square_of_their_number() {
    let count = 60_000;
    let limits = Limits::DEFAULT.with_max_attributes(count);
    let xml = element_with_attributes(count);
    let (parsed, elapsed) = timed(|| Document::parse_within(&xml, &limits));
    assert!(parsed.is_ok(), "{count} attributes: {parsed:?}");
    assert!(elapsed < TIME_BOUND, "{count} attributes took {elapsed:?}");
}

#[test]
fn an_element_with_the_most_namespace_declarations_the_limits_allow_is_read_quickly() {
    let limit = Limits::DEFAULT.max_attributes();
    let xml = declaring_namespaces(limit, 0);
    let (parsed, elapsed) = timed(|| Document::parse(&xml));
    assert!(parsed.is_ok(), "{limit} declarations: {parsed:?}");
    assert!(
        elapsed < TIME_BOUND,
        "{limit} declarations took {elapsed:?}"
    );
}

#[test]
fn more_namespace_declarations_than_the_attribute_limit_are_refused() {
    let limit = Limits::DEFAULT.max_attributes();
    let xml = declaring_namespaces(limit + 1, 0);
    assert_eq!(
        Document::parse(&xml).err(),
        Some(DocumentError::TooManyAttributes { limit })
    );
}

#[test]
fn sibling_elements_that_each_declare_the_most_namespaces_are_read_quickly() {
    let count = Limits::DEFAULT.max_attributes();
    let children = 10_000;
    let xml = declaring_namespaces(count, children);
    let (parsed, elapsed) = timed(|| Document::parse(&xml));
    assert!(
        parsed.is_ok(),
        "{children} elements of {count} declarations: {parsed:?}"
    );
    assert!(
        elapsed < TIME_BOUND,
        "{children} elements of {count} declarations took {elapsed:?}"
    );
}

#[test]
fn nested_elements_that_each_declare_the_most_namespaces_are_read_quickly() {
    let count = Limits::DEFAULT.max_attributes();
    let depth = Limits::DEFAULT.max_depth();
    let xml = nested_declaring_namespaces(count, depth);
    let (parsed, elapsed) = timed(|| Document::parse(&xml));
    assert!(
        parsed.is_ok(),
        "{depth} levels of {count} declarations: {parsed:?}"
    );
    assert!(
        elapsed < TIME_BOUND,
        "{depth} levels of {count} declarations took {elapsed:?}"
    );
}
