//! The registry against the generated types, with every feature enabled.

use busbar_sf_types::registry::{type_named, types, RegisteredType};

/// The number of top-level registry types that have no generated metadata component type,
/// recorded for the committed registry and generated types. A change of either changes it.
const WITHOUT_DESCRIPTOR: usize = 145;

#[test]
fn the_types_without_a_generated_type_are_counted() {
    let without: Vec<&str> = types()
        .iter()
        .filter(|entry| entry.descriptor().is_none())
        .map(RegisteredType::name)
        .collect();
    assert_eq!(
        without.len(),
        WITHOUT_DESCRIPTOR,
        "the registry types without a descriptor are {without:?}"
    );
}

#[test]
fn apex_class_has_the_descriptor_of_its_generated_type() {
    let descriptor = type_named("ApexClass")
        .and_then(RegisteredType::descriptor)
        .expect("ApexClass is generated");
    assert!(descriptor.kind().is_metadata_component());
    assert_eq!(descriptor.salesforce_name(), Some("ApexClass"));
}

#[test]
fn a_descriptor_is_a_metadata_component_of_the_same_name() {
    for entry in types() {
        if let Some(descriptor) = entry.descriptor() {
            assert!(descriptor.kind().is_metadata_component());
            assert_eq!(descriptor.salesforce_name(), Some(entry.name()));
        }
    }
}
