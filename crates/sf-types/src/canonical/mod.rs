//! The canonical form of a metadata document read against its type, and its BLAKE3 digests.
//!
//! Two copies of one component can be written differently: their elements in another order,
//! with other white space, comments, namespace prefixes, entity references or CDATA sections.
//! [`digest`] reads a [`Document`] against the [`TypeDescriptor`] of its type and returns
//! [`Digests`] that two such copies share, and [`Digests::compare`] says whether two documents
//! are the same, different, or the same but for an order that no source says is meaningful.
//!
//! # The canonical form
//!
//! - The elements of a type are held by wire name, so their order in the document does not
//!   count. The elements of one name are one field, even with other elements between them.
//! - The items of a list are held by its [`ListSemantics`]: a [`Set`](crate::descriptor::ListSemantics::Set) is
//!   sorted by its keys, and two items with the same keys are a [`Problem`]; an
//!   [`Ordered`](crate::descriptor::ListSemantics::Ordered) list keeps document order; and an
//!   [`Unclassified`](crate::descriptor::ListSemantics::Unclassified) list keeps document order in
//!   [`Digests::ordered`] and is sorted in [`Digests::order_free`].
//! - Text is compared exactly as decoded: a CDATA section and its escaped text are one text,
//!   but nothing is trimmed or folded. A scalar is normalised only where its XML Schema
//!   datatype makes two lexical forms one value: `true` and `1` of `xsd:boolean`, the sign and
//!   leading zeros of `xsd:int` and `xsd:long`, the sign, leading and trailing zeros and
//!   exponent of `xsd:double`, and the white space at the ends of each of these and of a date
//!   or time. An enum's value is compared exactly.
//! - An element that is absent and one that is empty differ.
//! - `xsi:type`, `xsi:nil`, the attributes a type declares and the namespace of the root
//!   element, which every element must be in, are part of the form; the prefixes the
//!   namespaces are bound to, comments, processing instructions, the XML declaration and the
//!   white space between elements are not.
//!
//! A document that does not hold together with its type has no canonical form: an element or
//! attribute the type does not declare, a value not valid for its field, or any other
//! [`ProblemKind`] is an [`Error`] that lists every problem, by path.
//!
//! # Comparing digests made apart
//!
//! The form is read from the facts of the type's descriptors, such as each list's
//! [`ListSemantics`], and from the [`Options`]. A build of this crate that states a fact
//! differently, or other options, gives the same document other digests. [`Digests::basis`]
//! is the digest of those facts and options: [`Digests::compare`] returns
//! [`Comparison::DifferentBasis`] for two documents read differently, and a store of digests
//! made by several builds keeps the basis of each and compares only within one basis.
//!
//! The canonical form is versioned by [`VERSION`], which every [`Digest`] states. The text
//! [`write()`] returns is for reading while debugging; its layout is not part of the version.
//!
//! # Examples
//!
//! ```
//! # #[cfg(feature = "automation")] {
//! use busbar_sf_types::canonical::{self, Comparison, Options};
//! use busbar_sf_types::descriptor::Described;
//! use busbar_sf_types::document::Document;
//! use busbar_sf_types::metadata::automation::Workflow;
//!
//! let written = Document::parse(
//!     r#"<Workflow xmlns="http://soap.sforce.com/2006/04/metadata">
//!     <alerts><fullName>B</fullName><description>Second</description></alerts>
//!     <alerts><fullName>A</fullName><description>First</description></alerts>
//! </Workflow>"#,
//! )?;
//! let rewritten = Document::parse(
//!     r#"<?xml version="1.0" encoding="UTF-8"?>
//! <md:Workflow xmlns:md="http://soap.sforce.com/2006/04/metadata"><!-- sorted -->
//!     <md:alerts><md:description><![CDATA[First]]></md:description><md:fullName>A</md:fullName></md:alerts>
//!     <md:alerts><md:fullName>B</md:fullName><md:description>Second</md:description></md:alerts>
//! </md:Workflow>"#,
//! )?;
//!
//! let options = Options::new();
//! let a = canonical::digest(&written, Workflow::DESCRIPTOR, &options)?;
//! let b = canonical::digest(&rewritten, Workflow::DESCRIPTOR, &options)?;
//! assert_eq!(a.compare(&b), Comparison::Same);
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! [`ListSemantics`]: crate::descriptor::ListSemantics
//! [`TypeDescriptor`]: crate::descriptor::TypeDescriptor

mod basis;
mod digest;
mod error;
mod options;
mod scalar;
mod walk;

pub use basis::basis;
pub use digest::{Comparison, Digest, Digests, ParseDigestError, UnclassifiedList};
pub use error::{Error, Problem, ProblemKind};
pub use options::{Normalizer, Options, OptionsError};

use crate::descriptor::{FieldTarget, TypeDescriptor, TypeKind};
use crate::document::Document;
use walk::{At, Form, Lists, Walk};

/// The version of the canonical form. A change to what the form holds or how it is hashed
/// is a new version, and every [`Digest`] states the version that made it.
pub const VERSION: u32 = 1;

