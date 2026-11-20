//! The (element path, trimmed text) leaves of an XML document.
use quick_xml::events::Event;
use quick_xml::Reader;

/// A leaf element: its slash-separated path and its trimmed text.
pub type Leaf = (String, String);

/// Returns every leaf of `xml` in document order, or `None` when the document cannot be read.
///
/// A leaf is an element with no child element. Predefined entity references count as their
/// character; any other reference counts as `?`.
pub fn leaves(xml: &str) -> Option<Vec<Leaf>> {
    let mut reader = Reader::from_str(xml);
    let mut path: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut had_child = vec![false];
    let mut out = Vec::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) => {
                let name = String::from_utf8(start.local_name().into_inner().to_vec()).ok()?;
                if let Some(last) = had_child.last_mut() {
                    *last = true;
                }
                path.push(name);
                had_child.push(false);
                text.clear();
            }
            Event::Empty(start) => {
                let name = String::from_utf8(start.local_name().into_inner().to_vec()).ok()?;
                if let Some(last) = had_child.last_mut() {
                    *last = true;
                }
                out.push((format!("{}/{}", path.join("/"), name), String::new()));
            }
            Event::Text(t) => text.push_str(&t.decode().ok()?),
            Event::CData(t) => text.push_str(&t.decode().ok()?),
            Event::GeneralRef(reference) => {
                let name = reference.decode().ok()?;
                text.push_str(match name.as_ref() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "?",
                });
            }
            Event::End(_) => {
                let is_leaf = !had_child.pop()?;
                if is_leaf {
                    out.push((path.join("/"), text.trim().to_owned()));
                }
                path.pop();
                text.clear();
            }
            Event::Eof => return Some(out),
            _ => {}
        }
    }
}

/// Returns the local name of the first element of `xml`, or `None` when there is none.
pub fn root_name(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) | Event::Empty(start) => {
                return String::from_utf8(start.local_name().into_inner().to_vec()).ok();
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}
