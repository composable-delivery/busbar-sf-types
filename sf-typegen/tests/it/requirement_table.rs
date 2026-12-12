//! The generated `requirement_table.rs`: which types of the generated crate are listed as
//! baseline and which with a sample definition, from small inline requirements and baselines
//! and from the committed files.
//!
//! The fixture `requirement_categories` declares the metadata components `ZzOne`, `ZzTwo`,
//! `ZzTied`, `ApexListed`, `ZzListedSettings` and `ZzNothing`, the nested value `ZzPart` and
//! the enum `ZzStatus`.

use crate::generated::{committed_registry_dir, committed_sources, fixture_source, sources};
use sf_typegen::declarations::{DeclarationSources, Generation, OutputCrate, TypeKind};
use sf_typegen::registry::{read_registry, MetadataRegistry};
use sf_typegen::type_requirements::{BaselineTypes, TypeRequirements};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

/// The file the generator writes.
const TABLE_FILE: &str = "requirement_table.rs";

/// One token of the body of the table: a string, or a bracket of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
}

/// The tokens of the section `name` of the table text, in order. The section is the text from
/// `    name {` to the next line that is `    }`, or the empty braces of `    name {}`.
fn section(text: &str, name: &str) -> Vec<Token> {
    let opening = format!("\n    {name} {{");
    let start = text
        .find(&opening)
        .unwrap_or_else(|| panic!("the table has no section {name}"))
        + opening.len();
    let rest = &text[start..];
    let body = if rest.starts_with('}') {
        ""
    } else {
        let end = rest
            .find("\n    }\n")
            .unwrap_or_else(|| panic!("the section {name} is not closed"));
        &rest[..end]
    };
    let mut tokens = Vec::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut literal = String::new();
                for next in chars.by_ref() {
                    if next == '"' {
                        break;
                    }
                    literal.push(next);
                }
                tokens.push(Token::Text(literal));
            }
            '[' => tokens.push(Token::Open),
            ']' => tokens.push(Token::Close),
            _ => {}
        }
    }
    tokens
}

