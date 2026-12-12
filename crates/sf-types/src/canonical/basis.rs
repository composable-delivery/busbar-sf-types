//! The basis of a document's digests: what they depend on besides the document.
//!
//! The canonical form of a document is read from the facts of its type's descriptors and
//! from the [`Options`]. Two builds of this crate that state a fact differently, such as a
//! list one build leaves [unclassified](ListSemantics::Unclassified) and the other knows to be
//! a set, give one document two digests. The basis is the digest of those facts and options,
//! so digests are compared only where their bases are equal.

use super::digest::Digest;
use super::options::Options;
use super::scalar::quote;
use super::VERSION;
use crate::descriptor::{
    catalog, FieldTarget, ListSemantics, Multiplicity, ScalarKind, TypeDescriptor, TypeKind,
};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};

/// The key-derivation context of the facts of the types a document of one type can hold.
const CONTEXT_TYPES: &str = "busbar-sf-types 2026-12-08 canonical form v1 basis types";
/// The key-derivation context of [`Digests::basis`](super::Digests::basis).
const CONTEXT_BASIS: &str = "busbar-sf-types 2026-12-08 canonical form v1 basis";

/// A generated type, by its module and its Rust name.
type TypeKey = (&'static str, &'static str);

fn key(descriptor: &TypeDescriptor) -> TypeKey {
    (descriptor.module(), descriptor.rust_name())
}

/// Returns the basis of the digests of a document of the type `descriptor` read with
/// `options`: the digest of the version of the canonical form, of the facts the form is read
/// from, and of the options.
///
/// The facts are those of `descriptor`, of every type a field of it can hold, and of every
/// enabled type that extends one of them, which an `xsi:type` can name. For each type they
/// are its names and, for each field, the wire name, the
/// [`Multiplicity`], what the field holds and the [`ListSemantics`]. The values an enum
/// declares are not part of the basis: a value a build does not declare makes the document an
/// [`Error`](super::Error) there, never another digest.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "automation")] {
/// use busbar_sf_types::canonical::{self, Options};
/// use busbar_sf_types::descriptor::Described;
/// use busbar_sf_types::metadata::automation::Workflow;
///
/// let plain = canonical::basis(Workflow::DESCRIPTOR, &Options::new());
/// let without_alerts = Options::new().leave_out(Workflow::DESCRIPTOR, "alerts")?;
/// assert_eq!(plain, canonical::basis(Workflow::DESCRIPTOR, &Options::new()));
/// assert_ne!(plain, canonical::basis(Workflow::DESCRIPTOR, &without_alerts));
/// # }
/// # Ok::<(), busbar_sf_types::canonical::OptionsError>(())
/// ```
#[must_use]
pub fn basis(descriptor: &'static TypeDescriptor, options: &Options) -> Digest {
    let mut hasher = blake3::Hasher::new_derive_key(CONTEXT_BASIS);
    hasher.update(&types_digest(descriptor));
    hasher.update(options_text(options).as_bytes());
    Digest::new(*hasher.finalize().as_bytes())
}

/// Returns the digest of the facts of the types a document of the type `descriptor` can hold.
/// The facts are static, so each type's digest is made once.
fn types_digest(descriptor: &'static TypeDescriptor) -> [u8; 32] {
    static MADE: OnceLock<Mutex<BTreeMap<TypeKey, [u8; 32]>>> = OnceLock::new();
    let made = MADE.get_or_init(Mutex::default);
    if let Some(digest) = made.lock().expect("lock poisoned").get(&key(descriptor)) {
        return *digest;
    }
    let mut hasher = blake3::Hasher::new_derive_key(CONTEXT_TYPES);
    hasher.update(types_text(descriptor).as_bytes());
    let digest = *hasher.finalize().as_bytes();
    made.lock()
        .expect("lock poisoned")
        .insert(key(descriptor), digest);
    digest
}

