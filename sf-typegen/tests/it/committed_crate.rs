//! Measured gate on the committed generated crate `crates/sf-types/src`, read as parsed items.
//!
//! Before (measured by these tests on the committed sources, 2026-11-18): 2,663 of 12,747
//! struct fields mention `serde_json::Value`, and 1,523 of the 1,537 `MetadataType`
//! implementations have an `api_name` whose body is `None`.
//!
//! The ceilings come from a census of the declaration files the committed crate was generated
//! from (`@salesforce/types` 1.7.3 `lib/metadata.d.ts` and `@salesforce/packaging` 4.25.1
//! `lib/interfaces/*.d.ts`, the versions `package-lock.json` pins), with base members merged.

use crate::generated::{
    committed_categorizer, committed_generation, descriptor_statics_of_kind, has_cycle, is_none,
    metadata_type_impl_names, metadata_type_impls, parse_modules, settings_descriptor_members,
    settings_type_member_names,
};
use sf_typegen::categorizer::IgnoredFeatures;
use sf_typegen::declarations::{BASELINE_FILE, REQUIREMENTS_FILE, REQUIREMENT_CATEGORIES_FILE};
use sf_typegen::type_requirements::{BaselineTypes, TypeRequirements};
use sf_typegen::ABSTRACT_METADATA_BASES;
use std::collections::BTreeMap;
use std::path::Path;
use syn::visit::Visit;
use syn::{File, Item};

/// Fields that may stay `serde_json::Value`: 80 merged fields whose TypeScript type names no
/// type the inputs declare as an interface, alias or string-literal union (types imported
/// from other npm packages such as `Connection` and `SfProject`, `any`, `unknown`,
/// namespace-qualified names), plus 106 fields that name an alias the census could not
/// classify as a struct or an enum. The census's 65 `Date` fields are `TemporalValue` and
/// its 20 inline object literals are generated structs, so neither counts.
const VALUE_FIELD_CEILING: usize = 186;