/// The strings of a section that has no brackets.
fn texts(tokens: &[Token]) -> Vec<String> {
    tokens
        .iter()
        .map(|token| match token {
            Token::Text(text) => text.clone(),
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}

/// The features and settings of a sample.
type Sample = (Vec<String>, Vec<String>);

/// What a generated `requirement_table.rs` states, in the order the file states it.
#[derive(Debug, PartialEq, Eq)]
struct Table {
    requirement_sources: Vec<(String, String)>,
    baseline_sources: Vec<(String, String)>,
    baseline: Vec<String>,
    samples: Vec<(String, Sample)>,
}

impl Table {
    /// The sample of the type `name`, if the table has one.
    fn sample(&self, name: &str) -> Option<&Sample> {
        self.samples
            .iter()
            .find(|(sampled, _)| sampled == name)
            .map(|(_, sample)| sample)
    }

    /// The names of the samples, in the order of the file.
    fn sampled(&self) -> Vec<&str> {
        self.samples.iter().map(|(name, _)| name.as_str()).collect()
    }
}

/// The lists of a section, each as the strings between a bracket pair.
fn lists(tokens: &[Token]) -> Vec<(String, Sample)> {
    let mut samples = Vec::new();
    let mut tokens = tokens.iter();
    while let Some(token) = tokens.next() {
        let Token::Text(name) = token else {
            panic!("a sample starts with the name of the type, got {token:?}");
        };
        let mut read = || {
            assert_eq!(tokens.next(), Some(&Token::Open), "{name}");
            let mut list = Vec::new();
            for token in tokens.by_ref() {
                match token {
                    Token::Text(text) => list.push(text.clone()),
                    Token::Close => break,
                    Token::Open => panic!("{name}: a list inside a list"),
                }
            }
            list
        };
        let features = read();
        let settings = read();
        samples.push((name.clone(), (features, settings)));
    }
    samples
}

/// The pairs of an API version and a label of a section of sources.
fn pairs(tokens: &[Token]) -> Vec<(String, String)> {
    texts(tokens)
        .chunks(2)
        .map(|pair| (pair[0].clone(), pair[1].clone()))
        .collect()
}

fn parse(text: &str) -> Table {
    Table {
        requirement_sources: pairs(&section(text, "requirement_sources")),
        baseline_sources: pairs(&section(text, "baseline_sources")),
        baseline: texts(&section(text, "baseline")),
        samples: lists(&section(text, "samples")),
    }
}

/// Generates `sources` into a temporary crate, and returns what it reported and the text of
/// the requirement table.
fn generate(sources: DeclarationSources) -> (Generation, String) {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|error| panic!("{TABLE_FILE} was not written: {error}"));
    (generation, text)
}

/// `names` as the ascending list the files hold.
fn ascending(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Requirements of the page `67.0`: each of `entries` with its features and settings, and the
/// types `undefined`, which have no sample definition.
fn requirements(entries: &[(&str, &[&str], &[&str])], undefined: &[&str]) -> TypeRequirements {
    let types: serde_json::Map<String, serde_json::Value> = entries
        .iter()
        .map(|(name, features, settings)| {
            let value = serde_json::json!({
                "features": ascending(features),
                "settings": ascending(settings),
            });
            ((*name).to_owned(), value)
        })
        .collect();
    let json = serde_json::json!({
        "format": 1,
        "sources": [{ "api_version": "67.0", "label": "A coverage page" }],
        "types": types,
        "undefined": ascending(undefined),
    });
    TypeRequirements::from_json(&json.to_string()).expect("requirements of the current format")
}

/// A baseline of an org of `68.0` with the given type names and settings type names.
fn baseline(types: &[&str], settings: &[&str]) -> BaselineTypes {
    let json = serde_json::json!({
        "format": 1,
        "sources": [{ "api_version": "68.0", "label": "A bare org" }],
        "types": ascending(types),
        "settings": ascending(settings),
    });
    BaselineTypes::from_json(&json.to_string()).expect("a baseline of the current format")
}

fn fixture_requirements() -> TypeRequirements {
    requirements(
        &[
            ("ZzOne", &["ZZFIRST"], &[]),
            (
                "ZzTwo",
                &["ZZRARE", "ZZFIRST"],
                &["zzSettings", "aSettings"],
            ),
            ("ApexListed", &["ZZFIRST"], &["zzSettings"]),
            ("ZzListedSettings", &["ZZRARE"], &["aSettings"]),
            ("ZzPart", &["ZZFIRST"], &[]),
            ("ZzStatus", &["ZZFIRST"], &[]),
            ("NotGenerated", &["ZZFIRST"], &[]),
        ],
        &["ZzTied"],
    )
}

fn fixture_baseline() -> BaselineTypes {
    baseline(
        &["ApexListed", "BaselineNotGenerated"],
        &["ZzListedSettings"],
    )
}

fn fixture_sources(
    requirements: Option<TypeRequirements>,
    baseline: Option<BaselineTypes>,
) -> DeclarationSources {
    let mut sources = sources([fixture_source("requirement_categories")]);
    if let Some(requirements) = requirements {
        sources = sources.with_requirements(requirements);
    }
    if let Some(baseline) = baseline {
        sources = sources.with_baseline(baseline);
    }
    sources
}

fn generate_fixture() -> (Generation, Table, String) {
    let (generation, text) = generate(fixture_sources(
        Some(fixture_requirements()),
        Some(fixture_baseline()),
    ));
    let table = parse(&text);
    (generation, table, text)
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_type_the_baseline_lists_is_baseline_and_has_no_sample_whatever_the_requirements_hold() {
    let (_, table, _) = generate_fixture();
    assert!(table.baseline.contains(&"ApexListed".to_owned()));
    assert_eq!(table.sample("ApexListed"), None);
}

#[test]
fn a_settings_type_the_baseline_lists_is_baseline_and_has_no_sample_whatever_the_requirements_hold()
{
    let (_, table, _) = generate_fixture();
    assert!(table.baseline.contains(&"ZzListedSettings".to_owned()));
    assert_eq!(table.sample("ZzListedSettings"), None);
}

#[test]
fn the_baseline_lists_exactly_the_generated_types_the_file_lists() {
    let (_, table, _) = generate_fixture();
    assert_eq!(table.baseline, strings(&["ApexListed", "ZzListedSettings"]));
}

#[test]
fn a_type_with_features_only_is_a_sample_with_no_settings() {
    let (_, table, _) = generate_fixture();
    assert_eq!(
        table.sample("ZzOne"),
        Some(&(strings(&["ZZFIRST"]), Vec::new()))
    );
}

#[test]
fn a_type_with_features_and_settings_is_a_sample_with_both_sorted() {
    let (_, table, _) = generate_fixture();
    assert_eq!(
        table.sample("ZzTwo"),
        Some(&(
            strings(&["ZZFIRST", "ZZRARE"]),
            strings(&["aSettings", "zzSettings"])
        ))
    );
}

#[test]
fn a_type_in_undefined_and_a_type_in_neither_file_are_not_listed() {
    let (_, table, _) = generate_fixture();
    for name in ["ZzTied", "ZzNothing"] {
        assert!(!table.baseline.contains(&name.to_owned()), "{name}");
        assert_eq!(table.sample(name), None, "{name}");
    }
}

#[test]
fn a_nested_value_and_an_enum_the_requirements_name_are_not_listed() {
    let (generation, table, _) = generate_fixture();
    for name in ["ZzPart", "ZzStatus"] {
        assert!(!table.baseline.contains(&name.to_owned()), "{name}");
        assert_eq!(table.sample(name), None, "{name}");
        assert!(generation.unlisted_requirements.contains(&name.to_owned()));
    }
}

#[test]
fn the_table_lists_nothing_else() {
    let (_, table, _) = generate_fixture();
    assert_eq!(table.sampled(), ["ZzOne", "ZzTwo"]);
}

/// Whether `names` ascend strictly: the crate looks a type up by binary search.
fn strictly_ascending(names: &[&str]) -> bool {
    names.windows(2).all(|pair| pair[0] < pair[1])
}

#[test]
fn the_baseline_and_the_sample_names_are_emitted_strictly_ascending() {
    let (_, table, _) = generate_fixture();
    let baseline: Vec<&str> = table.baseline.iter().map(String::as_str).collect();
    assert!(!baseline.is_empty() && !table.samples.is_empty());
    assert!(strictly_ascending(&baseline), "{baseline:?}");
    assert!(
        strictly_ascending(&table.sampled()),
        "{:?}",
        table.sampled()
    );
}

#[test]
fn the_committed_baseline_and_sample_names_are_emitted_strictly_ascending() {
    let (_, text) = generate(committed_sources());
    let table = parse(&text);
    let baseline: Vec<&str> = table.baseline.iter().map(String::as_str).collect();
    assert!(baseline.len() > 1 && table.samples.len() > 1);
    assert!(strictly_ascending(&baseline));
    assert!(strictly_ascending(&table.sampled()));
}

#[test]
fn the_sources_of_both_files_are_listed_with_their_version_and_label() {
    let (_, table, _) = generate_fixture();
    assert_eq!(
        table.requirement_sources,
        [("67.0".to_owned(), "A coverage page".to_owned())]
    );
    assert_eq!(
        table.baseline_sources,
        [("68.0".to_owned(), "A bare org".to_owned())]
    );
}

#[test]
fn names_of_the_files_that_no_generated_component_has_are_skipped_and_reported() {
    let (generation, _, text) = generate_fixture();
    assert_eq!(
        generation.unlisted_requirements,
        ["BaselineNotGenerated", "NotGenerated", "ZzPart", "ZzStatus"]
    );
    assert!(!text.contains("NotGenerated"));
}

#[test]
fn the_same_inputs_give_the_same_bytes() {
    let (_, first) = generate(fixture_sources(
        Some(fixture_requirements()),
        Some(fixture_baseline()),
    ));
    let (_, second) = generate(fixture_sources(
        Some(fixture_requirements()),
        Some(fixture_baseline()),
    ));
    assert_eq!(first, second);
    assert!(first.starts_with("// Generated by `sf-typegen`"));
}

#[test]
fn without_a_baseline_file_the_table_is_empty_and_nothing_is_reported() {
    let (generation, text) = generate(fixture_sources(Some(fixture_requirements()), None));
    let table = parse(&text);
    assert_eq!(
        table,
        Table {
            requirement_sources: Vec::new(),
            baseline_sources: Vec::new(),
            baseline: Vec::new(),
            samples: Vec::new(),
        }
    );
    assert!(generation.unlisted_requirements.is_empty());
}

#[test]
fn with_neither_file_the_table_is_empty_and_nothing_is_reported() {
    let (generation, text) = generate(fixture_sources(None, None));
    let table = parse(&text);
    assert_eq!(
        table,
        Table {
            requirement_sources: Vec::new(),
            baseline_sources: Vec::new(),
            baseline: Vec::new(),
            samples: Vec::new(),
        }
    );
    assert!(generation.unlisted_requirements.is_empty());
}

#[test]
fn without_a_requirements_file_the_table_is_empty_and_nothing_is_reported() {
    let (generation, text) = generate(fixture_sources(None, Some(fixture_baseline())));
    let table = parse(&text);
    assert!(table.baseline.is_empty() && table.samples.is_empty());
    assert!(table.requirement_sources.is_empty() && table.baseline_sources.is_empty());
    assert!(generation.unlisted_requirements.is_empty());
}

/// The Salesforce names of the generated components and settings types.
fn component_names(generation: &Generation) -> BTreeSet<&str> {
    generation
        .types
        .iter()
        .filter(|t| matches!(t.kind, TypeKind::MetadataComponent | TypeKind::Settings))
        .filter_map(|t| t.salesforce_name.as_deref())
        .collect()
}

fn committed_files() -> (TypeRequirements, BaselineTypes) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |file: &str| {
        fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file} is readable: {e}"))
    };
    let requirements =
        TypeRequirements::from_json(&read("sf-typegen/schema/type-requirements.json"))
            .expect("the committed requirements");
    let baseline = BaselineTypes::from_json(&read("sf-typegen/schema/baseline-types.json"))
        .expect("the committed baseline");
    (requirements, baseline)
}

/// The name of the type each top-level folder type of the committed registry holds, by the
/// folder type's name.
fn committed_folder_contents() -> BTreeMap<String, String> {
    let registry = read_registry(&committed_registry_dir())
        .unwrap_or_else(|error| panic!("the committed registry is read: {error}"))
        .file;
    let names: BTreeMap<&str, &str> = registry
        .types
        .values()
        .map(|registered| (registered.id.as_str(), registered.name.as_str()))
        .collect();
    registry
        .types
        .values()
        .filter_map(|registered| {
            let content = names.get(registered.folder_content_type.as_deref()?)?;
            Some((registered.name.clone(), (*content).to_owned()))
        })
        .collect()
}

#[test]
fn the_committed_files_give_each_generated_type_its_baseline_or_its_exact_sample() {
    let (generation, text) = generate(committed_sources());
    let table = parse(&text);
    let (requirements, baseline) = committed_files();
    let generated = component_names(&generation);
    let folders = committed_folder_contents();
    assert!(
        !folders.is_empty(),
        "the committed registry has folder types"
    );
    let mut counts = (0, 0, 0);
    for name in &generated {
        let listed_in_baseline = table.baseline.iter().any(|listed| listed == name);
        let sample = table.sample(name);
        // A folder type is looked up under the type it holds, unless a file states its own name.
        let stated = baseline.lists(name) || requirements.types.contains_key(*name);
        let looked_up = match folders.get(*name) {
            Some(content) if !stated => content.as_str(),
            _ => name,
        };
        if baseline.lists(looked_up) {
            assert!(listed_in_baseline, "{name} is in the baseline file");
            assert_eq!(sample, None, "{name} is baseline and has no sample");
            counts.0 += 1;
        } else if let Some(requirement) = requirements.types.get(looked_up) {
            assert!(!listed_in_baseline, "{name}");
            let features: Vec<String> = requirement.features.iter().cloned().collect();
            let settings: Vec<String> = requirement.settings.iter().cloned().collect();
            assert_eq!(sample, Some(&(features, settings)), "{name}");
            counts.1 += 1;
        } else {
            assert!(
                !listed_in_baseline && sample.is_none(),
                "{name} is in neither file"
            );
            counts.2 += 1;
        }
    }
    assert_eq!(table.baseline.len(), counts.0);
    assert_eq!(table.samples.len(), counts.1);
    assert_eq!(counts.0 + counts.1 + counts.2, generated.len());
    println!(
        "generated types: {} baseline, {} sample, {} not stated",
        counts.0, counts.1, counts.2
    );
}

#[test]
fn the_committed_sources_are_those_of_the_files() {
    let (_, text) = generate(committed_sources());
    let table = parse(&text);
    let (requirements, baseline) = committed_files();
    let pairs = |sources: &[sf_typegen::type_requirements::Source]| -> Vec<(String, String)> {
        sources
            .iter()
            .map(|source| (source.api_version.clone(), source.label.clone()))
            .collect()
    };
    assert_eq!(table.requirement_sources, pairs(&requirements.sources));
    assert_eq!(table.baseline_sources, pairs(&baseline.sources));
}

/// A registry with four folder types and the types they hold, and one type that is no folder
/// type: `ZzBaseFolder` holds `ZzBaseContent`, `ZzSampleFolder` holds `ZzSampleContent`,
/// `ZzNeitherFolder` holds `ZzNeitherContent`, and `ZzOwnFolder` holds `ZzOwnContent`.
const FOLDER_REGISTRY: &str = r#"{
  "types": {
    "zzbasecontent": {"id": "zzbasecontent", "name": "ZzBaseContent", "directoryName": "a", "folderType": "zzbasefolder", "inFolder": true},
    "zzbasefolder": {"id": "zzbasefolder", "name": "ZzBaseFolder", "directoryName": "a", "folderContentType": "zzbasecontent"},
    "zzsamplecontent": {"id": "zzsamplecontent", "name": "ZzSampleContent", "directoryName": "b", "folderType": "zzsamplefolder", "inFolder": true},
    "zzsamplefolder": {"id": "zzsamplefolder", "name": "ZzSampleFolder", "directoryName": "b", "folderContentType": "zzsamplecontent"},
    "zzneithercontent": {"id": "zzneithercontent", "name": "ZzNeitherContent", "directoryName": "c", "folderType": "zzneitherfolder", "inFolder": true},
    "zzneitherfolder": {"id": "zzneitherfolder", "name": "ZzNeitherFolder", "directoryName": "c", "folderContentType": "zzneithercontent"},
    "zzowncontent": {"id": "zzowncontent", "name": "ZzOwnContent", "directoryName": "d", "folderType": "zzownfolder", "inFolder": true},
    "zzownfolder": {"id": "zzownfolder", "name": "ZzOwnFolder", "directoryName": "d", "folderContentType": "zzowncontent"},
    "zzplain": {"id": "zzplain", "name": "ZzPlain", "directoryName": "e"}
  },
  "suffixes": {},
  "strictDirectoryNames": {},
  "childTypes": {}
}"#;

