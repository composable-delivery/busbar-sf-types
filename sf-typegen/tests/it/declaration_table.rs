//! The declaration facts of a generation and the generated `declaration_table.rs` that states
//! them: which input declared each type, field and enum value, on a small set of inputs written
//! here and on the committed ones.

use crate::generated::{
    self, committed_generation, committed_sources, generate_error_from, package, sources,
    TEST_ADDITIONS_PATH, TEST_OMISSIONS_PATH,
};
use sf_typegen::declarations::{
    Change, DeclarationFacts, DeclarationFactsError, DeclarationSource, DeclarationSources,
    Declarer, FieldRow, Generation, GenerationError, InputKind, InputRow, OmissionBasis,
    OutputCrate, PackageManifestError, RevisionRow, TypeRow, GENERATOR_INPUT, XSI_VALUE_FIELDS,
};
use sf_typegen::schema_additions::{Omissions, SchemaAdditions};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The file the generator writes.
const TABLE_FILE: &str = "declaration_table.rs";

/// The declarations of the package `@zz/one`, whose `package.json` states the version 1.2.3.
const ONE: &str = "\
export type Metadata = { fullName?: string };
export type ZzStatus = 'Open' | 'Closed';
export type ZzKind = string;
export type ZzBase = Metadata & { count: number; label: string };
export type ZzWidget = ZzBase & { status?: ZzStatus; kind?: ZzKind; single: string; wrong?: string };
export type CustomMetadataValue = { field: string; value?: any };
";

/// The declarations of the package `zz-two`, which has no `package.json`.
const TWO: &str = "export type ZzOther = { name?: string };\n";

/// The schema additions of the small inputs.
const ADDITIONS: &str = r#"{
  "format": 1,
  "sources": [],
  "types": {
    "ZzGadget": {
      "elements": [{ "name": "size", "type": "int", "optional": false, "list": false }]
    }
  },
  "elements": {
    "ZzWidget": [{ "name": "note", "type": "string", "optional": true, "list": false }]
  },
  "enums": { "ZzKind": ["A", "B"] },
  "enum_values": { "ZzStatus": ["Pending"] },
  "numbers": { "ZzBase": { "count": "int" } },
  "lists": { "ZzWidget": ["single"] }
}"#;

/// The URL the omissions of the small inputs cite as an evidence.
const EVIDENCE_URL: &str = "https://example.com/project/widgets/One.widget";
/// The URL the omissions of the small inputs cite as a reference.
const REFERENCE_URL: &str = "https://example.com/client/options.ts#L1";

/// The omissions of the small inputs.
fn omissions_text() -> String {
    format!(
        r#"
[[type]]
name = "ZzOmitted"
evidence = "retrieve"

[[type.element]]
name = "part"
type = "string"
optional = true
list = false

[[element]]
on = "ZzWidget"
name = "extra"
type = "string"
optional = true
list = false
evidence = "{EVIDENCE_URL}"

[[attribute]]
on = "ZzOther"
name = "id"
type = "string"
optional = true
evidence = "retrieve"

[[enum]]
name = "ZzOmittedMode"
values = ["Fast"]
evidence = "{EVIDENCE_URL}"

[[enum_value]]
enum = "ZzStatus"
value = "Archived"
evidence = "retrieve"

[[correction]]
on = "ZzWidget"
name = "wrong"
declared = "string"
type = "boolean"
optional = true
list = false
evidence = "retrieve"

[[correction]]
on = "ZzBase"
name = "label"
declared = "string"
type = "string"
optional = true
list = false
reference = "{REFERENCE_URL}"
"#
    )
}

/// The small inputs, written under `root`: the package `@zz/one`, with its `package.json`
/// stated, and the package `zz-two`, with none.
fn small_packages(root: &Path) -> [DeclarationSource; 2] {
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        fs::create_dir_all(path.parent().expect("a file under the root"))
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        fs::write(&path, text).unwrap_or_else(|e| panic!("{file}: {e}"));
    };
    write(
        "one/package.json",
        r#"{"name": "@zz/one", "version": "1.2.3"}"#,
    );
    write("one/index.d.ts", ONE);
    write("two/index.d.ts", TWO);
    [
        DeclarationSource::all_under_root(package("@zz/one"), root.join("one"))
            .with_manifest(root.join("one/package.json")),
        DeclarationSource::all_under_root(package("zz-two"), root.join("two")),
    ]
}

/// The small inputs under `root`, with their additions and omissions.
fn small_sources(root: &Path) -> DeclarationSources {
    sources(small_packages(root))
        .with_additions(SchemaAdditions::from_json(ADDITIONS).expect("the additions"))
        .with_omissions(Omissions::from_toml(&omissions_text()).expect("the omissions"))
}

