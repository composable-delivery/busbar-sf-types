//! The messages of the errors that hold what a check of a document found:
//! [`XmlError`](crate::traits::XmlError) and the `ParseComponentError` of the `dyn-component`
//! feature write the same text for their variants of the same name.
//!
//! A message is a fixed sentence and element paths. It holds no text of an element.

use super::at::Reported;
use super::{NilRequiredElement, UndeclaredElement, UndeclaredValue};
use std::fmt;

/// How many paths a message lists.
const DISPLAYED: usize = 10;

/// Writes the message for a document that holds `elements`, which its type does not declare.
pub(crate) fn undeclared_elements(
    elements: &[UndeclaredElement],
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    f.write_str("the document holds elements or attributes the type does not declare")?;
    let found = elements.iter().map(|e| (e.path(), Some(&e.reported)));
    write_found(f, ": ", found)
}

/// Writes the message for a document that holds `values`, which the enums of their fields do
/// not declare.
pub(crate) fn undeclared_values(
    values: &[UndeclaredValue],
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    f.write_str("the document holds enum values the type does not declare")?;
    let found = values.iter().map(|v| (v.path(), Some(&v.reported)));
    write_found(f, ", in: ", found)
}

/// Writes the message for a document that holds `elements`, which state `xsi:nil` in a field
/// that needs a value.
pub(crate) fn nil_required(
    elements: &[NilRequiredElement],
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    f.write_str("the document states xsi:nil for elements the type requires a value of")?;
    write_found(f, ": ", elements.iter().map(|e| (e.path(), None)))
}

/// Writes the version `found` was checked as, when it is stated, then `before_paths`, the
/// first [`DISPLAYED`] of `found`, separated by commas, and how many more there are. `found`
/// gives the path of each and what is reported of it, if anything is.
fn write_found<'a>(
    f: &mut fmt::Formatter<'_>,
    before_paths: &str,
    found: impl ExactSizeIterator<Item = (&'a str, Option<&'a Reported>)>,
) -> fmt::Result {
    let more = found.len().saturating_sub(DISPLAYED);
    for (index, (path, reported)) in found.take(DISPLAYED).enumerate() {
        if index == 0 {
            if let Some(reported) = reported {
                reported.write_version(f)?;
            }
            f.write_str(before_paths)?;
        } else {
            f.write_str(", ")?;
        }
        f.write_str(path)?;
        if let Some(reported) = reported {
            reported.write_declared_in(f)?;
        }
    }
    if more > 0 {
        write!(f, " and {more} more")?;
    }
    Ok(())
}