/// The source line of [`FOLDER_REGISTRY`].
const FOLDER_REGISTRY_SOURCE: &str =
    "https://example.org/repository\n0123456789abcdef0123456789abcdef01234567\n";

/// The table of the fixture `requirement_folders` generated with [`FOLDER_REGISTRY`] when
/// `with_registry` is true, and without a registry otherwise. The baseline lists
/// `ZzBaseContent` and `ZzOwnFolder`. The requirements give `ZzSampleContent` and `ZzOwnContent`
/// each a sample definition, and none to `ZzNeitherContent` or to a folder type but `ZzOwnFolder`.
fn folder_table(with_registry: bool) -> Table {
    let requirements = requirements(
        &[
            ("ZzSampleContent", &["ZZSAMPLE"], &["zzSettings"]),
            ("ZzOwnContent", &["ZZCONTENT"], &[]),
        ],
        &["ZzNeitherFolder", "ZzSampleFolder"],
    );
    let baseline = baseline(&["ZzBaseContent", "ZzOwnFolder"], &[]);
    let mut declarations = sources([fixture_source("requirement_folders")])
        .with_requirements(requirements)
        .with_baseline(baseline);
    if with_registry {
        let registry = MetadataRegistry::parse(FOLDER_REGISTRY, FOLDER_REGISTRY_SOURCE)
            .unwrap_or_else(|error| panic!("{error}"));
        declarations = declarations.with_registry(registry.file);
    }
    parse(&generate(declarations).1)
}