/// What generating `sources` reports, and the text of the table it writes.
fn generated(sources: &DeclarationSources) -> (Generation, String) {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE))
        .unwrap_or_else(|e| panic!("{TABLE_FILE}: {e}"));
    (generation, text)
}

/// The indices of the inputs of the small sources.
const ONE_INPUT: usize = 0;
const TWO_INPUT: usize = 1;
const ADDITIONS_INDEX: usize = 2;
const OMISSIONS_INDEX: usize = 3;
const GENERATOR_INDEX: usize = 4;

/// The declarer that is the input `input` alone.
fn input(input: usize) -> Declarer {
    Declarer { input, basis: None }
}

/// The declarer that is an entry of the omissions of the small inputs resting on `basis`.
fn omitted(basis: OmissionBasis) -> Declarer {
    Declarer {
        input: OMISSIONS_INDEX,
        basis: Some(basis),
    }
}

/// A field that `declared_by` declared and that each of `revised_by` revised.
fn field(declared_by: Declarer, revised_by: &[(Declarer, Change)]) -> FieldRow {
    FieldRow {
        declared_by,
        revised_by: revised_by
            .iter()
            .map(|(by, change)| RevisionRow {
                by: by.clone(),
                change: *change,
            })
            .collect(),
    }
}

/// The row of the type `name`, whose Salesforce name is its Rust name. The small inputs have
/// no categories, so every type but `CustomMetadataValue` is in the module `uncategorized`.
fn row(
    name: &str,
    declared_by: Declarer,
    fields: &[(&str, FieldRow)],
    values: &[(&str, Declarer)],
) -> TypeRow {
    let module = if name == "CustomMetadataValue" {
        "metadata::custommetadata"
    } else {
        "uncategorized"
    };
    TypeRow {
        module: module.to_owned(),
        rust_name: name.to_owned(),
        salesforce_name: Some(name.to_owned()),
        declared_by,
        fields: fields
            .iter()
            .map(|(name, row)| ((*name).to_owned(), row.clone()))
            .collect(),
        values: values
            .iter()
            .map(|(value, by)| ((*value).to_owned(), by.clone()))
            .collect(),
    }
}

#[test]
fn the_facts_of_small_inputs_state_each_declarer_and_each_revision() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let (generation, _) = generated(&small_sources(root.path()));
    let retrieve = || omitted(OmissionBasis::Retrieve);
    let evidence = || omitted(OmissionBasis::EvidenceUrl(EVIDENCE_URL.to_owned()));
    let reference = || omitted(OmissionBasis::ReferenceUrl(REFERENCE_URL.to_owned()));
    let label = field(input(ONE_INPUT), &[(reference(), Change::Corrected)]);
    let count = field(
        input(ONE_INPUT),
        &[(input(ADDITIONS_INDEX), Change::NumericKind)],
    );
    let expected = DeclarationFacts {
        inputs: vec![
            InputRow {
                kind: InputKind::Package,
                name: "@zz/one".to_owned(),
                version: Some("1.2.3".to_owned()),
            },
            InputRow {
                kind: InputKind::Package,
                name: "zz-two".to_owned(),
                version: None,
            },
            InputRow {
                kind: InputKind::WsdlAdditions,
                name: TEST_ADDITIONS_PATH.to_owned(),
                version: None,
            },
            InputRow {
                kind: InputKind::Omissions,
                name: TEST_OMISSIONS_PATH.to_owned(),
                version: None,
            },
            InputRow {
                kind: InputKind::Generator,
                name: GENERATOR_INPUT.to_owned(),
                version: None,
            },
        ],
        types: vec![
            row(
                "CustomMetadataValue",
                input(ONE_INPUT),
                &[(
                    "value",
                    field(
                        input(ONE_INPUT),
                        &[(input(GENERATOR_INDEX), Change::XsiValue)],
                    ),
                )],
                &[],
            ),
            row("Metadata", input(ONE_INPUT), &[], &[]),
            row(
                "ZzBase",
                input(ONE_INPUT),
                &[("count", count.clone()), ("label", label.clone())],
                &[],
            ),
            row("ZzGadget", input(ADDITIONS_INDEX), &[], &[]),
            row(
                "ZzKind",
                input(ONE_INPUT),
                &[],
                &[("A", input(ADDITIONS_INDEX)), ("B", input(ADDITIONS_INDEX))],
            ),
            row("ZzOmitted", retrieve(), &[], &[]),
            row("ZzOmittedMode", evidence(), &[], &[]),
            row(
                "ZzOther",
                input(TWO_INPUT),
                &[("@id", field(retrieve(), &[]))],
                &[],
            ),
            row(
                "ZzStatus",
                input(ONE_INPUT),
                &[],
                &[
                    ("Archived", retrieve()),
                    ("Pending", input(ADDITIONS_INDEX)),
                ],
            ),
            row(
                "ZzWidget",
                input(ONE_INPUT),
                &[
                    ("count", count),
                    ("extra", field(evidence(), &[])),
                    ("label", label),
                    ("note", field(input(ADDITIONS_INDEX), &[])),
                    (
                        "single",
                        field(input(ONE_INPUT), &[(input(ADDITIONS_INDEX), Change::List)]),
                    ),
                    (
                        "wrong",
                        field(input(ONE_INPUT), &[(retrieve(), Change::Corrected)]),
                    ),
                ],
                &[],
            ),
        ],
    };
    assert_eq!(generation.declarations, expected);
    assert_eq!(generation.unlisted_declarations, Vec::<String>::new());
}

