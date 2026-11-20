//! The described objects against the generated types, with every feature enabled.

mod described_objects {
    use busbar_sf_types::described_objects::{object, objects, DescribedObject};

    /// The entries of the recorded `describeMetadata` result that have no generated metadata
    /// component type.
    const WITHOUT_DESCRIPTOR: &[&str] = &["Settings"];

    #[test]
    fn entries_without_a_generated_type_are_the_recorded_ones() {
        let without: Vec<_> = objects()
            .iter()
            .filter(|object| object.descriptor().is_none())
            .map(DescribedObject::xml_name)
            .collect();
        assert_eq!(
            without.len(),
            WITHOUT_DESCRIPTOR.len(),
            "the entries without a descriptor changed; they are now {without:?}"
        );
        assert_eq!(without, WITHOUT_DESCRIPTOR);
    }

    #[test]
    fn apex_class_has_the_descriptor_of_its_generated_type() {
        let descriptor = object("ApexClass")
            .and_then(DescribedObject::descriptor)
            .expect("ApexClass is generated");
        assert!(descriptor.kind().is_metadata_component());
        assert_eq!(descriptor.salesforce_name(), Some("ApexClass"));
    }
}
