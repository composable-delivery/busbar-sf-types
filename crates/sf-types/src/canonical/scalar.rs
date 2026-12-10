//! The decoding of text and the canonical form of each kind of scalar.
//!
//! A value is normalised only where its XML Schema datatype makes two lexical forms one value:
//! the white space a datatype collapses, `true` and `1`, and the leading zeros, sign and scale
//! of a number. Text is compared exactly as decoded.

use std::borrow::Cow;

/// Returns `raw` with each CR LF pair and each CR alone written as LF, as XML 1.0 §2.11 has a
/// processor do before it reads the text.
pub(super) fn end_of_lines(raw: &str) -> Cow<'_, str> {
    if !raw.contains('\r') {
        return Cow::Borrowed(raw);
    }
    Cow::Owned(raw.replace("\r\n", "\n").replace('\r', "\n"))
}

/// Returns the character data a run of text stands for: its ends of lines normalised, then its
/// references replaced. `None` when a reference cannot be read.
pub(super) fn decode_text(raw: &str) -> Option<String> {
    let lines = end_of_lines(raw);
    quick_xml::escape::unescape(&lines)
        .ok()
        .map(Cow::into_owned)
}

/// Whether `c` is white space in XML: space, tab, line feed or carriage return.
pub(super) const fn is_xml_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// Returns `text` with the white space the XML Schema facet `whiteSpace="collapse"` ignores
/// at its ends removed. A datatype with that facet, such as `xsd:boolean`, `xsd:int` or
/// `xsd:double`, reads ` 1 ` and `1` as one value.
pub(super) fn collapse(text: &str) -> &str {
    text.trim_matches(is_xml_space)
}

/// Returns the canonical form of an `xsd:boolean`: `1` for `true` and `1`, `0` for `false`
/// and `0`.
pub(super) fn boolean(text: &str) -> Option<&'static str> {
    match text {
        "true" | "1" => Some("1"),
        "false" | "0" => Some("0"),
        _ => None,
    }
}

/// Returns the canonical form of an integer of the type `T`: its value, written without a
/// sign for a value that is not negative and without leading zeros.
pub(super) fn integer<T: std::str::FromStr + ToString>(text: &str) -> Option<String> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<T>().ok().map(|value| value.to_string())
}

/// Returns the canonical form of a decimal or a double written as a decimal number with an
/// optional exponent: its sign, the digits of its significand without leading or trailing
/// zeros, and its exponent, as `-125e-2` for `-1.250` and `-0` for `-0.0`. `INF`, `+INF`,
/// `-INF` and `NaN` are kept as written.
///
/// No value is rounded, so two forms are equal only when they are one exact decimal number.
/// The sign of zero is kept, since `xsd:double` holds `0` and `-0` as two values.
pub(super) fn decimal(text: &str) -> Option<String> {
    if matches!(text, "INF" | "+INF" | "-INF" | "NaN") {
        return Some(text.to_owned());
    }
    let (negative, unsigned) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(at) => (&unsigned[..at], Some(&unsigned[at + 1..])),
        None => (unsigned, None),
    };
    let exponent: i64 = match exponent {
        None => 0,
        Some(written) => {
            let digits = written.strip_prefix(['+', '-']).unwrap_or(written);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            written.parse().ok()?
        }
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all_digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if whole.len() + fraction.len() == 0 || !all_digits(whole) || !all_digits(fraction) {
        return None;
    }
    let sign = if negative { "-" } else { "" };
    let digits = format!("{whole}{fraction}");
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        return Some(format!("{sign}0"));
    }
    let trimmed = significant.trim_end_matches('0');
    let trailing = i64::try_from(significant.len() - trimmed.len()).ok()?;
    let scale = i64::try_from(fraction.len()).ok()?;
    let exponent = exponent.checked_sub(scale)?.checked_add(trailing)?;
    Some(format!("{sign}{trimmed}e{exponent}"))
}

/// Writes `text` as a JSON string, so that every form holds text in one unambiguous way.
pub(super) fn quote(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_that_are_one_number_have_one_form() {
        let one = |text: &str| decimal(text).expect(text);
        assert_eq!(one("1.250"), one("+01.25"));
        assert_eq!(one("1.25"), one("125E-2"));
        assert_eq!(one("1.25"), one("0.0125e2"));
        assert_eq!(one("10"), one("1e1"));
        assert_eq!(one("0"), one("0.000"));
        assert_eq!(one("0"), one(".0"));
        assert_ne!(one("0"), one("-0"));
        assert_ne!(one("1.25"), one("1.2500001"));
        assert_eq!(one("-1.250"), "-125e-2");
    }

    #[test]
    fn text_that_is_not_a_decimal_has_no_form() {
        for text in [
            "", ".", "1.2.3", "1e", "e1", "1_000", "0x10", "1e+", " 1", "inf",
        ] {
            assert_eq!(decimal(text), None, "{text:?}");
        }
    }

    #[test]
    fn integers_lose_their_sign_and_leading_zeros() {
        assert_eq!(integer::<i32>("+007").as_deref(), Some("7"));
        assert_eq!(integer::<i32>("-0").as_deref(), Some("0"));
        assert_eq!(integer::<i32>("2147483648"), None);
        assert_eq!(integer::<i64>("2147483648").as_deref(), Some("2147483648"));
        assert_eq!(integer::<i32>("1.0"), None);
        assert_eq!(integer::<i32>("+"), None);
    }

    #[test]
    fn ends_of_lines_and_references_are_decoded() {
        assert_eq!(decode_text("a\r\nb\rc").as_deref(), Some("a\nb\nc"));
        assert_eq!(decode_text("&lt;&#13;&amp;").as_deref(), Some("<\r&"));
        assert_eq!(decode_text("&nope;"), None);
    }
}
