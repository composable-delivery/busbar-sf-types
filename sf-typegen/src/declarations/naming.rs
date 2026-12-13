//! Rust names for TypeScript names: every function returns a valid Rust identifier for any
//! input, a keyword written raw (`r#type`) or, where Rust has no raw form, with a `_` suffix.

use convert_case::{Case, Casing};

/// Rust's keywords, strict and reserved, in the 2021 edition.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl", "in",
    "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Keywords that have no raw identifier form.
const NOT_RAW: &[&str] = &["crate", "self", "Self", "super"];

/// `text` with every character that cannot appear in an identifier replaced by `_`, `(` and
/// `)` dropped, and a `_` prefix when it would start with a digit or be empty.
fn identifier_chars(text: &str) -> String {
    let mut out: String = text
        .chars()
        .filter(|c| !matches!(c, '(' | ')'))
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) || out == "_" {
        out.insert(0, '_');
    }
    out
}

/// `name` as written, made a valid identifier, with a keyword written raw.
fn with_keywords(name: String) -> String {
    if NOT_RAW.contains(&name.as_str()) {
        format!("{name}_")
    } else if KEYWORDS.contains(&name.as_str()) {
        format!("r#{name}")
    } else {
        name
    }
}

/// The Rust name of a type declared as `name`: the name itself, made an identifier.
pub(crate) fn type_ident_name(name: &str) -> String {
    with_keywords(identifier_chars(name))
}

/// The Rust name of a field already in snake case.
pub(crate) fn field_ident_name(snake: &str) -> String {
    with_keywords(identifier_chars(snake))
}

/// The Rust name of the enum variant for the string literal `value`, in upper camel case:
/// each run of identifier characters between separators starts with a capital letter and keeps
/// the case of the rest (`delete-only` -> `DeleteOnly`, `LA_Chat` -> `LAChat`, `ios` -> `Ios`).
pub(crate) fn variant_ident_name(value: &str) -> String {
    if value.is_empty() {
        return "Empty".to_owned();
    }
    if !value.chars().any(|c| c.is_ascii_alphanumeric()) {
        return "Symbol".to_owned();
    }
    let mut name: String = identifier_chars(value)
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect();
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    if name == "Self" {
        "SelfValue".to_owned()
    } else {
        with_keywords(name)
    }
}

/// `name` in snake case (`startDate` -> `start_date`).
pub(crate) fn snake_case(name: &str) -> String {
    name.to_case(Case::Snake)
}

/// `name` in Pascal case (`settings` -> `Settings`).
pub(super) fn pascal_case(name: &str) -> String {
    name.to_case(Case::Pascal)
}

/// `name` in camel case (`AccountSettings` -> `accountSettings`).
pub(super) fn camel_case(name: &str) -> String {
    name.to_case(Case::Camel)
}

/// `name` in screaming snake case (`ApexTrigger` -> `APEX_TRIGGER`).
pub(crate) fn screaming_snake_case(name: &str) -> String {
    name.trim_start_matches("r#").to_case(Case::UpperSnake)
}