#[test]
fn a_field_merged_in_from_a_base_keeps_the_declaration_of_the_base_and_no_other() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let (generation, _) = generated(&small_sources(root.path()));
    let named = |name: &str| {
        generation
            .declarations
            .types
            .iter()
            .find(|row| row.rust_name == name)
            .unwrap_or_else(|| panic!("{name} is generated"))
    };
    // `count` and `label` are members of `ZzBase`, which `ZzWidget` extends.
    for inherited in ["count", "label"] {
        assert_eq!(
            named("ZzWidget").fields[inherited],
            named("ZzBase").fields[inherited],
            "{inherited}"
        );
    }
    // `single` and `wrong` are members of `ZzWidget` alone.
    let base: Vec<&str> = named("ZzBase").fields.keys().map(String::as_str).collect();
    assert_eq!(base, ["count", "label"]);
}

/// One token of the table text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Text(String),
    Number(usize),
    Word(String),
    Punctuation(char),
}

/// The tokens of the table text after its comment lines.
fn tokens(text: &str) -> Vec<Token> {
    let body: String = text
        .lines()
        .filter(|line| !line.starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n");
    let mut tokens = Vec::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut literal = String::new();
                loop {
                    match chars.next().expect("a closed string literal") {
                        '"' => break,
                        '\\' => match chars.next().expect("an escaped character") {
                            escaped @ ('"' | '\\') => literal.push(escaped),
                            other => panic!("the escape \\{other} is not read by this test"),
                        },
                        other => literal.push(other),
                    }
                }
                tokens.push(Token::Text(literal));
            }
            c if c.is_ascii_digit() => {
                let mut digits = String::from(c);
                while let Some(next) = chars.next_if(char::is_ascii_digit) {
                    digits.push(next);
                }
                tokens.push(Token::Number(digits.parse().expect("an index")));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut word = String::from(c);
                while let Some(next) =
                    chars.next_if(|next| next.is_ascii_alphanumeric() || "_:!".contains(*next))
                {
                    word.push(next);
                }
                tokens.push(Token::Word(word));
            }
            c if c.is_whitespace() => {}
            c => tokens.push(Token::Punctuation(c)),
        }
    }
    tokens
}

/// A reader of the tokens of the table text.
struct Reader {
    tokens: std::vec::IntoIter<Token>,
    /// The next token, read ahead.
    next: Option<Token>,
}

impl Reader {
    fn new(text: &str) -> Self {
        let mut tokens = tokens(text).into_iter();
        let next = tokens.next();
        Self { tokens, next }
    }

    fn take(&mut self) -> Token {
        let token = self.next.take().expect("the table does not end here");
        self.next = self.tokens.next();
        token
    }

    fn peek(&self) -> &Token {
        self.next.as_ref().expect("the table does not end here")
    }

    fn at(&self, punctuation: char) -> bool {
        *self.peek() == Token::Punctuation(punctuation)
    }

    fn at_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Word(next) if next == word)
    }

    fn expect(&mut self, punctuation: char) {
        let token = self.take();
        assert_eq!(token, Token::Punctuation(punctuation));
    }

    fn word(&mut self) -> String {
        match self.take() {
            Token::Word(word) => word,
            other => panic!("a word was expected, not {other:?}"),
        }
    }

    fn expect_word(&mut self, word: &str) {
        assert_eq!(self.word(), word);
    }

    fn text(&mut self) -> String {
        match self.take() {
            Token::Text(text) => text,
            other => panic!("a string was expected, not {other:?}"),
        }
    }

    fn number(&mut self) -> usize {
        match self.take() {
            Token::Number(number) => number,
            other => panic!("an index was expected, not {other:?}"),
        }
    }

    /// A source: an index, or an index with what an entry of the omissions rests on.
    fn declarer(&mut self) -> Declarer {
        if !self.at('(') {
            return input(self.number());
        }
        self.expect('(');
        let input = self.number();
        let basis = match self.word().as_str() {
            "retrieve" => OmissionBasis::Retrieve,
            "evidence" => OmissionBasis::EvidenceUrl(self.text()),
            "reference" => OmissionBasis::ReferenceUrl(self.text()),
            other => panic!("{other} is no basis"),
        };
        self.expect(')');
        Declarer {
            input,
            basis: Some(basis),
        }
    }

    fn change(&mut self) -> Change {
        match self.word().as_str() {
            "NumericKind" => Change::NumericKind,
            "List" => Change::List,
            "Corrected" => Change::Corrected,
            "XsiValue" => Change::XsiValue,
            "TextKind" => Change::TextKind,
            other => panic!("{other} is no change"),
        }
    }
}

