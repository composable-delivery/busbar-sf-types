//! The document types of the registry's child types: which generated type parses a document
//! under a child type's name, and which children are left out.

use crate::generated::{fixture_source, parse_modules, reads_self_field, sources};
use sf_typegen::declarations::{
    DocumentType, Generation, OutputCrate, TypeKind, TypePath, UnparsedChild, UnparsedReason,
};
use sf_typegen::registry::{MetadataRegistry, RegistryFile};
use std::fs;
use syn::{ImplItem, Item};

const SOURCE: &str = "https://example.org/repository\n0123456789abcdef0123456789abcdef01234567\n";

/// A registry whose parents are `Translation`, `Holder` and `Orphan`, a name no declaration has.
///
/// The children of `Translation`:
///
/// - `FieldTranslation`: the element `fields`, with a unique id element;
/// - `RuleTranslation`: the element `rules` from its `xmlElementName`, with none;
/// - `TagOne` and `TagTwo`: both the element `tags`;
/// - `Mode`: a field that holds an enum;
/// - `Notes`: a field that holds strings;
/// - `Gap`: no field.
///
/// `Holder` has the child `Widget`, whose type is a component parsed under that name already.
const REGISTRY: &str = r#"{
  "types": {
    "translation": {
      "id": "translation", "name": "Translation", "directoryName": "translations",
      "children": {
        "types": {
          "fieldtranslation": {"id": "fieldtranslation", "name": "FieldTranslation", "directoryName": "fields", "uniqueIdElement": "name"},
          "ruletranslation": {"id": "ruletranslation", "name": "RuleTranslation", "directoryName": "ruleTranslations", "xmlElementName": "rules"},
          "tagone": {"id": "tagone", "name": "TagOne", "directoryName": "tags"},
          "tagtwo": {"id": "tagtwo", "name": "TagTwo", "directoryName": "tagTwos", "xmlElementName": "tags"},
          "mode": {"id": "mode", "name": "Mode", "directoryName": "mode"},
          "notes": {"id": "notes", "name": "Notes", "directoryName": "notes"},
          "gap": {"id": "gap", "name": "Gap", "directoryName": "gaps"}
        },
        "suffixes": {}
      }
    },
    "holder": {
      "id": "holder", "name": "Holder", "directoryName": "holders",
      "children": {
        "types": {"widget": {"id": "widget", "name": "Widget", "directoryName": "widgets"}},
        "suffixes": {}
      }
    },
    "orphan": {
      "id": "orphan", "name": "Orphan", "directoryName": "orphans",
      "children": {
        "types": {"orphanchild": {"id": "orphanchild", "name": "OrphanChild", "directoryName": "fields"}},
        "suffixes": {}
      }
    }
  },
  "suffixes": {},
  "strictDirectoryNames": {},
  "childTypes": {"fieldtranslation": "translation", "ruletranslation": "translation", "tagone": "translation", "tagtwo": "translation", "mode": "translation", "notes": "translation", "gap": "translation", "widget": "holder", "orphanchild": "orphan"}
}"#;

/// The registry, which must parse.
fn registry() -> MetadataRegistry {
    MetadataRegistry::parse(REGISTRY, SOURCE).unwrap_or_else(|error| panic!("{error}"))
}

/// What was generated from the fixture and the registry, and where.
struct Run {
    generation: Generation,
    output: tempfile::TempDir,
}

fn generate() -> Run {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source("registry_children")])
        .with_registry(registry().file)
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    Run { generation, output }
}

