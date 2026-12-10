//! The records a user generates into their own crate ([`SObjectTarget::DependentCrate`]),
//! compiled in a separate temporary crate that depends on the committed `busbar-sf-types`
//! and names only its public items.

use super::describes::{field, raw_organization, with, write_describe_dir};
use super::record_crate::{standalone_manifest, workspace};
use crate::declarations::generation::generated_crate::copy;
use serde_json::json;
use sf_typegen::sobjects::{
    filter, DescribeSObject, SObjectApi, SObjectGeneration, SObjectName, SObjectOutput,
    SObjectTarget,
};
use std::fs;
use std::path::Path;
use std::process::Command;
use toml_edit::{DocumentMut, Item};

const REST: SObjectApi = SObjectApi::Rest;
const DEPENDENT: SObjectTarget = SObjectTarget::DependentCrate;

/// The `busbar-sf-types` dependencies a user's crate shares, as the committed manifest
/// states them, made non-optional.
fn shared_dependency(name: &str) -> Item {
    let manifest: DocumentMut = standalone_manifest().parse().expect("a valid manifest");
    let mut spec = manifest["dependencies"][name].clone();
    if let Some(table) = spec.as_table_like_mut() {
        table.remove("optional");
    }
    spec
}

/// A user's crate in a temporary directory: `busbar-sf-types` by path, with `features`.
fn user_crate(dir: &Path, features: &[&str]) {
    let sf_types = workspace().join("crates/sf-types");
    let mut manifest: DocumentMut =
        "[package]\nname = \"user-records\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
         publish = false\n\n[dependencies]\n\n[features]\n\n[workspace]\n"
            .parse()
            .expect("a manifest");
    let mut sf = toml_edit::InlineTable::new();
    sf.insert("path", sf_types.display().to_string().into());
    sf.insert("default-features", false.into());
    let mut list = toml_edit::Array::new();
    for feature in features {
        list.push(*feature);
    }
    sf.insert("features", list.into());
    manifest["dependencies"]["busbar-sf-types"] = toml_edit::value(sf);
    for name in ["serde", "serde_json"] {
        manifest["dependencies"][name] = shared_dependency(name);
    }
    fs::write(dir.join("Cargo.toml"), manifest.to_string()).expect("the manifest");
    copy(&workspace().join("Cargo.lock"), &dir.join("Cargo.lock"));
    fs::create_dir_all(dir.join("src")).expect("src");
}

