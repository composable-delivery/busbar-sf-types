//! Reads every fixture document once and records how the parsers treat it.
use std::error::Error;
use std::sync::LazyLock;

use busbar_sf_types::dyn_component::{
    parse_component, parse_component_strict, ParseComponentError,
};

use crate::corpus_files::{corpus_documents, CorpusDocument, CORPORA};
use crate::elements::{causes, elements, nil_as_absent, Cause};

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
    /// The path relative to the checkout of the fixtures.
    pub path: String,
    /// The root element name.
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
    let mut analyses = Vec::new();
    for (corpus, directory) in CORPORA {
        for document in corpus_documents(directory) {
            analyses.push(analyze(corpus, document));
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

fn analyze(corpus: &'static str, document: CorpusDocument) -> Analysis {
    let CorpusDocument { path, root, xml } = document;
    let text = xml.as_str();
    let mut analysis = Analysis {
        corpus,
        path,
        root: root.clone(),
        strict: Strict::Parsed,
        lenient_failure: None,
        fidelity: None,
        causes: Vec::new(),
    };
    match parse_component_strict(&root, text) {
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
                ParseComponentError::NilRequired(elements) => {
                    let mut paths: Vec<&str> =
                        elements.iter().map(|element| element.path()).collect();
                    paths.sort_unstable();
                    paths.dedup();
                    (format!("nil where required: {}", paths.join(", ")), false)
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
    let (before, after) = (nil_as_absent(before), nil_as_absent(after));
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
