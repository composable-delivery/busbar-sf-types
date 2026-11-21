//! The fixture corpora and the files in them, shared by the corpus test and the corpus benchmark.
use std::fs;
use std::path::{Path, PathBuf};

use quick_xml::events::Event;
use quick_xml::Reader;

/// The directory that holds the corpora.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// Each corpus name with its directory below [`FIXTURES`].
pub const CORPORA: [(&str, &str); 3] = [
    ("npsp-source", "npsp/force-app"),
    ("npsp-mdapi", "npsp/unpackaged"),
    ("sdr", "source-deploy-retrieve/sampleProjects"),
];

/// Returns every file below `directory`, sorted by path.
///
/// A file whose name begins with a dot, such as `.DS_Store`, is not part of a corpus and is
/// skipped, and so is a directory whose name begins with a dot.
///
/// # Panics
///
/// Panics when a directory or an entry cannot be read.
pub fn corpus_files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(directory, &mut files);
    files.sort();
    files
}

fn collect(directory: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory).expect("a corpus directory is readable");
    for entry in entries {
        let entry = entry.expect("a directory entry is readable");
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else {
            out.push(path);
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