/// What the table text states: its inputs, its default, and its rows by module and Rust name.
/// The table states no Salesforce name, so a row read from it has none.
struct Table {
    inputs: Vec<InputRow>,
    /// The default the table states; a table that states none has a row for every type.
    default: Option<Declarer>,
    rows: BTreeMap<(String, String), TypeRow>,
}

/// Reads the table text, which is one invocation of the macro `declaration_statics`.
fn table(text: &str) -> Table {
    let mut reader = Reader::new(text);
    reader.expect_word("crate::descriptor::declaration_statics!");
    reader.expect('{');
    reader.expect_word("inputs");
    reader.expect('{');
    let mut inputs = Vec::new();
    while !reader.at('}') {
        let kind = match reader.word().as_str() {
            "package" => InputKind::Package,
            "declaration_directory" => InputKind::DeclarationDirectory,
            "wsdl_additions" => InputKind::WsdlAdditions,
            "omissions" => InputKind::Omissions,
            "text_kinds" => InputKind::TextKinds,
            "generator" => InputKind::Generator,
            other => panic!("{other} is no kind of input"),
        };
        let name = reader.text();
        let version = (!reader.at(',')).then(|| reader.text());
        reader.expect(',');
        inputs.push(InputRow {
            kind,
            name,
            version,
        });
    }
    reader.expect('}');
    let default = reader.at_word("default").then(|| {
        reader.expect_word("default");
        reader.declarer()
    });
    let numeric_kind_by = reader.at_word("numeric_kind_by").then(|| {
        reader.expect_word("numeric_kind_by");
        reader.declarer()
    });
    reader.expect_word("types");
    reader.expect('{');
    let mut rows = BTreeMap::new();
    let mut keys = Vec::new();
    while !reader.at('}') {
        let key = (reader.text(), reader.text());
        let declared_by = reader.declarer();
        let mut fields = BTreeMap::new();
        let mut values = BTreeMap::new();
        if reader.at('{') {
            reader.expect('{');
            while !reader.at('}') {
                reader.expect('(');
                let name = reader.text();
                let declared_by = reader.declarer();
                let mut revised_by = Vec::new();
                if reader.at_word("numeric_kind") {
                    reader.expect_word("numeric_kind");
                    revised_by.push(RevisionRow {
                        by: numeric_kind_by
                            .clone()
                            .expect("the table has numeric_kind_by"),
                        change: Change::NumericKind,
                    });
                } else if reader.at('[') {
                    reader.expect('[');
                    while !reader.at(']') {
                        let by = reader.declarer();
                        let change = reader.change();
                        revised_by.push(RevisionRow { by, change });
                        if reader.at(',') {
                            reader.expect(',');
                        }
                    }
                    reader.expect(']');
                }
                reader.expect(')');
                let row = FieldRow {
                    declared_by,
                    revised_by,
                };
                assert!(fields.insert(name.clone(), row).is_none(), "{key:?}.{name}");
            }
            reader.expect('}');
            reader.expect('{');
            while !reader.at('}') {
                reader.expect('(');
                let value = reader.text();
                let by = reader.declarer();
                reader.expect(')');
                assert!(
                    values.insert(value.clone(), by).is_none(),
                    "{key:?}: {value}"
                );
            }
            reader.expect('}');
        }
        reader.expect(',');
        keys.push(key.clone());
        let row = TypeRow {
            module: key.0.clone(),
            rust_name: key.1.clone(),
            salesforce_name: None,
            declared_by,
            fields,
            values,
        };
        rows.insert(key, row);
    }
    reader.expect('}');
    reader.expect('}');
    assert!(reader.next.is_none(), "the table ends after its invocation");
    assert!(
        keys.windows(2).all(|pair| pair[0] < pair[1]),
        "the rows are in strictly ascending order"
    );
    Table {
        inputs,
        default,
        rows,
    }
}

