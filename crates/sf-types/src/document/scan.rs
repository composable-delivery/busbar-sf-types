//! The one pass over a document's text that every reader shares.
//!
//! [`scan`] reads the text with `quick-xml`'s event reader, enforces [`Limits`] and the
//! structure of a document (an optional declaration, one root element, nothing but whitespace,
//! comments and processing instructions around it), and passes each token to a [`Sink`]. The
//! sink decides what is kept: a tree, a list of undeclared elements, or nothing.

use super::{DocumentError, Limits};
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::Reader;

/// A token of a document, as written.
pub(crate) enum Token<'a> {
    /// The XML declaration, `<?xml ... ?>`.
    Declaration(&'a str),
    /// A start tag or an empty-element tag.
    Open {
        /// The tag, from `<` to `>`.
        raw: &'a str,
        /// The length in bytes of the name that follows the `<`.
        name_len: usize,
        /// Whether the tag is an empty-element tag (`<a/>`): no end tag follows.
        empty: bool,
        /// The tag as `quick-xml` read it, for its name and attributes.
        start: &'a BytesStart<'a>,
    },
    /// An end tag.
    Close(&'a str),
    /// A run of character data and references, as written.
    Text(&'a str),
    /// A CDATA section.
    CData(&'a str),
    /// A comment.
    Comment(&'a str),
    /// A processing instruction other than the declaration.
    ProcessingInstruction(&'a str),
}

/// Receives the tokens of a document in order.
pub(crate) trait Sink {
    /// The error [`scan`] returns, which a [`DocumentError`] converts into.
    type Error: From<DocumentError>;

    /// Takes the next token, which starts at byte `offset` of the text.
    fn token(&mut self, token: Token<'_>, offset: usize) -> Result<(), Self::Error>;
}

/// Reads `xml` under `limits`, passing each token to `sink`.
///
/// Enough is read to check the limits and the structure of the whole text; the sink is called
/// until the first error.
///
/// # Errors
///
/// Returns the [`DocumentError`] for a limit passed, a fault in the XML, a document type
/// declaration, a missing root element or content after the root element, and any error the
/// sink returns.
pub(crate) fn scan<S: Sink>(xml: &str, limits: &Limits, sink: &mut S) -> Result<(), S::Error> {
    if xml.len() > limits.max_input_bytes() {
        return Err(DocumentError::InputTooLarge {
            limit: limits.max_input_bytes(),
        }
        .into());
    }
    let bom = if xml.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let body = xml.get(bom..).unwrap_or_default();
    // quick-xml drops a byte-order mark at the start of what it is given without counting it,
    // which would shift every position it reports. A second mark is text before the root.
    if body.starts_with('\u{feff}') {
        return Err(DocumentError::NotWellFormed { offset: bom }.into());
    }
    Scan {
        body,
        bom,
        limits,
        nodes: 0,
        depth: 0,
        root_seen: false,
        text: None,
    }
    .run(sink)
}

/// The state of one [`scan`].
struct Scan<'a> {
    /// The text after the byte-order mark.
    body: &'a str,
    /// The length of the byte-order mark, which offsets in errors and tokens include.
    bom: usize,
    limits: &'a Limits,
    /// The nodes passed to the sink so far.
    nodes: usize,
    /// The elements open now.
    depth: usize,
    root_seen: bool,
    /// The range of `body` of the run of text read and not yet passed to the sink.
    text: Option<(usize, usize)>,
}

impl<'a> Scan<'a> {
    fn run<S: Sink>(mut self, sink: &mut S) -> Result<(), S::Error> {
        let mut reader = Reader::from_str(self.body);
        reader.config_mut().check_comments = true;
        loop {
            let before = position(reader.buffer_position());
            let event = reader
                .read_event()
                .map_err(|_| DocumentError::NotWellFormed {
                    offset: self.bom + position(reader.error_position()),
                })?;
            let after = position(reader.buffer_position());
            if let Event::GeneralRef(ref reference) = event {
                if !is_well_formed_reference(reference) {
                    return Err(DocumentError::NotWellFormed {
                        offset: self.bom + before,
                    }
                    .into());
                }
            }
            if matches!(event, Event::Text(_) | Event::GeneralRef(_)) {
                let start = self.text.map_or(before, |(start, _)| start);
                self.text = Some((start, after));
                continue;
            }
            self.flush_text(sink)?;
            let offset = self.bom + before;
            let raw = self.raw(before, after)?;
            match event {
                Event::Text(_) | Event::GeneralRef(_) => {}
                Event::DocType(_) => return Err(DocumentError::DocumentTypeDeclaration.into()),
                Event::Decl(_) => {
                    if before != 0 {
                        return Err(DocumentError::NotWellFormed { offset }.into());
                    }
                    self.count_node()?;
                    sink.token(Token::Declaration(raw), offset)?;
                }
                Event::Comment(_) => {
                    self.count_node()?;
                    sink.token(Token::Comment(raw), offset)?;
                }
                Event::PI(_) => {
                    self.count_node()?;
                    sink.token(Token::ProcessingInstruction(raw), offset)?;
                }
                Event::CData(_) => {
                    self.outside_root_content(offset)?;
                    self.count_node()?;
                    sink.token(Token::CData(raw), offset)?;
                }
                Event::Start(ref start) | Event::Empty(ref start) => {
                    let empty = matches!(event, Event::Empty(_));
                    self.open(start, offset)?;
                    self.count_node()?;
                    let name_len = start.name().as_ref().len();
                    sink.token(
                        Token::Open {
                            raw,
                            name_len,
                            empty,
                            start,
                        },
                        offset,
                    )?;
                    self.root_seen = true;
                    if !empty {
                        self.depth += 1;
                    }
                }
                Event::End(_) => {
                    self.depth = self
                        .depth
                        .checked_sub(1)
                        .ok_or(DocumentError::NotWellFormed { offset })?;
                    sink.token(Token::Close(raw), offset)?;
                }
                Event::Eof => {
                    if self.depth > 0 {
                        return Err(DocumentError::NotWellFormed {
                            offset: self.bom + self.body.len(),
                        }
                        .into());
                    }
                    if !self.root_seen {
                        return Err(DocumentError::NoRoot.into());
                    }
                    return Ok(());
                }
            }
        }
    }

    /// Returns the text of `body` between two byte positions.
    fn raw(&self, from: usize, to: usize) -> Result<&'a str, DocumentError> {
        self.body.get(from..to).ok_or(DocumentError::NotWellFormed {
            offset: self.bom + from,
        })
    }

    /// Counts one node against [`Limits::max_nodes`].
    fn count_node(&mut self) -> Result<(), DocumentError> {
        self.nodes += 1;
        if self.nodes > self.limits.max_nodes() {
            return Err(DocumentError::TooManyNodes {
                limit: self.limits.max_nodes(),
            });
        }
        Ok(())
    }

    /// Refuses content that may not stand outside the root element: text that is not
    /// whitespace, and a CDATA section.
    fn outside_root_content(&self, offset: usize) -> Result<(), DocumentError> {
        if self.depth > 0 {
            Ok(())
        } else if self.root_seen {
            Err(DocumentError::TrailingContent)
        } else {
            Err(DocumentError::NotWellFormed { offset })
        }
    }

    /// Passes the run of text read so far, if any, to the sink.
    fn flush_text<S: Sink>(&mut self, sink: &mut S) -> Result<(), S::Error> {
        let Some((from, to)) = self.text.take() else {
            return Ok(());
        };
        let offset = self.bom + from;
        let raw = self.raw(from, to)?;
        if !raw.bytes().all(is_whitespace) {
            self.outside_root_content(offset)?;
        }
        self.count_node()?;
        sink.token(Token::Text(raw), offset)
    }

    /// Checks the tag that opens an element against the structure and the limits.
    fn open(&self, start: &BytesStart<'_>, offset: usize) -> Result<(), DocumentError> {
        if self.depth == 0 && self.root_seen {
            return Err(DocumentError::TrailingContent);
        }
        if self.depth >= self.limits.max_depth() {
            return Err(DocumentError::TooDeep {
                limit: self.limits.max_depth(),
            });
        }
        let name_too_long = DocumentError::NameTooLong {
            limit: self.limits.max_name_len(),
        };
        // quick-xml reads a tag such as `< a/>` as one whose name is empty.
        if start.name().as_ref().is_empty() {
            return Err(DocumentError::NotWellFormed { offset });
        }
        if start.name().as_ref().len() > self.limits.max_name_len() {
            return Err(name_too_long);
        }
        for (index, attribute) in start.attributes().enumerate() {
            if index >= self.limits.max_attributes() {
                return Err(DocumentError::TooManyAttributes {
                    limit: self.limits.max_attributes(),
                });
            }
            let attribute = attribute.map_err(|_| DocumentError::NotWellFormed { offset })?;
            if attribute.key.as_ref().len() > self.limits.max_name_len() {
                return Err(name_too_long);
            }
            if !is_well_formed_attribute_value(&attribute.value) {
                return Err(DocumentError::NotWellFormed { offset });
            }
        }
        Ok(())
    }
}

/// Whether `reference`, the text between `&` and `;`, is one of the five predefined entities
/// or a character reference to an XML character.
fn is_well_formed_reference(reference: &str) -> bool {
    if reference.starts_with('#') {
        matches!(
            BytesRef::new(reference).resolve_char_ref(),
            Ok(Some(character)) if is_xml_character(character)
        )
    } else {
        resolve_predefined_entity(reference).is_some()
    }
}

/// Whether `character` is an XML 1.0 `Char`.
fn is_xml_character(character: char) -> bool {
    matches!(
        character,
        '\u{9}' | '\u{A}' | '\u{D}' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}'
    )
}

/// Whether the raw value of an attribute holds no `<` and only well-formed references.
fn is_well_formed_attribute_value(value: &str) -> bool {
    if value.contains('<') {
        return false;
    }
    let mut rest = value;
    while let Some(start) = rest.find('&') {
        let after = rest.get(start + 1..).unwrap_or_default();
        let Some((reference, tail)) = after.split_once(';') else {
            return false;
        };
        if !is_well_formed_reference(reference) {
            return false;
        }
        rest = tail;
    }
    true
}

/// Converts a position of the reader to an index.
fn position(position: u64) -> usize {
    usize::try_from(position).unwrap_or(usize::MAX)
}

/// Whether `byte` is XML whitespace.
fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}
