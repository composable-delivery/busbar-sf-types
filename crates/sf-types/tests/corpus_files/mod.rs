//! The fixture corpora and the metadata documents in them, shared by the corpus test and the
//! corpus benchmark.
use std::fs;
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

#[path = "../fixture_files/mod.rs"]
mod fixture_files;

use fixture_files::fixture_path;

/// Each corpus name with its directory in the checkout: the retrieve of the org at that API
/// version.
pub const CORPORA: [(&str, &str); 3] = [
    ("66.0", "retrieved/66.0"),
    ("67.0", "retrieved/67.0"),
    ("68.0", "retrieved/68.0"),
];

/// The namespace of the root element of a metadata document.
const METADATA_NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// A metadata document of a corpus.
pub struct CorpusDocument {
    /// The path relative to the checkout.
    pub path: String,
    /// The local name of the root element.
    pub root: String,
    /// The text of the file.
    pub xml: String,
}

/// Returns every metadata document below `directory` of the checkout, sorted by path.
///
/// A retrieve also holds files that are not metadata documents, such as the body of an Apex
/// class or of a static resource. A file is a metadata document when it is UTF-8 text whose
/// first element is in the metadata namespace.
///
/// A file whose name begins with a dot, such as `.DS_Store`, is not part of a corpus and is
/// skipped, and so is a directory whose name begins with a dot.
///
/// # Panics
///
/// Panics when the checkout is absent, or when a directory or a file cannot be read.
pub fn corpus_documents(directory: &str) -> Vec<CorpusDocument> {
    let checkout = fixture_path("");
    let mut documents = Vec::new();
    collect(&checkout, &fixture_path(directory), &mut documents);
    documents.sort_by(|a, b| a.path.cmp(&b.path));
    documents
}

fn collect(checkout: &Path, directory: &Path, out: &mut Vec<CorpusDocument>) {
    let entries = fs::read_dir(directory).expect("a corpus directory is readable");
    for entry in entries {
        let entry = entry.expect("a directory entry is readable");
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect(checkout, &path, out);
            continue;
        }
        let bytes = fs::read(&path).expect("a corpus file is readable");
        let Ok(xml) = String::from_utf8(bytes) else {
            continue;
        };
        let Some(root) = metadata_root_name(&xml) else {
            continue;
        };
        let relative = path
            .strip_prefix(checkout)
            .expect("a corpus file lies below the checkout");
        out.push(CorpusDocument {
            path: relative.display().to_string(),
            root,
            xml,
        });
    }
}

fn first_element(xml: &str) -> Option<BytesStart<'_>> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) | Event::Empty(start) => return Some(start),
            Event::Eof => return None,
            _ => {}
        }
    }
}

/// Returns the local name of the first element of `xml` when that element declares the
/// metadata namespace as its default namespace.
fn metadata_root_name(xml: &str) -> Option<String> {
    let start = first_element(xml)?;
    let declares_metadata = start.attributes().flatten().any(|attribute| {
        let (key, value): (&str, &str) = (attribute.key.as_ref(), attribute.value.as_ref());
        key == "xmlns" && value == METADATA_NAMESPACE
    });
    let name: &str = start.local_name().into_inner();
    declares_metadata.then(|| name.to_owned())
}
