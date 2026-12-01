//! Documents built to make a parser do much work, read through the readers that deserialize:
//! [`XmlSerializable::from_metadata_xml`], [`undeclared_elements`] and the functions of
//! `dyn_component`. Each refuses or reads the document in time that does not depend on how
//! many attributes or namespace declarations a tag holds beyond the limits.

use busbar_sf_types::descriptor::{undeclared_elements, ApiVersion, Described};
use busbar_sf_types::document::{DocumentError, Limits};
use busbar_sf_types::dyn_component::parse_component;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::traits::{XmlError, XmlSerializable};
use busbar_sf_types::SUPPORTED_API_VERSIONS;
use std::time::{Duration, Instant};

/// The API version every document here is checked as: the latest.
const LATEST: ApiVersion = SUPPORTED_API_VERSIONS.until();

/// The time within which each read here finishes, in the dev profile. A read of the documents
/// below takes a few milliseconds to a few hundred; the bound is generous so that a loaded
/// machine passes and a read whose work grows with the square of its input does not.
const TIME_BOUND: Duration = Duration::from_secs(10);

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// `count` namespace declarations of distinct prefixes.
fn declarations(count: usize) -> String {
    (0..count)
        .map(|index| format!(" xmlns:p{index}=\"u{index}\""))
        .collect()
}

/// An `ApexClass` whose root declares `count` namespaces and holds `others` elements that the
/// type does not declare, each declaring `count` namespaces.
fn apex_class_declaring_namespaces(count: usize, others: usize) -> String {
    let declarations = declarations(count);
    let other = format!("<other{declarations}/>");
    format!(
        "<ApexClass xmlns=\"{NAMESPACE}\"{declarations}><apiVersion>66.0</apiVersion>{}</ApexClass>",
        other.repeat(others)
    )
}

/// An `ApexClass` holding `depth` undeclared elements inside each other, each declaring `count`
/// namespaces.
fn apex_class_nesting_namespaces(count: usize, depth: usize) -> String {
    let declarations = declarations(count);
    format!(
        "<ApexClass xmlns=\"{NAMESPACE}\">{}{}</ApexClass>",
        format!("<other{declarations}>").repeat(depth),
        "</other>".repeat(depth)
    )
}

/// An `ApexClass` whose root has `count` attributes of distinct names.
fn apex_class_with_attributes(count: usize) -> String {
    let attributes: String = (0..count)
        .map(|index| format!(" attribute{index}=\"v\""))
        .collect();
    format!(
        "<ApexClass xmlns=\"{NAMESPACE}\"{attributes}><apiVersion>66.0</apiVersion></ApexClass>"
    )
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = work();
    (result, start.elapsed())
}

/// Reads `xml` with every reader that deserializes and checks that each finishes within
/// [`TIME_BOUND`] and that each accepts it, or each refuses it.
fn read_everywhere(xml: &str, what: &str) -> [bool; 3] {
    let (from_xml, elapsed) = timed(|| ApexClass::from_metadata_xml(xml));
    assert!(
        elapsed < TIME_BOUND,
        "from_metadata_xml, {what}: {elapsed:?}"
    );
    let (undeclared, elapsed) = timed(|| undeclared_elements(ApexClass::DESCRIPTOR, LATEST, xml));
    assert!(
        elapsed < TIME_BOUND,
        "undeclared_elements, {what}: {elapsed:?}"
    );
    let (dynamic, elapsed) = timed(|| parse_component("ApexClass", xml));
    assert!(elapsed < TIME_BOUND, "parse_component, {what}: {elapsed:?}");
    [from_xml.is_ok(), undeclared.is_ok(), dynamic.is_ok()]
}

/// The limit of a refusal that names the attribute limit, if `error` is one.
fn attribute_limit(error: &XmlError) -> Option<usize> {
    let XmlError::Deserialize(source) = error else {
        return None;
    };
    let document = source.downcast_ref::<DocumentError>()?;
    match document {
        DocumentError::TooManyAttributes { limit } => Some(*limit),
        _ => None,
    }
}

#[test]
fn a_root_with_the_most_attributes_the_limits_allow_is_read_everywhere() {
    let limit = Limits::DEFAULT.max_attributes();
    // The root has the namespace declaration and `limit - 1` others.
    let xml = apex_class_with_attributes(limit - 1);
    assert_eq!(read_everywhere(&xml, "the most attributes"), [true; 3]);
}

#[test]
fn a_root_with_far_more_attributes_than_the_limit_is_refused_everywhere() {
    let xml = apex_class_with_attributes(1_000_000);
    assert_eq!(read_everywhere(&xml, "a million attributes"), [false; 3]);
    let error = ApexClass::from_metadata_xml(&xml).expect_err("refused");
    assert_eq!(
        attribute_limit(&error),
        Some(Limits::DEFAULT.max_attributes()),
        "{error}"
    );
}

#[test]
fn a_root_with_the_most_namespace_declarations_the_limits_allow_is_read_everywhere() {
    let xml = apex_class_declaring_namespaces(Limits::DEFAULT.max_attributes() - 1, 0);
    assert_eq!(read_everywhere(&xml, "the most declarations"), [true; 3]);
}

#[test]
fn a_root_with_more_namespace_declarations_than_the_limit_is_refused_everywhere() {
    let xml = apex_class_declaring_namespaces(Limits::DEFAULT.max_attributes() + 1, 0);
    assert_eq!(read_everywhere(&xml, "one declaration over"), [false; 3]);
}

#[test]
fn sibling_elements_that_each_declare_the_most_namespaces_are_read_everywhere() {
    let xml = apex_class_declaring_namespaces(Limits::DEFAULT.max_attributes() - 1, 10_000);
    assert_eq!(read_everywhere(&xml, "sibling elements"), [true; 3]);
}

#[test]
fn nested_elements_that_each_declare_the_most_namespaces_are_read_everywhere() {
    let xml = apex_class_nesting_namespaces(
        Limits::DEFAULT.max_attributes(),
        Limits::DEFAULT.max_depth() - 1,
    );
    assert_eq!(read_everywhere(&xml, "nested elements"), [true; 3]);
}

#[test]
fn elements_nested_one_deeper_than_the_limit_are_refused_everywhere() {
    let xml = apex_class_nesting_namespaces(
        Limits::DEFAULT.max_attributes(),
        Limits::DEFAULT.max_depth(),
    );
    assert_eq!(read_everywhere(&xml, "one level too deep"), [false; 3]);
}