impl Run {
    /// The path of the generated type with the Salesforce name `name`.
    fn path_of(&self, name: &str) -> TypePath {
        let found = self
            .generation
            .types
            .iter()
            .find(|t| t.salesforce_name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no type named {name}"));
        TypePath {
            module: found.module.clone(),
            rust_name: found.rust_name.clone(),
        }
    }

    /// The text of the generated parser table.
    fn parser_table(&self) -> String {
        fs::read_to_string(self.output.path().join("dyn_component_parser.rs"))
            .expect("the parser table")
    }

    /// The arms of the parser table: name and the text of the body, without spaces.
    fn arms(&self) -> Vec<(String, String)> {
        let file = syn::parse_file(&self.parser_table()).expect("the table is Rust");
        let function = file
            .items
            .iter()
            .find_map(|item| match item {
                Item::Fn(function) if function.sig.ident == "parser" => Some(function),
                _ => None,
            })
            .expect("a function `parser`");
        let matched = function
            .block
            .stmts
            .iter()
            .find_map(|statement| match statement {
                syn::Stmt::Expr(syn::Expr::Match(matched), _) => Some(matched),
                _ => None,
            })
            .expect("a match");
        matched
            .arms
            .iter()
            .filter_map(|arm| {
                let syn::Pat::Lit(literal) = &arm.pat else {
                    return None;
                };
                let syn::Lit::Str(name) = &literal.lit else {
                    return None;
                };
                let body = &arm.body;
                let body = quote::quote!(#body)
                    .to_string()
                    .replace(' ', "")
                    .trim_matches(['{', '}'])
                    .to_owned();
                Some((name.value(), body))
            })
            .collect()
    }

    /// The `MetadataType` implementation for `rust_name`: the value of `METADATA_TYPE_NAME`
    /// and the body of `api_name`.
    fn metadata_type(&self, rust_name: &str) -> Option<(String, syn::Block)> {
        let modules = parse_modules(self.output.path());
        for file in modules.values() {
            for item in &file.items {
                let Item::Impl(implementation) = item else {
                    continue;
                };
                let Some((path, _)) = &implementation.trait_ else {
                    continue;
                };
                let for_type = matches!(
                    implementation.self_ty.as_ref(),
                    syn::Type::Path(p) if p.path.is_ident(rust_name)
                );
                if !for_type
                    || path
                        .segments
                        .last()
                        .is_none_or(|s| s.ident != "MetadataType")
                {
                    continue;
                }
                let mut name = None;
                let mut body = None;
                for member in &implementation.items {
                    match member {
                        ImplItem::Const(constant) if constant.ident == "METADATA_TYPE_NAME" => {
                            if let syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Str(text),
                                ..
                            }) = &constant.expr
                            {
                                name = Some(text.value());
                            }
                        }
                        ImplItem::Fn(function) if function.sig.ident == "api_name" => {
                            body = Some(function.block.clone());
                        }
                        _ => {}
                    }
                }
                return Some((name?, body?));
            }
        }
        None
    }
}

#[test]
fn a_child_type_makes_the_type_its_field_holds_a_document_type() {
    let run = generate();
    let expected = vec![
        DocumentType {
            name: "FieldTranslation".to_owned(),
            parent: "Translation".to_owned(),
            rust_type: run.path_of("FieldTranslation"),
        },
        DocumentType {
            name: "RuleTranslation".to_owned(),
            parent: "Translation".to_owned(),
            rust_type: run.path_of("RuleTranslation"),
        },
    ];
    assert_eq!(run.generation.document_types, expected);
}

#[test]
fn a_document_type_keeps_its_kind() {
    let run = generate();
    for name in ["FieldTranslation", "RuleTranslation"] {
        let t = run
            .generation
            .types
            .iter()
            .find(|t| t.salesforce_name.as_deref() == Some(name))
            .expect("the type");
        assert_eq!(t.kind, TypeKind::NestedValue, "{name}");
    }
}

#[test]
fn a_document_type_implements_metadata_type_under_the_child_types_name() {
    let run = generate();
    let (name, api_name) = run
        .metadata_type("FieldTranslation")
        .expect("a MetadataType implementation");
    assert_eq!(name, "FieldTranslation");
    assert!(reads_self_field(&api_name, "name"), "{api_name:?}");
}

#[test]
fn a_child_type_that_names_no_unique_id_element_has_no_api_name() {
    let run = generate();
    let (name, api_name) = run
        .metadata_type("RuleTranslation")
        .expect("a MetadataType implementation");
    assert_eq!(name, "RuleTranslation");
    assert_eq!(quote::quote!(#api_name).to_string(), "{ None }");
}

#[test]
fn a_type_that_is_not_a_document_type_implements_no_metadata_type() {
    let run = generate();
    for name in ["Tag", "Mode"] {
        assert!(run.metadata_type(name).is_none(), "{name}");
    }
}

#[test]
fn the_parser_table_has_an_arm_for_each_document_type_with_the_types_descriptor() {
    let run = generate();
    let arms = run.arms();
    for name in ["FieldTranslation", "RuleTranslation"] {
        let path = run.path_of(name);
        let arm = arms
            .iter()
            .find(|(arm_name, _)| arm_name == name)
            .unwrap_or_else(|| panic!("no arm for {name}"));
        let module = &path.module;
        assert_eq!(
            arm.1,
            format!("Some(super::entry::<crate::{module}::{name}>())"),
            "{name}"
        );
    }
    let names: Vec<&str> = arms.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "FieldTranslation",
            "Holder",
            "RuleTranslation",
            "Translation",
            "Widget"
        ]
    );
}

#[test]
fn a_child_type_is_left_out_with_the_reason() {
    let run = generate();
    let left_out = |name: &str, parent: &str, reason: UnparsedReason| UnparsedChild {
        name: name.to_owned(),
        parent: parent.to_owned(),
        reason,
    };
    let expected = vec![
        left_out("OrphanChild", "Orphan", UnparsedReason::ParentHasNoType),
        left_out(
            "Gap",
            "Translation",
            UnparsedReason::NoFieldForElement {
                element: "gaps".to_owned(),
            },
        ),
        left_out("Mode", "Translation", UnparsedReason::TypeIsAnEnum),
        left_out(
            "Notes",
            "Translation",
            UnparsedReason::FieldIsNotAType {
                element: "notes".to_owned(),
            },
        ),
        left_out(
            "TagOne",
            "Translation",
            UnparsedReason::TypeNamedTwice {
                names: vec!["TagOne".to_owned(), "TagTwo".to_owned()],
            },
        ),
        left_out(
            "TagTwo",
            "Translation",
            UnparsedReason::TypeNamedTwice {
                names: vec!["TagOne".to_owned(), "TagTwo".to_owned()],
            },
        ),
    ];
    assert_eq!(run.generation.unparsed_children, expected);
}