/// The committed generated crate, without the hand-written exemplar of the generator's output.
fn committed_modules() -> BTreeMap<String, File> {
    let mut modules =
        parse_modules(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/sf-types/src"));
    modules.remove("crate::descriptor::exemplar");
    modules
}

/// Whether a type mentions `serde_json::Value` anywhere, including inside generic arguments.
fn mentions_value(ty: &syn::Type) -> bool {
    struct Finder(bool);
    impl<'ast> Visit<'ast> for Finder {
        fn visit_path(&mut self, path: &'ast syn::Path) {
            let idents: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
            self.0 |= idents.ends_with(&["serde_json".to_owned(), "Value".to_owned()]);
            syn::visit::visit_path(self, path);
        }
    }
    let mut finder = Finder(false);
    finder.visit_type(ty);
    finder.0
}

#[test]
fn value_fields_in_the_committed_crate_are_at_most_the_unresolvable_by_design() {
    let modules = committed_modules();
    let fields: Vec<&syn::Field> = modules
        .values()
        .flat_map(|file| file.items.iter())
        .filter_map(|item| match item {
            Item::Struct(s) => Some(s.fields.iter()),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(fields.len() > 10_000, "read only {} fields", fields.len());
    let value_fields = fields.iter().filter(|f| mentions_value(&f.ty)).count();
    assert!(
        value_fields <= VALUE_FIELD_CEILING,
        "{value_fields} of {} struct fields mention serde_json::Value; ceiling {VALUE_FIELD_CEILING}",
        fields.len()
    );
}

#[test]
fn none_api_names_in_the_committed_crate_are_at_most_the_types_with_no_metadata_base() {
    let modules = committed_modules();
    let impls = metadata_type_impls(&modules);
    assert!(
        impls.len() > 500,
        "read only {} implementations",
        impls.len()
    );
    let none = impls.iter().filter(|(_, body)| is_none(body)).count();
    assert_eq!(
        none,
        0,
        "{none} of {} MetadataType::api_name implementations are None; only a type whose base \
         chain reaches Metadata, and so has full_name, implements MetadataType",
        impls.len()
    );
}

/// The types that are not metadata components or settings types and have a `MetadataType`
/// implementation, because a child type of the registry is parsed into each (see
/// `DeclarationSources::with_registry`).
const DOCUMENT_TYPES: &[&str] = &["CustomFieldTranslation"];

/// `SettingsType::MEMBER_NAME` and `TypeDescriptor::settings_member` are two generated
/// literals of one fact. Every settings descriptor has a member, every settings type
/// implements `SettingsType`, and the two names agree.
#[test]
fn every_settings_type_has_a_member_name_equal_to_the_settings_member_of_its_descriptor() {
    let modules = committed_modules();
    let descriptors = settings_descriptor_members(&modules);
    let without_member: Vec<&str> = descriptors
        .iter()
        .filter(|(_, member)| member.is_none())
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(
        without_member.is_empty(),
        "settings descriptors without a settings_member: {without_member:?}"
    );
    assert!(!descriptors.is_empty(), "no settings descriptor");
    let implementations = settings_type_member_names(&modules);
    let differing: Vec<String> = descriptors
        .iter()
        .filter(|entry| !implementations.contains(entry))
        .chain(
            implementations
                .iter()
                .filter(|entry| !descriptors.contains(entry)),
        )
        .map(|(name, member)| format!("{name}: {member:?}"))
        .collect();
    assert!(
        differing.is_empty(),
        "(type, member) pairs that only the descriptors or only the SettingsType \
         implementations have:\n{}",
        differing.join("\n")
    );
    assert_eq!(descriptors.len(), implementations.len());
}

#[test]
fn metadata_type_impls_in_the_committed_crate_are_one_per_component_and_document_type() {
    let modules = committed_modules();
    let impls = metadata_type_impl_names(&modules);
    let components = descriptor_statics_of_kind(&modules, &["MetadataComponent", "Settings"]).len();
    assert_eq!(
        impls.len(),
        components + DOCUMENT_TYPES.len(),
        "{} MetadataType implementations, {components} component and settings descriptors, {} document types",
        impls.len(),
        DOCUMENT_TYPES.len()
    );
    for name in DOCUMENT_TYPES {
        assert!(
            impls.iter().any(|implementor| implementor == name),
            "{name} has no MetadataType implementation"
        );
    }
}

/// The largest share of the crate's types one module feature other than a `cross_category::`
/// module's may compile.
///
/// The largest is `scratch-org-settings`, 888 of 3,199 types (27.8%): `ScratchOrgSettings`
/// holds one field for each top-level settings type, so the feature enables `settings` and the
/// feature of every settings type that needs a scratch org feature. `settings` itself compiles
/// 451 (14.1%) and the largest category, `flows`, 289 (9.0%). Three tenths leaves room for
/// inputs that add types to a category (`@salesforce/types` 1.9.0 adds 477) while failing a
/// collapse such as the 57-feature merge placement by name produced, in which one feature
/// compiled most of the crate.
const FEATURE_SHARE_CEILING: (usize, usize) = (3, 10);

/// One `TypeDescriptor` static of the committed crate.
struct DescriptorStatic {
    rust_name: String,
    salesforce_name: Option<String>,
    /// The last segment of its `kind`, such as `MetadataComponent`.
    kind: String,
    module: String,
    feature: String,
    /// The other descriptor statics its fields and bases name.
    names: Vec<String>,
    /// The descriptor statics its `bases` name, in order.
    bases: Vec<String>,
    /// The `wire_name` of each of its fields, in order.
    wire_names: Vec<String>,
}

/// The `*_DESCRIPTOR` statics an expression names.
fn descriptor_names(expr: &syn::Expr) -> Vec<String> {
    struct Names(Vec<String>);
    impl<'ast> Visit<'ast> for Names {
        fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
            if let Some(last) = e.path.segments.last() {
                let ident = last.ident.to_string();
                if ident.ends_with("_DESCRIPTOR") {
                    self.0.push(ident);
                }
            }
        }
    }
    let mut names = Names(Vec::new());
    names.visit_expr(expr);
    names.0
}

/// The expression of the field `name` of a struct expression.
fn field_expr<'e>(value: &'e syn::ExprStruct, name: &str) -> Option<&'e syn::Expr> {
    value.fields.iter().find_map(|f| match &f.member {
        syn::Member::Named(m) if m == name => Some(&f.expr),
        _ => None,
    })
}

/// The string of a literal expression, or of `Some("…")`.
fn string_of(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Lit(lit) => match &lit.lit {
            syn::Lit::Str(s) => Some(s.value()),
            _ => None,
        },
        syn::Expr::Call(call) => call.args.first().and_then(string_of),
        _ => None,
    }
}