/// Asserts that the table `text` states `facts`: the same inputs, and for every type the row
/// of the facts, where a type without a row is declared by the default with no field and no
/// value to state. Returns the number of rows of the table.
fn assert_states(text: &str, facts: &DeclarationFacts) -> usize {
    let table = table(text);
    assert_eq!(table.inputs, facts.inputs);
    assert_eq!(table.default, facts.default_declarer());
    let mut stated = 0;
    for row in &facts.types {
        let key = (row.module.clone(), row.rust_name.clone());
        let expected = TypeRow {
            salesforce_name: None,
            ..row.clone()
        };
        let found = match (table.rows.get(&key), &table.default) {
            (Some(found), default) => {
                stated += 1;
                assert!(
                    default.as_ref() != Some(&found.declared_by)
                        || !found.fields.is_empty()
                        || !found.values.is_empty(),
                    "{key:?} restates the default"
                );
                found.clone()
            }
            (None, Some(default)) => TypeRow {
                declared_by: default.clone(),
                fields: BTreeMap::new(),
                values: BTreeMap::new(),
                ..expected.clone()
            },
            (None, None) => panic!("{key:?} has no row, and the table states no default"),
        };
        assert_eq!(found, expected, "{key:?}");
    }
    assert_eq!(stated, table.rows.len(), "every row is a generated type");
    stated
}

#[test]
fn the_table_of_the_small_inputs_states_their_facts_with_the_default_left_out() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let (generation, text) = generated(&small_sources(root.path()));
    // `@zz/one` declares the most types, and `Metadata` is the one type of it with no field
    // and no value to state.
    assert_eq!(
        generation.declarations.default_declarer(),
        Some(input(ONE_INPUT))
    );
    assert_eq!(assert_states(&text, &generation.declarations), 9);
    assert!(text.contains("    numeric_kind_by 2\n"), "{text}");
    assert!(text.contains("(\"count\" 0 numeric_kind)"), "{text}");
}

#[test]
fn the_table_of_the_committed_inputs_states_their_facts() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = committed_sources()
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|e| panic!("generating the committed inputs failed: {e}"));
    let text = fs::read_to_string(output.path().join(TABLE_FILE)).expect("the table");
    let committed = fs::read_to_string(
        workspace_root()
            .join("crates/sf-types/src")
            .join(TABLE_FILE),
    )
    .expect("the committed table");
    assert_eq!(text, committed, "the committed table is the generated one");
    assert_states(&text, &generation.declarations);
}

/// The workspace root.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The version that the file `manifest` of the workspace, the `package.json` of `name`, states.
fn stated_version(manifest: &str, name: &str) -> String {
    let path = workspace_root().join(manifest);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let manifest: serde_json::Value = serde_json::from_str(&text).expect("a package manifest");
    assert_eq!(manifest["name"].as_str(), Some(name));
    manifest["version"]
        .as_str()
        .unwrap_or_else(|| panic!("{name} states a version"))
        .to_owned()
}

/// The indices of the inputs of the committed sources.
const TYPES_INPUT: usize = 0;
const COMMITTED_ADDITIONS: usize = 3;
const COMMITTED_OMISSIONS: usize = 4;
const COMMITTED_TEXT_KINDS: usize = 5;
const COMMITTED_GENERATOR: usize = 6;

#[test]
fn the_committed_inputs_are_the_packages_the_directory_the_three_files_and_the_generator() {
    let generation = committed_generation();
    let facts = &generation.declarations;
    let package = |name: &str, manifest: &str| InputRow {
        kind: InputKind::Package,
        name: name.to_owned(),
        version: Some(stated_version(manifest, name)),
    };
    let named = |kind: InputKind, name: &str| InputRow {
        kind,
        name: name.to_owned(),
        version: None,
    };
    assert_eq!(
        facts.inputs,
        [
            package("@salesforce/types", generated::COMMITTED_TYPES_MANIFEST),
            package(
                "@salesforce/packaging",
                generated::COMMITTED_PACKAGING_MANIFEST
            ),
            named(
                InputKind::DeclarationDirectory,
                generated::COMMITTED_DECLARATIONS
            ),
            named(InputKind::WsdlAdditions, generated::COMMITTED_ADDITIONS),
            named(InputKind::Omissions, generated::COMMITTED_OMISSIONS),
            named(InputKind::TextKinds, generated::COMMITTED_TEXT_KINDS),
            named(InputKind::Generator, GENERATOR_INPUT),
        ]
    );
    assert!(workspace_root()
        .join(generated::COMMITTED_DECLARATIONS)
        .is_dir());
    for input in [
        generated::COMMITTED_ADDITIONS,
        generated::COMMITTED_OMISSIONS,
        generated::COMMITTED_TEXT_KINDS,
    ] {
        assert!(workspace_root().join(input).is_file(), "{input}");
    }
    assert!(workspace_root()
        .join(GENERATOR_INPUT)
        .join("Cargo.toml")
        .is_file());
    let rows: BTreeSet<(&str, &str)> = facts
        .types
        .iter()
        .map(|row| (row.module.as_str(), row.rust_name.as_str()))
        .collect();
    let types: BTreeSet<(&str, &str)> = generation
        .types
        .iter()
        .map(|t| (t.module.as_str(), t.rust_name.as_str()))
        .collect();
    assert_eq!(rows, types);
    assert_eq!(facts.types.len(), generation.types.len());
}

