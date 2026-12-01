//! Reads every fixture document once and records how the parsers treat it.
use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use busbar_sf_types::descriptor::ApiVersion;
use busbar_sf_types::dyn_component::{
    parse_component, parse_component_strict, ParseComponentError,
};
use busbar_sf_types::SUPPORTED_API_VERSIONS;

use crate::corpus_files::{corpus_files, root_name, CORPORA, FIXTURES};
use crate::elements::{causes, elements, Cause};

/// The API version every document here is checked as: the latest.
const LATEST: ApiVersion = SUPPORTED_API_VERSIONS.until();

/// Why strict parsing did not produce a component.
pub struct Refusal {
    /// Fixed text, with the element paths for an undeclared refusal and the enum names beside
    /// them for an undeclared-values refusal.
    pub reason: String,
    /// The messages of the error's `source()` chain.
    pub chain: Vec<String>,
}

/// The outcome of [`parse_component_strict`] for one document.
pub enum Strict {
    Parsed,
    Refused(Refusal),
}

/// What writing a strictly parsed document back did to its elements, their attributes and the
/// text of their leaves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    /// The same elements in the same order.
    Same,
    /// The same elements in another order.
    Reordered,
    /// An element, an attribute or a leaf's text differs: a known loss.
    Differs,
    /// The document could not be written.
    WriteFailed,
    /// The original or the written document could not be read.
    Unreadable,
}

impl Fidelity {
    /// The position of this class in a per-corpus count row.
    pub fn index(self) -> usize {
        match self {
            Fidelity::Same => 0,
            Fidelity::Reordered => 1,
            Fidelity::Differs => 2,
            Fidelity::WriteFailed => 3,
            Fidelity::Unreadable => 4,
        }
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
    /// For a document whose fidelity is [`Fidelity::Differs`]: how it differs.
    pub causes: Vec<Cause>,
}

/// The analysis of every document of every corpus.
pub static ANALYSES: LazyLock<Vec<Analysis>> = LazyLock::new(|| {
    let root = Path::new(FIXTURES);
    let mut analyses = Vec::new();
    for (corpus, directory) in CORPORA {
        for file in corpus_files(&root.join(directory)) {
            let relative = file
                .strip_prefix(root)
                .expect("a corpus file lies below the fixtures directory");
            let bytes = fs::read(&file).expect("a fixture file is readable");
            analyses.push(analyze(corpus, relative.display().to_string(), &bytes));
        }
    }
    analyses
});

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
        causes: Vec::new(),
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
    match parse_component_strict(&root, LATEST, text) {
        Ok(component) => {
            let (class, differences) = fidelity(text, component.erased_to_metadata_xml());
            analysis.fidelity = Some(class);
            analysis.causes = differences;
        }
        Err(error) => {
            let (reason, undeclared) = match &error {
                ParseComponentError::UnknownType { .. } => ("no type".to_owned(), false),
                ParseComponentError::Xml(_) => ("not valid".to_owned(), false),
                ParseComponentError::Undeclared(elements) => {
                    let mut paths: Vec<&str> =
                        elements.iter().map(|element| element.path()).collect();
                    paths.sort_unstable();
                    paths.dedup();
                    (format!("undeclared: {}", paths.join(", ")), true)
                }
                ParseComponentError::UndeclaredValues(values) => {
                    let mut places: Vec<String> = values
                        .iter()
                        .map(|value| {
                            format!("{} ({})", value.path(), value.enum_type().rust_name())
                        })
                        .collect();
                    places.sort_unstable();
                    places.dedup();
                    (format!("undeclared values: {}", places.join(", ")), true)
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

/// Classifies the written document against the original; the causes are listed only for
/// [`Fidelity::Differs`].
fn fidelity<E>(original: &str, written: Result<String, E>) -> (Fidelity, Vec<Cause>) {
    let Ok(written) = written else {
        return (Fidelity::WriteFailed, Vec::new());
    };
    let (Some(before), Some(after)) = (elements(original), elements(&written)) else {
        return (Fidelity::Unreadable, Vec::new());
    };
    if before == after {
        return (Fidelity::Same, Vec::new());
    }
    let differences = causes(&before, &after);
    let (mut before, mut after) = (before, after);
    before.sort();
    after.sort();
    if before == after {
        (Fidelity::Reordered, Vec::new())
    } else {
        (Fidelity::Differs, differences)
    }
}