/// Returns the types a document of the type `root` can hold, by key: `root`, the type of
/// every field of a type in the result, and every type of the catalog that extends one.
fn reachable(root: &'static TypeDescriptor) -> BTreeMap<TypeKey, &'static TypeDescriptor> {
    let mut found = BTreeMap::new();
    let mut waiting = vec![root];
    loop {
        while let Some(descriptor) = waiting.pop() {
            if found.insert(key(descriptor), descriptor).is_none() {
                waiting.extend(descriptor.field_types());
            }
        }
        let extending = catalog().types().iter().copied().filter(|candidate| {
            !found.contains_key(&key(candidate)) && has_base_in(candidate, &found)
        });
        waiting.extend(extending);
        if waiting.is_empty() {
            return found;
        }
    }
}

/// Whether a base of `descriptor`, direct or through the bases' own bases, is in `found`.
fn has_base_in(
    descriptor: &TypeDescriptor,
    found: &BTreeMap<TypeKey, &'static TypeDescriptor>,
) -> bool {
    descriptor.bases().iter().any(|base| {
        let base = base.get();
        found.contains_key(&key(base)) || has_base_in(base, found)
    })
}

/// Writes the facts of every type [`reachable`] from `root`, in the order of their keys.
fn types_text(root: &'static TypeDescriptor) -> String {
    let mut out = format!("canonical form v{VERSION}\nroot ");
    quote(&mut out, root.module());
    quote(&mut out, root.rust_name());
    out.push('\n');
    for ((module, rust_name), descriptor) in reachable(root) {
        out.push_str("type ");
        quote(&mut out, module);
        quote(&mut out, rust_name);
        quote(&mut out, descriptor.salesforce_name().unwrap_or_default());
        out.push_str(if descriptor.kind() == TypeKind::Enum {
            " enum\n"
        } else {
            " struct\n"
        });
        for field in descriptor.fields() {
            out.push_str("  ");
            quote(&mut out, field.wire_name());
            out.push_str(match field.multiplicity() {
                Multiplicity::One => " one ",
                Multiplicity::List => " list ",
                Multiplicity::Map => " map ",
            });
            match field.target() {
                FieldTarget::Type(target) => {
                    let target = target.get();
                    out.push_str("type ");
                    quote(&mut out, target.module());
                    quote(&mut out, target.rust_name());
                }
                FieldTarget::Scalar(kind) => out.push_str(match kind {
                    ScalarKind::String => "string",
                    ScalarKind::Boolean => "boolean",
                    ScalarKind::Number => "number",
                    ScalarKind::Int => "int",
                    ScalarKind::Long => "long",
                    ScalarKind::Decimal => "decimal",
                    ScalarKind::TemporalValue => "temporal",
                    ScalarKind::XsiValue => "xsi",
                }),
                FieldTarget::Untyped => out.push_str("untyped"),
            }
            match field.list_semantics() {
                None => {}
                Some(ListSemantics::Unclassified) => out.push_str(" unclassified"),
                Some(ListSemantics::Ordered) => out.push_str(" ordered"),
                Some(ListSemantics::Set { keys }) => {
                    out.push_str(" set ");
                    for key in keys {
                        quote(&mut out, key);
                    }
                }
            }
            out.push('\n');
        }
    }
    out
}

/// Writes the options: each element left out and each field substituted with the tag of its
/// normaliser, in the order of their names.
fn options_text(options: &Options) -> String {
    let named = |owner: &TypeDescriptor, field: &str| {
        let mut name = String::new();
        quote(&mut name, owner.module());
        quote(&mut name, owner.rust_name());
        quote(&mut name, field);
        name
    };
    let mut lines: Vec<String> = options
        .left_out
        .iter()
        .map(|(owner, field)| format!("leave out {}", named(owner, field)))
        .collect();
    lines.extend(options.substitutions.iter().map(|substitution| {
        let mut line = format!(
            "substitute {} ",
            named(substitution.owner, substitution.field)
        );
        quote(&mut line, substitution.normalizer.tag());
        line
    }));
    lines.sort_unstable();
    let mut out = String::new();
    for line in lines {
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{line}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::descriptor::{FieldDescriptor, Presence};

    static ITEM: TypeDescriptor = TypeDescriptor::new(
        "Item",
        Some("Item"),
        TypeKind::NestedValue,
        "tests",
        "common",
    )
    .with_fields(&[FieldDescriptor::new(
        "name",
        "name",
        Presence::Required,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    )]);

    static UNCLASSIFIED: TypeDescriptor = TypeDescriptor::new(
        "Holder",
        Some("Holder"),
        TypeKind::NestedValue,
        "tests",
        "common",
    )
    .with_fields(&[FieldDescriptor::new(
        "items",
        "items",
        Presence::Optional,
        Multiplicity::List,
        FieldTarget::Type(crate::descriptor::TypeRef::new(&ITEM)),
    )]);

    static SET: TypeDescriptor = TypeDescriptor::new(
        "Holder",
        Some("Holder"),
        TypeKind::NestedValue,
        "tests",
        "common",
    )
    .with_fields(&[FieldDescriptor::new(
        "items",
        "items",
        Presence::Optional,
        Multiplicity::List,
        FieldTarget::Type(crate::descriptor::TypeRef::new(&ITEM)),
    )
    .with_list_semantics(ListSemantics::Set { keys: &["name"] })]);

    #[test]
    fn the_facts_of_a_type_name_every_type_its_fields_hold() {
        let text = types_text(&UNCLASSIFIED);
        assert!(text.contains("type \"tests\"\"Holder\"\"Holder\" struct\n"));
        assert!(text.contains("  \"items\" list type \"tests\"\"Item\" unclassified\n"));
        assert!(text.contains("type \"tests\"\"Item\"\"Item\" struct\n"));
        assert!(text.contains("  \"name\" one string\n"));
    }

    #[test]
    fn a_list_stated_differently_is_another_text() {
        let set = types_text(&SET);
        assert!(set.contains("  \"items\" list type \"tests\"\"Item\" set \"name\"\n"));
        assert_ne!(set, types_text(&UNCLASSIFIED));
    }
}