#[test]
fn a_folder_type_whose_content_type_is_baseline_is_baseline() {
    let table = folder_table(true);
    assert!(table.baseline.contains(&"ZzBaseFolder".to_owned()));
    assert_eq!(table.sample("ZzBaseFolder"), None);
}

#[test]
fn a_folder_type_whose_content_type_has_a_sample_has_that_sample() {
    let table = folder_table(true);
    let expected = (strings(&["ZZSAMPLE"]), strings(&["zzSettings"]));
    assert_eq!(table.sample("ZzSampleContent"), Some(&expected));
    assert_eq!(table.sample("ZzSampleFolder"), Some(&expected));
    assert!(!table.baseline.contains(&"ZzSampleFolder".to_owned()));
}

#[test]
fn a_folder_type_whose_content_type_is_in_neither_file_is_not_listed() {
    let table = folder_table(true);
    assert!(!table.baseline.contains(&"ZzNeitherFolder".to_owned()));
    assert_eq!(table.sample("ZzNeitherFolder"), None);
}

#[test]
fn a_folder_type_a_file_states_by_its_own_name_keeps_that_statement() {
    let table = folder_table(true);
    assert!(table.baseline.contains(&"ZzOwnFolder".to_owned()));
    assert_eq!(table.sample("ZzOwnFolder"), None);
    assert_eq!(
        table.sample("ZzOwnContent"),
        Some(&(strings(&["ZZCONTENT"]), Vec::new()))
    );
}

#[test]
fn a_type_that_is_no_folder_type_is_looked_up_under_its_own_name() {
    let table = folder_table(true);
    assert!(!table.baseline.contains(&"ZzPlain".to_owned()));
    assert_eq!(table.sample("ZzPlain"), None);
    assert_eq!(
        table.baseline,
        strings(&["ZzBaseContent", "ZzBaseFolder", "ZzOwnFolder"])
    );
    assert_eq!(
        table.sampled(),
        ["ZzOwnContent", "ZzSampleContent", "ZzSampleFolder"]
    );
}

#[test]
fn without_a_registry_every_type_is_looked_up_under_its_own_name() {
    let table = folder_table(false);
    assert_eq!(table.baseline, strings(&["ZzBaseContent", "ZzOwnFolder"]));
    assert_eq!(table.sampled(), ["ZzOwnContent", "ZzSampleContent"]);
}