/// Every `TypeDescriptor` static, by name.
fn descriptor_statics(modules: &BTreeMap<String, File>) -> BTreeMap<String, DescriptorStatic> {
    struct WireNames(Vec<String>);
    impl<'ast> Visit<'ast> for WireNames {
        fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
            if let Some(wire) = field_expr(e, "wire_name").and_then(string_of) {
                self.0.push(wire);
            }
            syn::visit::visit_expr_struct(self, e);
        }
    }
    let text = |value: &syn::ExprStruct, name: &str| field_expr(value, name).and_then(string_of);
    let mut out = BTreeMap::new();
    // The `sobjects` statics describe records, not metadata types; `every_descriptor_static_
    // name_is_unique_across_the_crate` keeps their names apart from these.
    for (_, file) in modules
        .iter()
        .filter(|(path, _)| !path.starts_with("crate::sobjects"))
    {
        for item in &file.items {
            let Item::Static(s) = item else { continue };
            let syn::Expr::Struct(value) = s.expr.as_ref() else {
                continue;
            };
            let (Some(module), Some(feature), Some(rust_name)) = (
                text(value, "module"),
                text(value, "feature"),
                text(value, "rust_name"),
            ) else {
                continue;
            };
            let kind = match field_expr(value, "kind") {
                Some(syn::Expr::Path(p)) => p
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            let mut wire_names = WireNames(Vec::new());
            if let Some(fields) = field_expr(value, "fields") {
                wire_names.visit_expr(fields);
            }
            out.insert(
                s.ident.to_string(),
                DescriptorStatic {
                    rust_name,
                    salesforce_name: text(value, "salesforce_name"),
                    kind,
                    module,
                    feature,
                    names: descriptor_names(&syn::Expr::Struct(value.clone())),
                    bases: field_expr(value, "bases")
                        .map(descriptor_names)
                        .unwrap_or_default(),
                    wire_names: wire_names.0,
                },
            );
        }
    }
    out
}

/// The descriptor statics of the committed crate by Salesforce name; a name two statics share
/// is not a key.
fn statics_by_salesforce_name(
    statics: &BTreeMap<String, DescriptorStatic>,
) -> BTreeMap<String, (&String, &DescriptorStatic)> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for s in statics.values() {
        if let Some(name) = &s.salesforce_name {
            *count.entry(name).or_default() += 1;
        }
    }
    statics
        .iter()
        .filter_map(|(id, s)| {
            let name = s.salesforce_name.as_ref()?;
            (count[name.as_str()] == 1).then(|| (name.clone(), (id, s)))
        })
        .collect()
}

/// Whether the static `id`'s bases reach the static of `Metadata`.
fn reaches_metadata(statics: &BTreeMap<String, DescriptorStatic>, id: &str) -> bool {
    let mut pending = vec![id.to_owned()];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(next) = pending.pop() {
        let Some(s) = statics.get(&next) else {
            continue;
        };
        if s.salesforce_name.as_deref() == Some("Metadata") {
            return true;
        }
        for base in &s.bases {
            if seen.insert(base.clone()) {
                pending.push(base.clone());
            }
        }
    }
    false
}

/// The Rust names that have a `MetadataType` implementation in the committed crate.
fn metadata_type_implementors(
    modules: &BTreeMap<String, File>,
) -> std::collections::BTreeSet<String> {
    metadata_type_impl_names(modules).into_iter().collect()
}

#[test]
fn abstract_metadata_bases_have_no_metadata_type_and_every_other_type_reaching_metadata_does() {
    let modules = committed_modules();
    let statics = descriptor_statics(&modules);
    let implementors = metadata_type_implementors(&modules);
    let by_name = statics_by_salesforce_name(&statics);
    for name in ABSTRACT_METADATA_BASES {
        let (_, s) = by_name
            .get(*name)
            .unwrap_or_else(|| panic!("no descriptor for the abstract base {name}"));
        assert_eq!(s.kind, "MetadataBase", "{name}");
        assert!(
            !implementors.contains(&s.rust_name),
            "{name} implements MetadataType"
        );
    }
    let mut missing = Vec::new();
    let mut reaching = 0;
    for (id, s) in &statics {
        let listed = s
            .salesforce_name
            .as_deref()
            .is_some_and(|n| ABSTRACT_METADATA_BASES.contains(&n));
        if listed || !reaches_metadata(&statics, id) {
            continue;
        }
        reaching += 1;
        if !implementors.contains(&s.rust_name)
            || !matches!(s.kind.as_str(), "MetadataComponent" | "Settings")
        {
            missing.push(format!("{} ({})", s.rust_name, s.kind));
        }
    }
    assert!(reaching > 500, "only {reaching} types reach Metadata");
    assert!(
        missing.is_empty(),
        "{} types reach Metadata, are not abstract bases, and are not components with \
         MetadataType: {missing:?}",
        missing.len()
    );
}

