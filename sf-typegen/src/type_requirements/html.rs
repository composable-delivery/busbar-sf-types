//! Reading attributes and character references out of HTML text.

use std::borrow::Cow;

/// What [`find_attribute`] found.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Attribute<'t> {
    /// The text has no such attribute.
    Absent,
    /// The attribute starts, and its value is not closed by a quotation mark.
    Unclosed,
    /// The value, as written.
    Value(&'t str),
}

/// Returns the first attribute `name` in `text`, a start tag or the text after one.
///
/// The attribute must be preceded by white space and written as `name="value"`, so
/// `data-code-block="x"` is not the attribute `code-block`.
pub(super) fn find_attribute<'t>(text: &'t str, name: &str) -> Attribute<'t> {
    let pattern = format!("{name}=\"");
    let mut from = 0;
    while let Some(offset) = text[from..].find(&pattern) {
        let at = from + offset;
        from = at + pattern.len();
        if !text[..at].ends_with(|c: char| c.is_ascii_whitespace()) {
            continue;
        }
        return match text[from..].find('"') {
            Some(length) => Attribute::Value(&text[from..from + length]),
            None => Attribute::Unclosed,
        };
    }
    Attribute::Absent
}

/// Returns the value of the attribute `name` in the start tag `tag`, as written, or `None` when
/// the tag has no such attribute or the value is not closed by a quotation mark.
pub(super) fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    match find_attribute(tag, name) {
        Attribute::Value(value) => Some(value),
        Attribute::Absent | Attribute::Unclosed => None,
    }
}

/// Returns `text` with each HTML character reference replaced by the character it names.
///
/// The named references are `&quot;`, `&amp;`, `&lt;`, `&gt;` and `&apos;`; the numeric ones
/// are decimal (`&#39;`) and hexadecimal (`&#x27;`). Text that starts like a reference and is
/// not one of these is kept as written.
pub(super) fn decode_character_references(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        rest = &rest[start..];
        match reference(rest) {
            Some((character, length)) => {
                decoded.push(character);
                rest = &rest[length..];
            }
            None => {
                decoded.push('&');
                rest = &rest[1..];
            }
        }
    }
    decoded.push_str(rest);
    Cow::Owned(decoded)
}

/// The longest reference body (between `&` and `;`) that is looked at.
const LONGEST_REFERENCE: usize = 10;

/// Returns the character of the reference at the start of `text` and the length of the
/// reference, including `&` and `;`.
fn reference(text: &str) -> Option<(char, usize)> {
    let end = text
        .as_bytes()
        .iter()
        .take(LONGEST_REFERENCE + 2)
        .position(|&byte| byte == b';')?;
    let body = &text[1..end];
    let character = match body {
        "quot" => '"',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "apos" => '\'',
        _ => {
            let digits = body.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => number(hex, 16)?,
                None => number(digits, 10)?,
            };
            char::from_u32(code)?
        }
    };
    Some((character, end + 1))
}

/// Returns the value of `digits`, which must be one or more digits of `radix` and nothing
/// else: no sign.
fn number(digits: &str, radix: u32) -> Option<u32> {
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    u32::from_str_radix(digits, radix).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn a_sign_in_a_numeric_reference_is_not_a_reference() {
        for text in ["&#x+41;", "&#+65;", "&#x-41;", "&#-65;", "&#x;", "&#;"] {
            assert_eq!(decode_character_references(text), text);
        }
        assert_eq!(decode_character_references("&#x41;&#65;"), "AA");
    }

    #[test]
    fn text_of_many_ampersands_is_decoded_in_time_linear_in_its_length() {
        let text = "&".repeat(400_000);
        let started = Instant::now();
        let decoded = decode_character_references(&text);
        let elapsed = started.elapsed();
        assert_eq!(decoded, text);
        assert!(
            elapsed < Duration::from_millis(500),
            "decoding {} ampersands took {elapsed:?}",
            text.len()
        );
    }
}
