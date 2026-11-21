//! Reading attributes and character references out of HTML text.

use std::borrow::Cow;

/// Returns the value of the attribute `name` in the start tag `tag`, as written, or `None` when
/// the tag has no such attribute or the value is not closed by a quotation mark.
///
/// The attribute must be preceded by white space and written as `name="value"`.
pub(super) fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let pattern = format!(" {name}=\"");
    let start = tag.find(&pattern)? + pattern.len();
    let length = tag[start..].find('"')?;
    Some(&tag[start..start + length])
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
    let end = text.find(';').filter(|&end| end <= LONGEST_REFERENCE + 1)?;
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
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)?
        }
    };
    Some((character, end + 1))
}
