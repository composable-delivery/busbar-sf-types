//! The line ending and the indentation of a document, taken from the whitespace before an item,
//! with the bounds that keep the size of an update in proportion to its inputs.

/// The indentation unit of an inserted item when the document gives none: four spaces, the
/// indentation Salesforce writes.
const FALLBACK_UNIT: &str = "    ";

/// The longest indentation unit that is copied from a document. A longer one is not an
/// indentation, and an insert uses [`FALLBACK_UNIT`].
const MAX_UNIT: usize = 16;

/// The most bytes of the whitespace before a neighbour that are kept to take a layout from: the
/// last line, without the lines before it. Whitespace that gives no layout is not copied.
const MAX_COPIED_LINE: usize = 4096;

/// The last line of the run of whitespace `ws`: from its last line ending, or all of it when it
/// has none, and at most the last [`MAX_COPIED_LINE`] bytes.
pub(super) fn last_line(ws: &str) -> &str {
    let start = ws.rfind('\n').map_or(0, |at| {
        if ws.get(..at).is_some_and(|before| before.ends_with('\r')) {
            at - 1
        } else {
            at
        }
    });
    let line = ws.get(start..).unwrap_or(ws);
    line.get(line.len().saturating_sub(MAX_COPIED_LINE)..)
        .unwrap_or(line)
}

/// The first line ending in `text`: `"\r\n"` when a carriage return precedes it.
pub(super) fn line_ending(text: &str) -> Option<&'static str> {
    let at = text.find('\n')?;
    Some(if text.get(..at)?.ends_with('\r') {
        "\r\n"
    } else {
        "\n"
    })
}

/// The line ending and the indentation of a document, taken from the whitespace before an
/// item.
pub(super) struct Layout {
    newline: &'static str,
    /// The indentation of the item the whitespace stands before.
    indent: String,
    /// The indentation of one level of depth.
    unit: String,
}

impl Layout {
    /// The layout of the whitespace `ws` that stands before an item at depth `level`, where
    /// the root has depth 0 and its children depth 1. `None` when `ws` has no line ending, or
    /// its indentation is not `level` times one unit of spaces and tabs, or the unit is longer
    /// than [`MAX_UNIT`].
    pub(super) fn of(ws: &str, level: usize) -> Option<Self> {
        let at = ws.rfind('\n')?;
        let indent = ws.get(at + 1..)?;
        if level == 0
            || !indent.bytes().all(|b| matches!(b, b' ' | b'\t'))
            || indent.len() % level != 0
        {
            return None;
        }
        let unit = indent.get(..indent.len() / level)?;
        if unit.len() > MAX_UNIT || unit.repeat(level) != indent {
            return None;
        }
        let newline = if ws.get(..at)?.ends_with('\r') {
            "\r\n"
        } else {
            "\n"
        };
        Some(Self {
            newline,
            indent: indent.to_owned(),
            unit: unit.to_owned(),
        })
    }

    /// The layout of an item at depth `depth + 1` (the root has depth 0) when the whitespace
    /// `ws` before its neighbour gives none: the line ending of `ws` or else of the document,
    /// and [`FALLBACK_UNIT`]. `None` when neither has a line ending.
    pub(super) fn fallback(
        ws: Option<&str>,
        document: Option<&'static str>,
        depth: usize,
    ) -> Option<Self> {
        Some(Self {
            newline: ws.and_then(line_ending).or(document)?,
            indent: FALLBACK_UNIT.repeat(depth + 1),
            unit: FALLBACK_UNIT.to_owned(),
        })
    }

    /// The whitespace that starts the line of a parent whose children have this layout, which
    /// is one unit shallower than the item.
    pub(super) fn parent_line(&self) -> String {
        let indent = self.indent.strip_suffix(self.unit.as_str());
        format!("{}{}", self.newline, indent.unwrap_or_default())
    }

    /// The whitespace that starts a line `levels` units deeper than the item.
    pub(super) fn line(&self, levels: usize) -> String {
        format!(
            "{}{}{}",
            self.newline,
            self.indent,
            self.unit.repeat(levels)
        )
    }
}