/// The rows of the committed facts whose Salesforce name is `name`, of which there is one.
fn named(name: &str) -> &'static TypeRow {
    let mut rows = committed_generation()
        .declarations
        .types
        .iter()
        .filter(|row| row.salesforce_name.as_deref() == Some(name));
    let row = rows.next().unwrap_or_else(|| panic!("{name} is generated"));
    assert!(rows.next().is_none(), "{name} names one type");
    row
}

/// The revisions of the field `field` of the committed type `name`; empty for a field with
/// no row.
fn revisions(name: &str, field: &str) -> Vec<RevisionRow> {
    named(name)
        .fields
        .get(field)
        .map(|row| row.revised_by.clone())
        .unwrap_or_default()
}

/// The declarer of the field `field` of the committed type `name`: the type's, for a field
/// with no row.
fn field_declarer(name: &str, field: &str) -> Declarer {
    let row = named(name);
    row.fields.get(field).map_or_else(
        || row.declared_by.clone(),
        |field| field.declared_by.clone(),
    )
}

#[test]
fn every_entry_of_the_committed_additions_is_stated_as_the_additions_wrote_it() {
    let sources = committed_sources();
    let additions = sources.additions().expect("the committed additions");
    let by_additions = input(COMMITTED_ADDITIONS);
    for name in additions.types.keys() {
        assert_eq!(named(name).declared_by, by_additions, "{name}");
    }
    for (name, values) in &additions.enums {
        // An enumeration that a package declares as a string keeps the package as its
        // declarer, and takes every value from the additions.
        let row = named(name);
        if row.declared_by != by_additions {
            assert_eq!(row.declared_by.basis, None, "{name}");
            for value in values {
                assert_eq!(
                    row.values.get(value),
                    Some(&by_additions),
                    "{name}: {value}"
                );
            }
        }
    }
    for (name, elements) in &additions.elements {
        for element in elements {
            assert_eq!(
                field_declarer(name, &element.name),
                by_additions,
                "{name}.{}",
                element.name
            );
        }
    }
    for (name, values) in &additions.enum_values {
        for value in values {
            assert_eq!(
                named(name).values.get(value),
                Some(&by_additions),
                "{name}: {value}"
            );
        }
    }
    let revised = |change: Change| RevisionRow {
        by: by_additions.clone(),
        change,
    };
    for (name, numbers) in &additions.numbers {
        for field in numbers.keys() {
            assert!(
                revisions(name, field).contains(&revised(Change::NumericKind)),
                "{name}.{field}"
            );
        }
    }
    for (name, lists) in &additions.lists {
        for field in lists {
            assert!(
                revisions(name, field).contains(&revised(Change::List)),
                "{name}.{field}"
            );
        }
    }
    // Nothing else is stated as the additions': every type they declared is one of their
    // `types` or `enums`, or a struct the generator wrote for an inline object of one.
    let declared: BTreeSet<&str> = additions
        .types
        .keys()
        .chain(additions.enums.keys())
        .map(String::as_str)
        .collect();
    let stated: BTreeSet<&str> = committed_generation()
        .declarations
        .types
        .iter()
        .filter(|row| row.declared_by == by_additions)
        .filter_map(|row| row.salesforce_name.as_deref())
        .collect();
    assert_eq!(
        stated.difference(&declared).collect::<Vec<_>>(),
        Vec::<&&str>::new()
    );
    assert!(additions
        .types
        .keys()
        .all(|name| stated.contains(name.as_str())));
}

/// What the committed omissions entry with `evidence` and `reference` rests on.
fn basis(evidence: &str, reference: &str) -> Declarer {
    let basis = match (evidence, reference) {
        ("retrieve", "") => OmissionBasis::Retrieve,
        (url, "") => OmissionBasis::EvidenceUrl(url.to_owned()),
        ("", url) => OmissionBasis::ReferenceUrl(url.to_owned()),
        both => panic!("an entry states an evidence or a reference, not {both:?}"),
    };
    Declarer {
        input: COMMITTED_OMISSIONS,
        basis: Some(basis),
    }
}

