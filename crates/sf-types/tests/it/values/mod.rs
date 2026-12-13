//! `busbar_sf_types::values`: one submodule per type.

mod duration_days;
mod features;
#[cfg(feature = "text-pattern")]
mod org_name;
#[cfg(feature = "origin")]
mod origin;
#[cfg(feature = "text-pattern")]
mod username;

/// Whether an ECMA-262 validator (the `jsonschema` crate) matches `text` against `pattern`
/// with at most `max_chars` characters, as a JSON Schema of the type would.
#[cfg(feature = "text-pattern")]
pub(crate) fn schema_accepts(pattern: &str, max_chars: Option<usize>, text: &str) -> bool {
    max_chars.is_none_or(|max| text.chars().count() <= max)
        && crate::record_id::matches_pattern(pattern, text)
}