/// The key-derivation context of [`Digests::ordered`].
const CONTEXT_ORDERED: &str = "busbar-sf-types 2026-12-08 canonical form v1 ordered";
/// The key-derivation context of [`Digests::order_free`].
const CONTEXT_ORDER_FREE: &str = "busbar-sf-types 2026-12-08 canonical form v1 order-free";
/// The key-derivation context of the items of one unclassified list.
const CONTEXT_LIST_ITEMS: &str = "busbar-sf-types 2026-12-08 canonical form v1 list items";
/// The key-derivation context of [`UnclassifiedList::ordered`].
const CONTEXT_LIST_ORDERED: &str = "busbar-sf-types 2026-12-08 canonical form v1 list ordered";
/// The key-derivation context of [`UnclassifiedList::order_free`].
const CONTEXT_LIST_ORDER_FREE: &str =
    "busbar-sf-types 2026-12-08 canonical form v1 list order-free";

/// Returns the digests of `document` read as `descriptor`.
///
/// # Errors
///
/// Returns [`Error`] with every [`Problem`] of the document: the root element not named for
/// the type, an element or attribute the type does not declare, a value not valid for its
/// field, and the others [`ProblemKind`] lists.
pub fn digest(
    document: &Document,
    descriptor: &'static TypeDescriptor,
    options: &Options,
) -> Result<Digests, Error> {
    let (header, form, lists) = read(document, descriptor, options)?;
    Ok(finish(basis(descriptor, options), &header, &form, lists))
}

/// Returns the canonical text of `document` read as `descriptor`, with each unclassified list
/// in document order: the text [`Digests::ordered`] is the digest of.
///
/// The text is for reading while debugging. Its layout may change without a new
/// [`VERSION`]; compare digests, not this text.
///
/// # Errors
///
/// Returns [`Error`] as [`digest`] does.
pub fn write(
    document: &Document,
    descriptor: &'static TypeDescriptor,
    options: &Options,
) -> Result<String, Error> {
    let (header, form, _) = read(document, descriptor, options)?;
    Ok(header + &form.ordered)
}

/// Returns the digests of each element `field` of `document`, read as `descriptor`, each as a
/// component of its own: the item type of `field` is its type, so a child component held in
/// its parent's document has the digests of the same component written as a document of its
/// own. The digests are in document order.
///
/// Each child's [`Error`] is its own; a problem elsewhere in the parent is not reported.
///
/// # Errors
///
/// Returns [`Error`] when the root element is not named for the type, or when `field` is not
/// a field of the type that holds a named type with fields.
pub fn digest_children(
    document: &Document,
    descriptor: &'static TypeDescriptor,
    field: &str,
    options: &Options,
) -> Result<Vec<Result<Digests, Error>>, Error> {
    let name = named(descriptor)?;
    let mut problems = Vec::new();
    let root = document.root_element();
    if document.root_local_name() != name {
        problems.push(Problem {
            path: name.to_owned(),
            kind: ProblemKind::RootName,
        });
    }
    let item = descriptor
        .field(field)
        .filter(|declared| !declared.is_attribute())
        .and_then(|declared| match declared.target() {
            FieldTarget::Type(target) => Some(target.get()),
            FieldTarget::Scalar(_) | FieldTarget::Untyped => None,
        })
        .filter(|target| target.kind() != TypeKind::Enum && target.salesforce_name().is_some());
    let Some(item) = item else {
        problems.push(Problem {
            path: format!("{name}/{field}"),
            kind: ProblemKind::NotComponents,
        });
        return Err(Error { problems });
    };
    let mut outer = Walk::new(options);
    outer.enter(root, &At::root(name), true);
    problems.append(&mut outer.problems);
    if !problems.is_empty() {
        return Err(Error { problems });
    }
    let item_name = named(item)?;
    let item_basis = basis(item, options);
    let item_header = header(item_name, &outer.namespace, options);
    let children = Walk::children_named(root, field)
        .into_iter()
        .map(|child| {
            let mut walk = outer.fork();
            let at = At::root(item_name);
            let form = walk.component(child, item, &at);
            match form {
                Some(form) if walk.problems.is_empty() => {
                    Ok(finish(item_basis, &item_header, &form, walk.lists))
                }
                _ => Err(Error {
                    problems: walk.problems,
                }),
            }
        })
        .collect();
    Ok(children)
}