#[test]
fn every_entry_of_the_committed_omissions_is_stated_with_what_it_rests_on() {
    let sources = committed_sources();
    let omissions = sources.omissions().expect("the committed omissions");
    let mut bases = BTreeSet::new();
    let mut expect = |found: Option<&Declarer>, entry: String, expected: Declarer| {
        assert_eq!(found, Some(&expected), "{entry}");
        bases.insert(format!("{:?}", expected.basis));
    };
    for entry in &omissions.types {
        expect(
            Some(&named(&entry.name).declared_by),
            entry.entry(),
            basis(&entry.evidence, ""),
        );
    }
    for entry in &omissions.enums {
        let row = named(&entry.name);
        let by = basis(&entry.evidence, "");
        if row.declared_by == by {
            expect(Some(&row.declared_by), entry.entry(), by);
        } else {
            // A package declares the enumeration as a string: every value is the entry's.
            for value in &entry.values {
                expect(row.values.get(value), entry.entry(), by.clone());
            }
        }
    }
    for entry in &omissions.elements {
        let found = field_declarer(&entry.on, &entry.name);
        expect(Some(&found), entry.entry(), basis(&entry.evidence, ""));
    }
    for entry in &omissions.attributes {
        let found = field_declarer(&entry.on, &format!("@{}", entry.name));
        expect(Some(&found), entry.entry(), basis(&entry.evidence, ""));
    }
    for entry in &omissions.enum_values {
        let found = named(&entry.enum_name).values.get(&entry.value);
        expect(found, entry.entry(), basis(&entry.evidence, ""));
    }
    for entry in &omissions.corrections {
        let by = basis(&entry.evidence, &entry.reference);
        let corrected = RevisionRow {
            by: by.clone(),
            change: Change::Corrected,
        };
        assert!(
            revisions(&entry.on, &entry.name).contains(&corrected),
            "{}",
            entry.entry()
        );
        bases.insert(format!("{:?}", by.basis));
    }
    // Nothing else is stated as an entry of the omissions: each basis the facts hold is the
    // basis of an entry read above.
    let facts = &committed_generation().declarations;
    let stated = facts.types.iter().flat_map(|row| {
        let fields = row.fields.values().flat_map(|field| {
            std::iter::once(&field.declared_by).chain(field.revised_by.iter().map(|r| &r.by))
        });
        std::iter::once(&row.declared_by)
            .chain(fields)
            .chain(row.values.values())
    });
    for declarer in stated {
        assert_eq!(
            declarer.input == COMMITTED_OMISSIONS,
            declarer.basis.is_some(),
            "{declarer:?}"
        );
        if declarer.basis.is_some() {
            assert!(
                bases.contains(&format!("{:?}", declarer.basis)),
                "{declarer:?}"
            );
        }
    }
}

#[test]
fn every_entry_of_the_committed_text_kinds_is_a_revision_and_no_other_field_has_one() {
    let sources = committed_sources();
    let entries = sources.text_kinds().expect("the committed text kinds");
    let revision = RevisionRow {
        by: input(COMMITTED_TEXT_KINDS),
        change: Change::TextKind,
    };
    for entry in entries.fields() {
        assert!(
            revisions(&entry.type_name, &entry.field).contains(&revision),
            "{}",
            entry.name()
        );
    }
    let revised: BTreeSet<String> = committed_generation()
        .declarations
        .types
        .iter()
        .flat_map(|row| {
            row.fields
                .iter()
                .filter(|(_, field)| {
                    field
                        .revised_by
                        .iter()
                        .any(|r| r.change == Change::TextKind)
                })
                .map(|(name, _)| format!("{}.{name}", row.salesforce_name.as_deref().unwrap_or("")))
        })
        .collect();
    let listed: BTreeSet<String> = entries.fields().iter().map(|entry| entry.name()).collect();
    assert_eq!(revised, listed);
}

#[test]
fn the_generator_declares_the_settings_container_and_makes_the_listed_fields_xsi_values() {
    let facts = &committed_generation().declarations;
    let by_generator = input(COMMITTED_GENERATOR);
    let declared: Vec<&str> = facts
        .types
        .iter()
        .filter(|row| row.declared_by == by_generator)
        .map(|row| row.rust_name.as_str())
        .collect();
    assert_eq!(declared, ["ScratchOrgSettings"]);
    let made: BTreeSet<(&str, &str)> = facts
        .types
        .iter()
        .flat_map(|row| {
            row.fields
                .iter()
                .filter(|(_, field)| {
                    field
                        .revised_by
                        .iter()
                        .any(|r| r.change == Change::XsiValue)
                })
                .map(|(name, _)| (row.salesforce_name.as_deref().unwrap_or(""), name.as_str()))
        })
        .collect();
    let listed: BTreeSet<(&str, &str)> = XSI_VALUE_FIELDS.iter().copied().collect();
    assert_eq!(made, listed);
    for (name, field) in XSI_VALUE_FIELDS {
        assert_eq!(
            revisions(name, field),
            [RevisionRow {
                by: by_generator.clone(),
                change: Change::XsiValue
            }]
        );
    }
}

#[test]
fn a_field_a_committed_additions_type_takes_from_a_package_base_is_the_package_s() {
    let sources = committed_sources();
    let additions = sources.additions().expect("the committed additions");
    let based: Vec<&String> = additions
        .types
        .iter()
        .filter(|(_, added)| added.base.as_deref() == Some("Metadata"))
        .map(|(name, _)| name)
        .collect();
    assert!(!based.is_empty(), "the additions declare a component");
    assert_eq!(named("Metadata").declared_by, input(TYPES_INPUT));
    for name in based {
        // `fullName` is a member of `Metadata`, so the row states it as the package's.
        assert_eq!(
            named(name).fields.get("fullName"),
            Some(&field(input(TYPES_INPUT), &[])),
            "{name}"
        );
        // An element of the added type itself is the type's, so it has no row.
        let own = additions.types[name].elements.first();
        if let Some(own) = own {
            assert_eq!(
                named(name).fields.get(&own.name),
                None,
                "{name}.{}",
                own.name
            );
        }
    }
}