/// Runs `cargo test` on the user's crate and panics with its errors when it fails.
fn cargo_test(dir: &Path) {
    let output = Command::new(env!("CARGO"))
        // The generation wrote one feature per object into the manifest: turn them all on.
        .args([
            "test",
            "--offline",
            "--quiet",
            "--all-features",
            "--manifest-path",
        ])
        .arg(dir.join("Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            Path::new(env!("CARGO_TARGET_TMPDIR")).join("user-records"),
        )
        .env_remove("RUSTFLAGS")
        .output()
        .expect("running cargo");
    assert!(
        output.status.success(),
        "cargo test on the user's crate failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The synthetic `Organization` and a custom `ns__Invoice__c`, filtered for a user's crate.
fn own_org_describes() -> Vec<(SObjectApi, DescribeSObject)> {
    let mut invoice = with(
        raw_organization(),
        json!({"name": "ns__Invoice__c", "custom": true, "keyPrefix": "a00",
               "childRelationships": []}),
    );
    invoice["fields"] = json!([
        field("Id", "id"),
        with(field("Amount__c", "double"), json!({"custom": true})),
        field("ns__Code__c", "string"),
    ]);
    [raw_organization(), invoice]
        .iter()
        .map(|raw| {
            let kept = filter(&raw.to_string(), REST, DEPENDENT)
                .unwrap_or_else(|e| panic!("{}: {e}", raw["name"]));
            (REST, kept.describe)
        })
        .collect()
}

#[test]
fn the_dependent_target_keeps_custom_and_namespaced_schema_the_built_in_one_refuses() {
    let describes = own_org_describes();
    let organization = &describes[0].1;
    for name in ["Region__c", "ns__Score__c"] {
        assert!(organization.fields.iter().any(|f| f.name == name), "{name}");
    }
    let invoice = with(
        raw_organization(),
        json!({"name": "ns__Invoice__c", "custom": true}),
    );
    assert!(filter(&invoice.to_string(), REST, SObjectTarget::BusbarSfTypes).is_err());
    assert!(filter(&invoice.to_string(), REST, DEPENDENT).is_ok());
}

#[test]
fn a_dependent_crate_compiles_its_own_records_from_public_items() {
    let dir = tempfile::tempdir().expect("a directory");
    user_crate(dir.path(), &[]);
    let describes = own_org_describes();
    let describe_dir = dir.path().join("describe");
    let refs: Vec<(SObjectApi, &DescribeSObject)> =
        describes.iter().map(|(a, d)| (*a, d)).collect();
    write_describe_dir(&describe_dir, &refs);
    let names = [
        (REST, SObjectName::from_static("Organization")),
        (REST, SObjectName::from_static("ns__Invoice__c")),
    ];
    let generation = SObjectGeneration::read(&describe_dir, names, DEPENDENT)
        .unwrap_or_else(|e| panic!("reading: {e}"));
    let written = generation
        .write(&SObjectOutput {
            module_dir: dir.path().join("src/sobjects"),
            manifest: Some(dir.path().join("Cargo.toml")),
        })
        .unwrap_or_else(|e| panic!("writing: {e}"));
    let modules: Vec<String> = written.iter().map(|o| o.module.clone()).collect();
    let invoice = written
        .iter()
        .find(|o| o.api_name == "ns__Invoice__c")
        .expect("the custom object");
    let organization = written
        .iter()
        .find(|o| o.api_name == "Organization")
        .expect("Organization");
    // Every generated file names `busbar-sf-types` items by `::busbar_sf_types::` paths only.
    for object in &written {
        let relative = object.module.replace("::", "/");
        let text = fs::read_to_string(dir.path().join(format!("src/{relative}.rs")))
            .unwrap_or_else(|e| panic!("{modules:?}: {e}"));
        assert!(!text.contains("crate::sobjects::"), "{}", object.module);
        assert!(!text.contains("crate::record_id"), "{}", object.module);
    }
    let record =
        |object: &sf_typegen::sobjects::GeneratedObject| format!("crate::{}", object.module);
    let lib = format!(
        r#"#![allow(dead_code)]
pub mod sobjects;

#[cfg(test)]
mod tests {{
    use busbar_sf_types::sobjects::Record;

    fn names<R: Record>() -> Vec<&'static str> {{
        R::DESCRIPTOR.fields.iter().map(|f| f.api_name).collect()
    }}

    #[test]
    fn the_own_schema_is_in_the_descriptors() {{
        let organization = names::<{organization}::Organization>();
        assert!(organization.contains(&"Region__c") && organization.contains(&"ns__Score__c"));
        let invoice = <{invoice}::{invoice_type} as Record>::DESCRIPTOR;
        assert_eq!(invoice.api_name, "ns__Invoice__c");
        let fields: Vec<&str> = invoice.fields.iter().map(|f| f.api_name).collect();
        assert_eq!(fields, ["Id", "Amount__c", "ns__Code__c"]);
    }}
}}
"#,
        organization = record(organization),
        invoice = record(invoice),
        invoice_type = rust_type_of(dir.path(), invoice),
    );
    fs::write(dir.path().join("src/lib.rs"), lib).expect("lib.rs");
    cargo_test(dir.path());
}

/// The name of the record struct in `object`'s generated module: the struct that implements
/// `Record`.
fn rust_type_of(root: &Path, object: &sf_typegen::sobjects::GeneratedObject) -> String {
    let relative = object.module.replace("::", "/");
    let text = fs::read_to_string(root.join(format!("src/{relative}.rs"))).expect("the module");
    let file = syn::parse_file(&text).expect("parses");
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(i)
                if i.trait_.as_ref().is_some_and(|(path, _)| {
                    path.segments.last().is_some_and(|s| s.ident == "Record")
                }) =>
            {
                match &*i.self_ty {
                    syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
                    _ => None,
                }
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}: no `impl Record`", object.module))
}

/// A dependent crate's own descriptors, built with the public builders in `static`s.
const BUILT_DESCRIPTORS: &str = r#"
use busbar_sf_types::descriptor::{
    Described, FieldDescriptor, FieldTarget, Multiplicity, Presence, ScalarKind, TypeDescriptor,
    TypeKind, TypeRef,
};

pub struct Gadget;
pub struct Widget;

static GADGET: TypeDescriptor = TypeDescriptor::new(
    "Gadget", None, TypeKind::MetadataBase, "user::gadget", "gadget",
)
.with_fields(&GADGET_FIELDS);
static GADGET_FIELDS: [FieldDescriptor; 1] = [FieldDescriptor::new(
    "full_name", "fullName", Presence::Optional, Multiplicity::One,
    FieldTarget::Scalar(ScalarKind::String),
)];
static WIDGET_BASES: [TypeRef; 1] = [TypeRef::new(&GADGET)];
static WIDGET_FIELDS: [FieldDescriptor; 3] = [
    FieldDescriptor::new(
        "full_name", "fullName", Presence::Optional, Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    ),
    FieldDescriptor::new(
        "parts", "parts", Presence::Required, Multiplicity::List,
        FieldTarget::Type(TypeRef::new(&GADGET)),
    ),
    FieldDescriptor::new("extra", "extra", Presence::Optional, Multiplicity::Map, FieldTarget::Untyped),
];
static WIDGET: TypeDescriptor = TypeDescriptor::new(
    "Widget", Some("Widget"), TypeKind::MetadataComponent, "user::widget", "widget",
)
.with_bases(&WIDGET_BASES)
.with_fields(&WIDGET_FIELDS);
const BARE: TypeDescriptor =
    TypeDescriptor::new("Bare", Some("Bare"), TypeKind::Enum, "user::bare", "bare");

impl Described for Gadget {
    const DESCRIPTOR: &'static TypeDescriptor = &GADGET;
}
impl Described for Widget {
    const DESCRIPTOR: &'static TypeDescriptor = &WIDGET;
}

#[test]
fn the_builders_set_each_fact_and_start_bases_and_fields_empty() {
    let widget = Widget::DESCRIPTOR;
    assert_eq!(
        (widget.rust_name(), widget.salesforce_name(), widget.kind(), widget.module(), widget.feature()),
        ("Widget", Some("Widget"), TypeKind::MetadataComponent, "user::widget", "widget")
    );
    assert!(widget.extends(Gadget::DESCRIPTOR));
    assert!(!Gadget::DESCRIPTOR.extends(widget));
    assert_eq!(widget.bases().len(), 1);
    assert!(std::ptr::eq(widget.bases()[0].get(), Gadget::DESCRIPTOR));
    assert_eq!(widget.fields().len(), 3);
    let parts = widget.field("parts").expect("parts");
    assert_eq!(
        (parts.rust_name(), parts.wire_name(), parts.presence(), parts.multiplicity()),
        ("parts", "parts", Presence::Required, Multiplicity::List)
    );
    assert!(parts.target_type().is_some_and(|t| std::ptr::eq(t, Gadget::DESCRIPTOR)));
    assert_eq!(widget.field("extra").map(|f| f.target()), Some(FieldTarget::Untyped));
    assert!(widget.field("missing").is_none());
    assert!(widget.field_types().any(|t| t.rust_name() == "Gadget"));
    assert!(BARE.bases().is_empty() && BARE.fields().is_empty());
    assert!(widget.kind().is_metadata_component() && !BARE.kind().is_metadata_component());
}
"#;

#[test]
fn a_dependent_crate_builds_its_own_type_descriptors_from_the_public_builders() {
    let dir = tempfile::tempdir().expect("a directory");
    user_crate(dir.path(), &[]);
    fs::write(dir.path().join("src/lib.rs"), BUILT_DESCRIPTORS).expect("lib.rs");
    cargo_test(dir.path());
}

#[test]
fn a_user_names_the_metadata_type_and_the_record_of_permission_set_side_by_side() {
    let dir = tempfile::tempdir().expect("a directory");
    user_crate(dir.path(), &["permissions", "sobject-permission-set"]);
    fs::write(
        dir.path().join("src/lib.rs"),
        "use busbar_sf_types::PermissionSet;\n\
         use busbar_sf_types::sobjects::permission_set::PermissionSet as PermissionSetRecord;\n\
         use busbar_sf_types::sobjects::Record;\n\n\
         pub fn both(component: PermissionSet, record: PermissionSetRecord) -> \
         (PermissionSet, PermissionSetRecord) {\n    (component, record)\n}\n\n\
         #[test]\nfn the_record_is_the_sobject() {\n    \
         assert_eq!(<PermissionSetRecord as Record>::DESCRIPTOR.api_name, \"PermissionSet\");\n}\n",
    )
    .expect("lib.rs");
    cargo_test(dir.path());
}