#[test]
fn every_descriptor_static_name_is_unique_across_the_crate() {
    let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, file) in &committed_modules() {
        for item in &file.items {
            if let Item::Static(s) = item {
                let name = s.ident.to_string();
                if name.ends_with("_DESCRIPTOR") {
                    seen.entry(name).or_default().push(path.clone());
                }
            }
        }
    }
    let shared: Vec<(&String, &Vec<String>)> =
        seen.iter().filter(|(_, paths)| paths.len() > 1).collect();
    assert!(
        shared.is_empty(),
        "descriptor statics share a name: {shared:?}"
    );
    // A record's static is `<OBJECT>_SOBJECT_DESCRIPTOR`.
    for (name, paths) in &seen {
        if paths.iter().any(|p| p.starts_with("crate::sobjects::")) {
            assert!(name.ends_with("_SOBJECT_DESCRIPTOR"), "{name} in {paths:?}");
        }
    }
}

#[test]
fn permission_set_and_its_subtype_muting_permission_set_are_both_components() {
    let modules = committed_modules();
    let statics = descriptor_statics(&modules);
    let implementors = metadata_type_implementors(&modules);
    let by_name = statics_by_salesforce_name(&statics);
    for name in ["PermissionSet", "MutingPermissionSet"] {
        let (_, s) = by_name[name];
        assert_eq!(s.kind, "MetadataComponent", "{name}");
        assert!(implementors.contains(&s.rust_name), "{name}");
    }
    let (permission_set, _) = by_name["PermissionSet"];
    assert_eq!(
        by_name["MutingPermissionSet"].1.bases,
        std::slice::from_ref(permission_set)
    );
}

/// The aliases of declared object types in `@salesforce/types` 1.9.0, with their targets,
/// and whether each is a home (a component or settings type) with `MetadataType`.
const OBJECT_ALIASES: &[(&str, &str, bool)] = &[
    ("DashboardFolder", "Folder", true),
    ("DocumentFolder", "Folder", true),
    ("EmailFolder", "Folder", true),
    ("EmailTemplateFolder", "Folder", true),
    ("ReportFolder", "Folder", true),
    ("SharingTerritoryRule", "SharingOwnerRule", true),
    ("WaveComponent", "WaveDashboard", true),
    ("ServiceMgmtKnwlgArtclConfigSettings", "Metadata", true),
    ("WorkflowAction", "Metadata", false),
    (
        "CommunityThemeBundleInfo",
        "CommunityTemplateBundleInfo",
        false,
    ),
    ("FlowEnd", "FlowNode", false),
    ("FlowSendToFlow", "FlowSubflow", false),
    ("StrategyNodeAiSort", "StrategyNodeUnionBase", false),
    ("StrategyNodeExclusive", "StrategyNodeUnionBase", false),
    ("StrategyNodeUnion", "StrategyNodeUnionBase", false),
];