#[test]
fn every_committed_additions_and_omissions_entry_names_something_generated() {
    assert_eq!(
        committed_generation().unlisted_declarations,
        Vec::<String>::new()
    );
}

/// The small packages under `root` with the omissions `toml`.
fn with_omissions(root: &Path, toml: &str) -> DeclarationSources {
    sources(small_packages(root)).with_omissions(Omissions::from_toml(toml).expect("the omissions"))
}

/// The error of generating `sources`, which must be one of the declaration facts.
fn facts_error(sources: DeclarationSources) -> DeclarationFactsError {
    match generate_error_from(sources) {
        GenerationError::DeclarationFacts(error) => error,
        other => panic!("an error of the declaration facts was expected, not {other:?}"),
    }
}

#[test]
fn an_evidence_that_is_neither_the_retrieve_nor_an_https_url_is_refused() {
    for evidence in [
        "API 68.0, ExampleSettings",
        "http://example.com/a",
        "https://",
        "Retrieve",
    ] {
        let root = tempfile::tempdir().expect("a temporary input directory");
        let toml = format!("[[type]]\nname = \"ZzOmitted\"\nevidence = \"{evidence}\"\n");
        let error = facts_error(with_omissions(root.path(), &toml));
        assert!(
            matches!(
                &error,
                DeclarationFactsError::OmissionBasis { entry, evidence: found, reference }
                    if entry == "type `ZzOmitted`" && found == evidence && reference.is_empty()
            ),
            "{error:?}"
        );
    }
}

#[test]
fn a_correction_that_states_an_evidence_and_a_reference_is_refused() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let toml = format!(
        "[[correction]]\non = \"ZzBase\"\nname = \"label\"\ndeclared = \"string\"\n\
         type = \"string\"\noptional = true\nlist = false\nevidence = \"retrieve\"\n\
         reference = \"{REFERENCE_URL}\"\n"
    );
    let error = facts_error(with_omissions(root.path(), &toml));
    assert!(
        matches!(
            &error,
            DeclarationFactsError::OmissionBasis { entry, evidence, reference }
                if entry == "correction `ZzBase.label`"
                    && evidence == "retrieve"
                    && reference == REFERENCE_URL
        ),
        "{error:?}"
    );
}

#[test]
fn a_stated_package_manifest_that_does_not_parse_or_is_missing_fails_the_generation() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let packages = small_packages(root.path());
    let manifest = root.path().join("one/package.json");
    fs::write(&manifest, "{ not json").expect("the manifest is written");
    let error = facts_error(sources(packages.clone()));
    assert!(
        matches!(
            &error,
            DeclarationFactsError::PackageManifest {
                package,
                path,
                source: PackageManifestError::Parse(_),
            } if package == "@zz/one" && *path == manifest
        ),
        "{error:?}"
    );
    fs::remove_file(&manifest).expect("the manifest is removed");
    let error = facts_error(sources(packages));
    assert!(
        matches!(
            &error,
            DeclarationFactsError::PackageManifest {
                package,
                path,
                source: PackageManifestError::Read(_),
            } if package == "@zz/one" && *path == manifest
        ),
        "{error:?}"
    );
}

#[test]
fn additions_with_an_entry_and_no_path_fail_the_generation() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let unnamed = DeclarationSources::new(small_packages(root.path()))
        .expect("two packages")
        .with_additions(SchemaAdditions::from_json(ADDITIONS).expect("the additions"));
    let error = facts_error(unnamed);
    assert!(
        matches!(
            &error,
            DeclarationFactsError::UnstatedPath {
                input: InputKind::WsdlAdditions
            }
        ),
        "{error:?}"
    );
}

#[test]
fn files_that_are_not_given_or_are_empty_are_no_inputs() {
    let root = tempfile::tempdir().expect("a temporary input directory");
    let kinds = |sources: &DeclarationSources| -> Vec<InputKind> {
        let (generation, _) = generated(sources);
        generation
            .declarations
            .inputs
            .iter()
            .map(|input| input.kind)
            .collect()
    };
    let packages_and_generator = [InputKind::Package, InputKind::Package, InputKind::Generator];
    assert_eq!(
        kinds(&sources(small_packages(root.path()))),
        packages_and_generator
    );
    let empty = sources(small_packages(root.path()))
        .with_additions(SchemaAdditions::default())
        .with_omissions(Omissions::default());
    assert_eq!(kinds(&empty), packages_and_generator);
}
