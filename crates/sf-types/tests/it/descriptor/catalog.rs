//! [`catalog()`]: sorted, closed under every `TypeRef`, and holding only compiled-in types.
//!
//! These run in every feature set the test binary is built with, so each set checks its own
//! catalog.

use super::{base_roots, named, path_of};
use busbar_sf_types::descriptor::{catalog, FieldTarget, TypeDescriptor, TypeKind};
use std::collections::BTreeSet;

/// The (module, Rust name) of every compiled-in type.
fn compiled_in() -> BTreeSet<String> {
    catalog().types().iter().map(|t| path_of(t)).collect()
}

/// Every descriptor a type names: its bases and the types its fields hold.
fn referenced(descriptor: &'static TypeDescriptor) -> Vec<&'static TypeDescriptor> {
    descriptor
        .bases()
        .iter()
        .map(|base| base.get())
        .chain(descriptor.field_types())
        .collect()
}

#[test]
fn catalog_holds_the_types_of_the_enabled_features() {
    let types = catalog().types();
    assert!(types.len() > 100, "only {} types", types.len());
    for name in [
        "ApexClass",
        "ApexTrigger",
        "CustomObject",
        "Flow",
        "PermissionSet",
        "Profile",
    ] {
        assert_eq!(named(name).salesforce_name(), Some(name));
    }
}

#[test]
fn types_are_ordered_by_salesforce_name_then_module_then_rust_name() {
    let keys: Vec<(Option<&str>, &str, &str)> = catalog()
        .types()
        .iter()
        .map(|t| (t.salesforce_name(), t.module(), t.rust_name()))
        .collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted);
    sorted.dedup();
    assert_eq!(keys.len(), sorted.len(), "a type is listed twice");
}

#[test]
fn modules_are_ordered_by_path_and_features_by_name() {
    let paths: Vec<&str> = catalog().modules().iter().map(|m| m.path()).collect();
    let mut sorted_paths = paths.clone();
    sorted_paths.sort_unstable();
    assert_eq!(paths, sorted_paths);
    let names: Vec<&str> = catalog().features().iter().map(|f| f.name()).collect();
    let mut sorted_names = names.clone();
    sorted_names.sort_unstable();
    assert_eq!(names, sorted_names);
}

#[test]
fn types_named_finds_a_type_by_its_salesforce_name() {
    let found: Vec<&TypeDescriptor> = catalog().types_named("ApexTrigger").collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].rust_name(), "ApexTrigger");
    assert_eq!(found[0].module(), "metadata::apex");
    assert_eq!(found[0].kind(), TypeKind::MetadataComponent);
}

#[test]
fn types_named_finds_nothing_for_a_name_no_type_has() {
    assert_eq!(catalog().types_named("NoSuchSalesforceType").count(), 0);
}

#[cfg(not(feature = "settings"))]
#[test]
fn types_named_finds_nothing_for_a_type_whose_feature_is_off() {
    assert_eq!(catalog().types_named("AccountSettings").count(), 0);
    let settings = catalog()
        .feature("settings")
        .expect("the settings feature is listed");
    assert!(!settings.is_enabled());
    assert!(
        catalog()
            .modules()
            .iter()
            .any(|m| m.feature() == "settings"),
        "the modules of a disabled feature are still listed"
    );
}

#[test]
fn every_compiled_in_types_feature_is_enabled() {
    for t in catalog().types() {
        let feature = catalog().feature(t.feature()).unwrap_or_else(|| {
            panic!(
                "{} names feature {}, which is not listed",
                path_of(t),
                t.feature()
            )
        });
        assert!(
            feature.is_enabled(),
            "{} is compiled in under {}",
            path_of(t),
            t.feature()
        );
    }
}

#[test]
fn every_types_module_is_listed_with_the_types_feature() {
    for t in catalog().types() {
        let module = catalog()
            .module(t.module())
            .unwrap_or_else(|| panic!("{} is in an unlisted module", path_of(t)));
        assert_eq!(module.feature(), t.feature(), "{}", path_of(t));
    }
}

#[test]
fn every_feature_a_feature_enables_is_listed() {
    for f in catalog().features() {
        for enabled in f.enables() {
            assert!(
                catalog().feature(enabled).is_some(),
                "{} enables {enabled}",
                f.name()
            );
        }
    }
}

#[test]
fn every_descriptor_a_type_ref_reaches_is_in_the_catalog() {
    let compiled_in = compiled_in();
    for t in catalog().types() {
        for target in referenced(t) {
            assert!(
                compiled_in.contains(&path_of(target)),
                "{} names {}, which is not in the catalog",
                path_of(t),
                path_of(target)
            );
        }
    }
}

#[test]
fn base_chain_of_every_component_ends_at_metadata() {
    let components: Vec<&TypeDescriptor> = catalog()
        .types()
        .iter()
        .copied()
        .filter(|t| t.kind().is_metadata_component())
        .collect();
    assert!(
        components.len() > 50,
        "only {} components",
        components.len()
    );
    for component in components {
        for root in base_roots(component) {
            assert_eq!(
                root.salesforce_name(),
                Some("Metadata"),
                "{}",
                path_of(component)
            );
        }
        assert!(
            component.extends(named("Metadata")),
            "{}",
            path_of(component)
        );
    }
}

#[test]
fn no_type_that_is_not_a_component_or_base_extends_metadata() {
    let metadata = named("Metadata");
    for t in catalog().types() {
        if t.extends(metadata) {
            assert!(
                t.kind().is_metadata_component() || t.kind() == TypeKind::MetadataBase,
                "{} extends Metadata but is {:?}",
                path_of(t),
                t.kind()
            );
        }
    }
}

#[test]
fn field_looked_up_by_wire_name_is_the_field_with_that_wire_name() {
    for t in catalog().types() {
        for field in t.fields() {
            assert_eq!(t.field(field.wire_name()), Some(field), "{}", path_of(t));
        }
    }
}

#[test]
fn type_ref_prints_and_serializes_as_module_and_name() {
    let trigger = named("ApexTrigger");
    let base = trigger.bases().first().expect("ApexTrigger has a base");
    assert_eq!(base.to_string(), path_of(base.get()));
    assert_eq!(
        serde_json::to_value(base).expect("JSON"),
        serde_json::Value::String(path_of(base.get()))
    );
}

#[test]
fn field_target_type_is_the_descriptor_its_type_ref_names() {
    for t in catalog().types() {
        for field in t.fields() {
            if let FieldTarget::Type(target) = field.target() {
                assert_eq!(field.target_type(), Some(target.get()), "{}", path_of(t));
            }
        }
    }
}

#[test]
fn catalog_serializes_to_one_json_document_of_its_types_modules_and_features() {
    let json = serde_json::to_value(catalog()).expect("the catalog serializes");
    assert_eq!(
        json["types"].as_array().map(Vec::len),
        Some(catalog().types().len())
    );
    assert_eq!(
        json["modules"].as_array().map(Vec::len),
        Some(catalog().modules().len())
    );
    assert_eq!(
        json["features"].as_array().map(Vec::len),
        Some(catalog().features().len())
    );
}

#[cfg(feature = "schemars")]
#[test]
fn catalog_json_validates_against_the_catalog_schema() {
    let schema = serde_json::to_value(schemars::schema_for!(busbar_sf_types::descriptor::Catalog))
        .expect("the schema serializes");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");
    let instance = serde_json::to_value(catalog()).expect("the catalog serializes");
    let errors: Vec<String> = validator
        .iter_errors(&instance)
        .map(|e| e.to_string())
        .collect();
    assert_eq!(errors, Vec::<String>::new());
}
