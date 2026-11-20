//! Reads every fixture document once and records how the parsers treat it.
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use busbar_sf_types::dyn_component::{
    parse_component, parse_component_strict, ParseComponentError,
};

use crate::leaves::{leaves, root_name};

/// The directory that holds the corpora.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// Each corpus name with its directory below [`FIXTURES`].
pub const CORPORA: [(&str, &str); 3] = [
    ("npsp-source", "npsp/force-app"),
    ("npsp-mdapi", "npsp/unpackaged"),
    ("sdr", "source-deploy-retrieve/sampleProjects"),
];

/// Why strict parsing did not produce a component.
pub struct Refusal {
    /// Fixed text, with the element paths for an undeclared refusal.
    pub reason: String,
    /// The messages of the error's `source()` chain.
    pub chain: Vec<String>,
}

/// The outcome of [`parse_component_strict`] for one document.
pub enum Strict {
    Parsed,
    Refused(Refusal),
}

/// What writing a strictly parsed document back did to its leaves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    Same,
    Reordered,
    Differs,
    WriteFailed,
    Unreadable,
}

impl Fidelity {
    /// The position of this class in a per-corpus count row.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Everything recorded about one document.
pub struct Analysis {
    pub corpus: &'static str,
    /// The path relative to [`FIXTURES`].
    pub path: String,
    /// The root element name; empty when the file could not be classified.
    pub root: String,
    pub strict: Strict,
    /// For an undeclared refusal: the error of the lenient parse, if it failed.
    pub lenient_failure: Option<String>,
    /// For a strictly parsed document.
    pub fidelity: Option<Fidelity>,
}

/// The analysis of every document of every corpus.
pub static ANALYSES: LazyLock<Vec<Analysis>> = LazyLock::new(|| {
    let root = Path::new(FIXTURES);
    let mut analyses = Vec::new();
    for (corpus, directory) in CORPORA {
        let mut files = Vec::new();
        collect_files(&root.join(directory), &mut files);
        files.sort();
        for file in files {
            let relative = file
                .strip_prefix(root)
                .expect("a corpus file lies below the fixtures directory");
            let bytes = fs::read(&file).expect("a fixture file is readable");
            analyses.push(analyze(corpus, relative.display().to_string(), &bytes));
        }
    }
    analyses
});

fn collect_files(directory: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory).expect("a corpus directory is readable");
    for entry in entries {
        let path = entry.expect("a directory entry is readable").path();
        if path.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn source_chain(error: &dyn Error) -> Vec<String> {
    let mut chain = Vec::new();
    let mut current = error.source();
    while let Some(cause) = current {
        chain.push(cause.to_string());
        current = cause.source();
    }
    chain
}

fn unclassified(reason: &str) -> Strict {
    Strict::Refused(Refusal {
        reason: reason.to_owned(),
        chain: Vec::new(),
    })
}

fn analyze(corpus: &'static str, path: String, bytes: &[u8]) -> Analysis {
    let mut analysis = Analysis {
        corpus,
        path,
        root: String::new(),
        strict: Strict::Parsed,
        lenient_failure: None,
        fidelity: None,
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        analysis.strict = unclassified("not UTF-8");
        return analysis;
    };
    let Some(root) = root_name(text) else {
        analysis.strict = unclassified("no root element");
        return analysis;
    };
    analysis.root = root.clone();
    match parse_component_strict(&root, text) {
        Ok(component) => {
            analysis.fidelity = Some(fidelity(text, component.to_metadata_xml()));
        }
        Err(error) => {
            let (reason, undeclared) = match &error {
                ParseComponentError::UnknownType => ("no type".to_owned(), false),
                ParseComponentError::Xml(_) => ("not valid".to_owned(), false),
                ParseComponentError::Undeclared(elements) => {
                    let mut paths: Vec<&str> =
                        elements.iter().map(|element| element.path()).collect();
                    paths.sort_unstable();
                    paths.dedup();
                    (format!("undeclared: {}", paths.join(", ")), true)
                }
                _ => ("other refusal".to_owned(), false),
            };
            if undeclared {
                if let Err(lenient) = parse_component(&root, text) {
                    let mut message = lenient.to_string();
                    for cause in source_chain(&lenient) {
                        message.push_str(": ");
                        message.push_str(&cause);
                    }
                    analysis.lenient_failure = Some(message);
                }
            }
            analysis.strict = Strict::Refused(Refusal {
                reason,
                chain: source_chain(&error),
            });
        }
    }
    analysis
}

fn fidelity<E>(original: &str, written: Result<String, E>) -> Fidelity {
    let Ok(written) = written else {
        return Fidelity::WriteFailed;
    };
    let (Some(before), Some(after)) = (leaves(original), leaves(&written)) else {
        return Fidelity::Unreadable;
    };
    if before == after {
        return Fidelity::Same;
    }
    let (mut before, mut after) = (before, after);
    before.sort();
    after.sort();
    if before == after {
        Fidelity::Reordered
    } else {
        Fidelity::Differs
    }
}