#[test]
fn each_alias_of_an_object_type_is_its_own_type_with_its_target_as_base() {
    let modules = committed_modules();
    let statics = descriptor_statics(&modules);
    let implementors = metadata_type_implementors(&modules);
    let by_name = statics_by_salesforce_name(&statics);
    let categorizer = committed_categorizer();
    let mut wrong = Vec::new();
    for (alias, target, home) in OBJECT_ALIASES {
        let Some((_, s)) = by_name.get(*alias) else {
            wrong.push(format!("{alias}: no descriptor"));
            continue;
        };
        let (target_id, t) = by_name[*target];
        if s.bases != [target_id.clone()] {
            wrong.push(format!("{alias}: bases {:?}, not [{target_id}]", s.bases));
        }
        if !t.wire_names.iter().all(|w| s.wire_names.contains(w)) {
            wrong.push(format!(
                "{alias}: fields {:?} lack {target}'s {:?}",
                s.wire_names, t.wire_names
            ));
        }
        if implementors.contains(&s.rust_name) != *home {
            wrong.push(format!("{alias}: MetadataType implemented is not {home}"));
        }
        if *home {
            let category = categorizer.find(alias);
            let module = category
                .as_ref()
                .map_or_else(|| "uncategorized".to_owned(), |c| c.module.clone());
            let feature = category
                .as_ref()
                .map_or("uncategorized", |c| c.feature.as_str());
            if s.module != module || s.feature != feature {
                wrong.push(format!(
                    "{alias}: in {} on {}, not its category's {module} on {feature}",
                    s.module, s.feature
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn changes_file_lists_each_alias_of_an_object_type_as_added() {
    let text =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../CHANGES-0.0.2.md"))
            .expect("the changes file");
    let added = text
        .split("\n## ")
        .find(|section| section.starts_with("Types added"))
        .expect("a \"Types added\" section");
    let missing: Vec<&str> = OBJECT_ALIASES
        .iter()
        .map(|(alias, _, _)| *alias)
        .filter(|alias| !added.contains(&format!("`{alias}`")))
        .collect();
    assert!(missing.is_empty(), "not listed as added: {missing:?}");
}

/// Declarations of the input that reach `Metadata` and have no descriptor, by design, with
/// the reason. Empty: every such declaration is generated.
const NOT_GENERATED_METADATA_TYPES: &[(&str, &str)] = &[];

/// The input the committed crate was generated from.
fn input_declarations() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../node_modules/@salesforce/types/lib/metadata.d.ts")
}

/// Every top-level declaration of a `.d.ts` file with the names its bases name: an
/// interface's `extends`, an alias's named intersection operands, or an alias's plain target.
fn declared_bases(path: &Path) -> BTreeMap<String, Vec<String>> {
    use oxc_ast::ast::{Declaration, Expression, Statement, TSType, TSTypeName};
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"));
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, &source, oxc_span::SourceType::d_ts()).parse();
    assert!(!parsed.diagnostics.has_errors(), "{path:?} does not parse");
    let named = |ty: &TSType<'_>| match ty {
        TSType::TSTypeReference(r) => match &r.type_name {
            TSTypeName::IdentifierReference(id) => Some(id.name.to_string()),
            _ => None,
        },
        _ => None,
    };
    let mut out = BTreeMap::new();
    for statement in &parsed.program.body {
        let declaration = match statement {
            Statement::ExportNamedDeclaration(export) => export.declaration.as_ref(),
            _ => None,
        };
        match declaration {
            Some(Declaration::TSTypeAliasDeclaration(alias)) => {
                let bases = match &alias.type_annotation {
                    TSType::TSIntersectionType(i) => i.types.iter().filter_map(named).collect(),
                    other => named(other).into_iter().collect(),
                };
                out.insert(alias.id.name.to_string(), bases);
            }
            Some(Declaration::TSInterfaceDeclaration(interface)) => {
                let bases = interface
                    .extends
                    .iter()
                    .filter_map(|h| match &h.expression {
                        Expression::Identifier(id) => Some(id.name.to_string()),
                        _ => None,
                    })
                    .collect();
                out.insert(interface.id.name.to_string(), bases);
            }
            _ => {}
        }
    }
    out
}

#[test]
fn every_input_declaration_reaching_metadata_has_a_descriptor_or_a_stated_exclusion() {
    let declared = declared_bases(&input_declarations());
    let reaches = |name: &str| {
        let mut pending = vec![name.to_owned()];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(next) = pending.pop() {
            if next == "Metadata" {
                return true;
            }
            for base in declared.get(&next).into_iter().flatten() {
                if seen.insert(base.clone()) {
                    pending.push(base.clone());
                }
            }
        }
        false
    };
    let reaching: Vec<&String> = declared.keys().filter(|name| reaches(name)).collect();
    assert!(
        reaching.len() > 500,
        "only {} declarations reach Metadata",
        reaching.len()
    );
    let statics = descriptor_statics(&committed_modules());
    let described: std::collections::BTreeSet<&str> = statics
        .values()
        .filter_map(|s| s.salesforce_name.as_deref())
        .collect();
    let missing: Vec<&String> = reaching
        .into_iter()
        .filter(|name| {
            !described.contains(name.as_str())
                && !NOT_GENERATED_METADATA_TYPES.iter().any(|(n, _)| n == name)
        })
        .collect();
    assert!(
        missing.is_empty(),
        "{} declarations of {:?} reach Metadata and have no descriptor: {missing:?}",
        missing.len(),
        input_declarations()
    );
}

/// The committed manifest's `[features]` table.
fn committed_features() -> BTreeMap<String, Vec<String>> {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/sf-types/Cargo.toml"),
    )
    .expect("the committed manifest");
    let document: toml_edit::DocumentMut = text.parse().expect("a valid manifest");
    document["features"]
        .as_table()
        .expect("a [features] table")
        .iter()
        .map(|(key, value)| {
            let enabled = value
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            (key.to_owned(), enabled)
        })
        .collect()
}

#[test]
fn committed_manifest_has_no_merged_feature() {
    let table = committed_features();
    assert!(table.len() > 10, "only {} features", table.len());
    for (feature, enabled) in &table {
        assert!(!feature.contains('+'), "merged feature {feature}");
        for name in enabled {
            assert!(
                !name.contains('+'),
                "{feature} enables merged feature {name}"
            );
        }
    }
}

#[test]
fn committed_module_graph_is_acyclic_and_no_feature_compiles_too_much_of_the_crate() {
    let statics = descriptor_statics(&committed_modules());
    assert!(
        statics.len() > 1_000,
        "only {} type descriptors",
        statics.len()
    );
    let mut graph: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    for s in statics.values() {
        let targets = graph.entry(s.module.clone()).or_default();
        for name in &s.names {
            if let Some(target) = statics.get(name) {
                if target.module != s.module {
                    targets.insert(target.module.clone());
                }
            }
        }
    }
    assert!(
        !has_cycle(&graph),
        "the module graph has a cycle: {graph:?}"
    );
    let table = committed_features();
    let module_features: std::collections::BTreeSet<&str> = statics
        .values()
        .filter(|s| !s.module.starts_with("cross_category::"))
        .map(|s| s.feature.as_str())
        .collect();
    for feature in module_features {
        let mut closure = std::collections::BTreeSet::new();
        let mut pending = vec![feature.to_owned()];
        while let Some(next) = pending.pop() {
            if closure.insert(next.clone()) {
                pending.extend(table.get(&next).cloned().unwrap_or_default());
            }
        }
        let compiled = statics
            .values()
            .filter(|s| closure.contains(&s.feature))
            .count();
        let (numerator, denominator) = FEATURE_SHARE_CEILING;
        assert!(
            compiled * denominator <= statics.len() * numerator,
            "feature {feature} compiles {compiled} of {} types; ceiling {numerator}/{denominator}",
            statics.len()
        );
    }
}

/// Whether a descriptor kind is a metadata component or a settings type.
fn is_component_kind(kind: &str) -> bool {
    matches!(kind, "MetadataComponent" | "Settings")
}

#[test]
fn no_metadata_component_of_the_committed_crate_is_in_uncategorized() {
    let statics = descriptor_statics(&committed_modules());
    assert!(
        statics.len() > 1_000,
        "only {} type descriptors",
        statics.len()
    );
    let uncategorized: Vec<&str> = statics
        .values()
        .filter(|s| s.module == "uncategorized" && is_component_kind(&s.kind))
        .map(|s| s.salesforce_name.as_deref().unwrap_or(&s.rust_name))
        .collect();
    assert!(
        uncategorized.is_empty(),
        "{} components are in uncategorized: {uncategorized:?}",
        uncategorized.len()
    );
}

#[test]
fn every_gated_component_is_in_its_features_module_and_no_component_the_baseline_lists_is() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let baseline = BaselineTypes::from_json(
        &std::fs::read_to_string(root.join(BASELINE_FILE)).expect("the baseline file"),
    )
    .expect("a baseline file");
    let excluded: std::collections::BTreeSet<&str> = committed_generation()
        .requirements
        .cycle_exclusions
        .iter()
        .map(|exclusion| exclusion.component.as_str())
        .collect();
    let requirements = TypeRequirements::from_json(
        &std::fs::read_to_string(root.join(REQUIREMENTS_FILE)).expect("the requirements file"),
    )
    .expect("a requirements file");
    let ignored = IgnoredFeatures::from_toml(
        &std::fs::read_to_string(root.join(REQUIREMENT_CATEGORIES_FILE))
            .expect("the requirement categories file"),
    )
    .expect("a requirement categories file");
    let counts: BTreeMap<&str, usize> = requirements.feature_counts().into_iter().collect();
    let ignore: std::collections::BTreeSet<&str> =
        ignored.ignored.iter().map(|e| e.feature.as_str()).collect();
    let statics = descriptor_statics(&committed_modules());
    let by_name = statics_by_salesforce_name(&statics);
    let mut checked = 0;
    let mut listed = 0;
    let mut skipped = 0;
    let mut wrong = Vec::new();
    for (name, requirement) in &requirements.types {
        let Some(feature) = requirement
            .features
            .iter()
            .map(String::as_str)
            .filter(|feature| !ignore.contains(feature))
            .min_by_key(|feature| (counts[feature], *feature))
        else {
            continue;
        };
        let Some((_, s)) = by_name.get(name) else {
            continue;
        };
        if !is_component_kind(&s.kind) {
            continue;
        }
        let want = feature.to_lowercase();
        let merged = sf_typegen::CATEGORIES.iter().any(|c| c.feature == want);
        let in_requirement_module = s.module == format!("metadata::{want}");
        if baseline.lists(name) {
            listed += 1;
            if in_requirement_module && !merged {
                wrong.push(format!(
                    "{name}: the baseline lists it, and it is in {}",
                    s.module
                ));
            }
            continue;
        }
        if excluded.contains(name.as_str()) {
            skipped += 1;
            if in_requirement_module {
                wrong.push(format!(
                    "{name}: the cycle rule excluded it, and it is in {}",
                    s.module
                ));
            }
            continue;
        }
        checked += 1;
        if s.feature != want {
            wrong.push(format!("{name}: on {}, not {want}", s.feature));
        }
        if !merged && !in_requirement_module {
            wrong.push(format!("{name}: in {}, not metadata::{want}", s.module));
        }
    }
    assert!(checked > 200, "checked only {checked} components");
    assert!(
        listed > 20,
        "the baseline returned only {listed} components"
    );
    assert_eq!(
        skipped,
        excluded.len(),
        "the exclusions are components of the crate"
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The committed crate's `API_VERSION` is the version in the generator's input file.
#[test]
fn the_committed_api_version_is_the_generators_input() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let version = std::fs::read_to_string(root.join("describe/api-version.txt"))
        .expect("describe/api-version.txt is read");
    let lib = std::fs::read_to_string(root.join("../crates/sf-types/src/lib.rs"))
        .expect("the committed lib.rs is read");
    let constant = format!("pub const API_VERSION: &str = \"{}\";", version.trim());
    assert!(lib.contains(&constant), "lib.rs does not hold `{constant}`");
}

/// The newest API version the Metadata Coverage Report is published for.
///
/// The report's per-type page,
/// `https://developer.salesforce.com/docs/success/metadata-coverage-report/references/metadata-types/v<version>/metadata-types.html`,
/// is published some time after a release: on 2026-11-25 the 67.0 page was the newest and the
/// 68.0 page did not exist. When a newer page is published, `schema/type-requirements.json` is
/// rewritten from it with the `type_requirements` command and this constant follows.
const NEWEST_COVERAGE_REPORT: &str = "67.0";

/// The API version of every `sources` entry of the JSON file at `path` under the generator's
/// directory.
fn source_versions(path: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let file: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
    let sources = file["sources"]
        .as_array()
        .unwrap_or_else(|| panic!("{path} has no `sources` array"));
    assert!(!sources.is_empty(), "{path} names no source");
    sources
        .iter()
        .map(|source| {
            source["api_version"]
                .as_str()
                .unwrap_or_else(|| panic!("a source of {path} has no `api_version`"))
                .to_owned()
        })
        .collect()
}

/// Every input captured from an org is of the API version the crate states, and the coverage
/// report is the newest one published.
#[test]
fn every_captured_input_is_of_the_committed_api_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path))
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .trim()
            .to_owned()
    };
    let version = read("describe/api-version.txt");
    assert_eq!(
        read("describe/metadata/api-version.txt"),
        version,
        "describe/metadata/api-version.txt"
    );
    for path in ["schema/baseline-types.json", "schema/wsdl-additions.json"] {
        for source in source_versions(path) {
            assert_eq!(source, version, "a source of {path}");
        }
    }
    assert_eq!(
        source_versions("schema/type-requirements.json"),
        [NEWEST_COVERAGE_REPORT],
        "schema/type-requirements.json"
    );
}