#[test]
fn a_child_type_that_is_parsed_under_its_own_name_already_is_neither_listed_nor_changed() {
    let run = generate();
    let (name, api_name) = run.metadata_type("Widget").expect("a component");
    assert_eq!(name, "Widget");
    assert!(reads_self_field(&api_name, "full_name"), "{api_name:?}");
    assert!(run
        .generation
        .document_types
        .iter()
        .all(|document| document.name != "Widget"));
    assert!(run
        .generation
        .unparsed_children
        .iter()
        .all(|child| child.name != "Widget"));
}

#[test]
fn without_a_registry_no_type_is_a_document_type() {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let generation = sources([fixture_source("registry_children")])
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"));
    assert!(generation.document_types.is_empty());
    assert!(generation.unparsed_children.is_empty());
}

#[test]
fn emitting_twice_gives_identical_text() {
    assert_eq!(generate().parser_table(), generate().parser_table());
}

/// A registry whose parents `ParentA` and `ParentB` each have a child `Item` held by a
/// different generated type, and whose parent `ParentC` has the child `Missing`, which has no
/// field and has the child `Deep`.
const SHARED_NAME_REGISTRY: &str = r#"{
  "types": {
    "parenta": {
      "id": "parenta", "name": "ParentA", "directoryName": "parentAs",
      "children": {
        "types": {"itema": {"id": "itema", "name": "Item", "directoryName": "items"}},
        "suffixes": {}
      }
    },
    "parentb": {
      "id": "parentb", "name": "ParentB", "directoryName": "parentBs",
      "children": {
        "types": {"itemb": {"id": "itemb", "name": "Item", "directoryName": "items"}},
        "suffixes": {}
      }
    },
    "parentc": {
      "id": "parentc", "name": "ParentC", "directoryName": "parentCs",
      "children": {
        "types": {
          "missing": {
            "id": "missing", "name": "Missing", "directoryName": "missing",
            "children": {
              "types": {"deep": {"id": "deep", "name": "Deep", "directoryName": "deep"}},
              "suffixes": {}
            }
          }
        },
        "suffixes": {}
      }
    }
  },
  "suffixes": {},
  "strictDirectoryNames": {},
  "childTypes": {"itema": "parenta", "itemb": "parentb", "missing": "parentc", "deep": "missing"}
}"#;

/// The generation from the shared-name registry. [`MetadataRegistry::parse`] refuses two types
/// of one name, so the file is deserialized directly, as a caller of
/// [`DeclarationSources::with_registry`](sf_typegen::declarations::DeclarationSources::with_registry)
/// may do.
fn generate_shared_names() -> Generation {
    let output = tempfile::tempdir().expect("a temporary output directory");
    let registry: RegistryFile =
        serde_json::from_str(SHARED_NAME_REGISTRY).expect("the registry file deserializes");
    sources([fixture_source("registry_shared_child_name")])
        .with_registry(registry)
        .generate(&OutputCrate::new(output.path()))
        .unwrap_or_else(|error| panic!("generating failed: {error}"))
}

#[test]
fn a_name_that_two_types_would_take_makes_neither_a_document_type() {
    let generation = generate_shared_names();
    assert_eq!(generation.document_types, []);
}

#[test]
fn a_name_that_two_types_would_take_is_reported_for_each_with_its_reason() {
    let generation = generate_shared_names();
    let taken: Vec<(&str, &str, &UnparsedReason)> = generation
        .unparsed_children
        .iter()
        .filter(|child| child.name == "Item")
        .map(|child| (child.name.as_str(), child.parent.as_str(), &child.reason))
        .collect();
    assert_eq!(
        taken,
        [
            (
                "Item",
                "ParentA",
                &UnparsedReason::NameTakenByAnotherDocument
            ),
            (
                "Item",
                "ParentB",
                &UnparsedReason::NameTakenByAnotherDocument
            ),
        ]
    );
}

#[test]
fn a_child_of_a_child_that_is_left_out_is_reported_with_the_reason_naming_that_child() {
    let generation = generate_shared_names();
    let deep = generation
        .unparsed_children
        .iter()
        .find(|child| child.name == "Deep")
        .expect("Deep is left out");
    assert_eq!(deep.parent, "Missing");
    assert_eq!(
        deep.reason,
        UnparsedReason::ParentLeftOut {
            parent: "Missing".to_owned()
        }
    );
}
