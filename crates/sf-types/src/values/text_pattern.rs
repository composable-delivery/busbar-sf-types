//! [`TextPattern`], the one grammar of a text type's JSON Schema pattern and its `FromStr`.

use std::sync::OnceLock;

/// The grammar of a type read from text, held as the regular expression that is also the type's
/// JSON Schema `pattern`.
///
/// # One grammar
///
/// A type whose JSON Schema has a `pattern` follows one rule: its `FromStr` accepts exactly the
/// texts the pattern matches (and, where the schema has a `maxLength`, that are no longer).
/// Where the type's `FromStr` checks the text against a `TextPattern` built from the same
/// `*_PATTERN` constant the schema names, the two cannot disagree; where it is written by hand,
/// the crate's tests compare the two. In this crate:
///
/// | Type | Pattern | `FromStr` checks with |
/// |---|---|---|
/// | [`Username`](super::Username) | [`USERNAME_PATTERN`](super::USERNAME_PATTERN) | `TextPattern` |
/// | [`OrgName`](super::OrgName) | [`ORG_NAME_PATTERN`](super::ORG_NAME_PATTERN) | `TextPattern` |
/// | `Origin` (feature `origin`) | `ORIGIN_PATTERN` | `TextPattern` |
///
/// `busbar-sf-client` uses it for its own types too, such as `QueryPagePath`; its
/// `operation::TextPattern` is this type, re-exported.
///
/// Each pattern is a regular expression without look-around or back-references, so it means
/// the same to the [`regex`] crate and to an ECMA-262 validator.
///
/// # Excluded characters
///
/// A pattern names the characters it excludes by Unicode general category, never by a
/// shorthand whose meaning differs between regex engines (ECMA-262's `\s` holds U+FEFF; Rust's
/// [`char::is_whitespace`] does not):
///
/// | Escape | Category | Holds |
/// |---|---|---|
/// | `\p{Cc}` | Control | U+0000–U+001F, U+007F–U+009F, among them tab, line feed and U+0085 |
/// | `\p{Cf}` | Format | U+00AD, U+200B–U+200F, U+2060–U+2064, U+FEFF and others |
/// | `\p{Z}` | Separator | U+0020, U+00A0, U+2028, U+2029 and the other space separators |
///
/// Every character of the Unicode `White_Space` property is in `Cc` or `Z`. An ECMA-262 validator
/// reads `\p{..}` with the `u` flag.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::TextPattern;
///
/// static DIGITS: TextPattern = TextPattern::new("^[0-9]+$");
///
/// assert!(DIGITS.is_match("66"));
/// assert!(!DIGITS.is_match("v66"));
/// assert_eq!(DIGITS.pattern(), "^[0-9]+$");
/// ```
#[derive(Debug)]
pub struct TextPattern {
    pattern: &'static str,
    regex: OnceLock<regex::Regex>,
}

impl TextPattern {
    /// Returns the grammar of `pattern`, compiled the first time it is matched.
    ///
    /// `pattern` is a `*_PATTERN` constant: a regular expression the [`regex`] crate compiles.
    #[must_use]
    pub const fn new(pattern: &'static str) -> Self {
        Self {
            pattern,
            regex: OnceLock::new(),
        }
    }

    /// Returns the pattern, as the JSON Schema writes it.
    #[must_use]
    pub const fn pattern(&self) -> &'static str {
        self.pattern
    }

    /// Returns whether `text` matches the pattern.
    ///
    /// The pattern is anchored by its own `^` and `$`; one without them matches any text that
    /// holds a match.
    ///
    /// # Panics
    ///
    /// Panics when the pattern is not a regular expression the [`regex`] crate compiles.
    #[must_use]
    pub fn is_match(&self, text: &str) -> bool {
        self.regex
            .get_or_init(|| {
                regex::Regex::new(self.pattern)
                    .unwrap_or_else(|error| panic!("{} is not a pattern: {error}", self.pattern))
            })
            .is_match(text)
    }
}

/// A character of category `Cc` or `Cf`, which no text type with a pattern holds.
///
/// It is not anchored, so [`TextPattern::is_match`] returns whether a text holds one. A
/// `FromStr` uses it to tell a control or format character from other refused text.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::{TextPattern, CONTROL_OR_FORMAT_CHARACTER_PATTERN};
///
/// static CONTROL: TextPattern = TextPattern::new(CONTROL_OR_FORMAT_CHARACTER_PATTERN);
///
/// assert!(CONTROL.is_match("CI\u{80}"));
/// assert!(CONTROL.is_match("CI\u{FEFF}"));
/// assert!(!CONTROL.is_match("CI org"));
/// ```
pub const CONTROL_OR_FORMAT_CHARACTER_PATTERN: &str = r"[\p{Cc}\p{Cf}]";