/// Returns the wire name of each element of a document of the type `descriptor` that the
/// registry of source-deploy-retrieve says holds a child type, such as `fields` and
/// `listViews` of `CustomObject` or `labels` of `CustomLabels`: the names
/// [`Options::leave_out`] takes to give a parent a form without its children.
///
/// The name is the child type's `xmlElementName`, or its `directoryName` where it has none,
/// as the library writes it. The list is empty for a type the registry gives no child types.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "automation")] {
/// use busbar_sf_types::canonical::child_element_names;
/// use busbar_sf_types::descriptor::Described;
/// use busbar_sf_types::metadata::automation::Workflow;
///
/// let names = child_element_names(Workflow::DESCRIPTOR);
/// assert!(names.contains(&"alerts") && names.contains(&"rules"));
/// # }
/// ```
#[cfg(feature = "registry")]
#[must_use]
pub fn child_element_names(descriptor: &TypeDescriptor) -> Vec<&'static str> {
    crate::registry::type_of(descriptor)
        .map(|registered| {
            registered
                .children()
                .iter()
                .map(|child| {
                    child
                        .xml_element_name()
                        .unwrap_or_else(|| child.directory_name())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn named(descriptor: &TypeDescriptor) -> Result<&'static str, Error> {
    descriptor.salesforce_name().ok_or_else(|| Error {
        problems: vec![Problem {
            path: descriptor.rust_name().to_owned(),
            kind: ProblemKind::UnnamedType,
        }],
    })
}

/// The first lines of every canonical text: the version, the type, the namespace of the root
/// element, and the elements the options leave out.
fn header(name: &str, namespace: &str, options: &Options) -> String {
    let mut out = format!("canonical form v{VERSION}\ntype ");
    scalar::quote(&mut out, name);
    out.push_str("\nnamespace ");
    scalar::quote(&mut out, namespace);
    let mut left_out: Vec<String> = options
        .left_out
        .iter()
        .map(|(owner, field)| format!("{}::{}.{field}", owner.module(), owner.rust_name()))
        .collect();
    left_out.sort_unstable();
    out.push_str("\nleft out [");
    for name in left_out {
        scalar::quote(&mut out, &name);
        out.push(',');
    }
    out.push_str("]\n");
    out
}

fn read(
    document: &Document,
    descriptor: &'static TypeDescriptor,
    options: &Options,
) -> Result<(String, Form, Lists), Error> {
    let name = named(descriptor)?;
    let mut walk = Walk::new(options);
    let at = At::root(name);
    if document.root_local_name() != name {
        walk.problems.push(Problem {
            path: name.to_owned(),
            kind: ProblemKind::RootName,
        });
    }
    let form = walk.root(document.root_element(), descriptor, &at);
    match form {
        Some(form) if walk.problems.is_empty() => {
            Ok((header(name, &walk.namespace, options), form, walk.lists))
        }
        _ => Err(Error {
            problems: walk.problems,
        }),
    }
}

/// Returns the digest of `items` in order, each with its length, under `context`.
fn hash_items(context: &str, items: &[&str]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key(context);
    for item in items {
        hasher.update(&(item.len() as u64).to_le_bytes());
        hasher.update(item.as_bytes());
    }
    *hasher.finalize().as_bytes()
}

fn finish(basis: Digest, header: &str, form: &Form, lists: Lists) -> Digests {
    let whole = |context: &str, text: &str| {
        let mut hasher = blake3::Hasher::new_derive_key(context);
        hasher.update(header.as_bytes());
        hasher.update(text.as_bytes());
        Digest::new(*hasher.finalize().as_bytes())
    };
    let unclassified = lists
        .into_iter()
        .map(|(path, occurrences)| {
            let mut pairs: Vec<[u8; 64]> = occurrences
                .iter()
                .map(|(in_order, sorted)| {
                    let mut pair = [0_u8; 64];
                    pair[..32].copy_from_slice(sorted);
                    pair[32..].copy_from_slice(in_order);
                    pair
                })
                .collect();
            pairs.sort_unstable();
            let mut frees: Vec<[u8; 32]> = occurrences.iter().map(|(_, sorted)| *sorted).collect();
            frees.sort_unstable();
            let mut ordered = blake3::Hasher::new_derive_key(CONTEXT_LIST_ORDERED);
            for pair in &pairs {
                ordered.update(pair);
            }
            let mut order_free = blake3::Hasher::new_derive_key(CONTEXT_LIST_ORDER_FREE);
            for free in &frees {
                order_free.update(free);
            }
            UnclassifiedList {
                path,
                lists: occurrences.len(),
                ordered: Digest::new(*ordered.finalize().as_bytes()),
                order_free: Digest::new(*order_free.finalize().as_bytes()),
            }
        })
        .collect();
    Digests {
        basis,
        ordered: whole(CONTEXT_ORDERED, &form.ordered),
        order_free: whole(CONTEXT_ORDER_FREE, form.free()),
        unclassified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_context_names_the_version_and_is_distinct() {
        let contexts = [
            CONTEXT_ORDERED,
            CONTEXT_ORDER_FREE,
            CONTEXT_LIST_ITEMS,
            CONTEXT_LIST_ORDERED,
            CONTEXT_LIST_ORDER_FREE,
        ];
        let version = format!("canonical form v{VERSION} ");
        for context in contexts {
            assert!(context.contains(&version), "{context}");
        }
        let distinct: std::collections::BTreeSet<_> = contexts.iter().collect();
        assert_eq!(distinct.len(), contexts.len());
        let digest = Digest::new([0; 32]).to_string();
        assert!(digest.starts_with(&format!("sf-canonical-v{VERSION}:blake3:")));
    }
}
