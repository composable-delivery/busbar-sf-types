//! The table of described objects, with the default features.

mod described_objects {
    use busbar_sf_types::described_objects::{
        object, objects, objects_in, parent_of, DescribedObject, API_VERSION,
    };

    #[test]
    fn apex_class_lives_in_classes_with_a_meta_file() {
        let class = object("ApexClass").unwrap();
        assert_eq!(class.xml_name(), "ApexClass");
        assert_eq!(class.directory_name(), "classes");
        assert_eq!(class.suffix(), Some("cls"));
        assert!(class.has_meta_file());
        assert!(!class.in_folder());
    }

    #[test]
    fn custom_object_has_custom_field_as_a_child() {
        let custom_object = object("CustomObject").unwrap();
        assert_eq!(custom_object.directory_name(), "objects");
        assert_eq!(custom_object.suffix(), Some("object"));
        assert!(custom_object.child_xml_names().contains(&"CustomField"));
    }

    #[test]
    fn a_child_has_its_parent() {
        assert_eq!(
            parent_of("CustomField").map(DescribedObject::xml_name),
            Some("CustomObject")
        );
        assert!(parent_of("NoSuchType").is_none());
    }

    #[test]
    fn objects_in_a_directory_are_found() {
        let names: Vec<_> = objects_in("classes")
            .map(DescribedObject::xml_name)
            .collect();
        assert_eq!(names, ["ApexClass"]);
        assert_eq!(objects_in("no-such-directory").count(), 0);
    }

    #[test]
    fn a_type_in_folders_exists() {
        assert!(object("Report").unwrap().in_folder());
        assert!(object("Document").unwrap().in_folder());
        assert!(!object("ApexClass").unwrap().in_folder());
    }

    #[test]
    fn objects_are_sorted_and_unique() {
        assert!(
            objects()
                .windows(2)
                .all(|pair| pair[0].xml_name() < pair[1].xml_name()),
            "objects() is sorted by xml_name with no duplicate"
        );
        assert_eq!(objects().len(), 195);
        assert_eq!(API_VERSION, "66.0");
    }

    #[test]
    fn an_unknown_type_is_none() {
        assert!(object("NoSuchType").is_none());
    }

    #[test]
    fn a_descriptor_is_a_metadata_component_of_the_same_name() {
        for object in objects() {
            if let Some(descriptor) = object.descriptor() {
                assert!(descriptor.kind().is_metadata_component());
                assert_eq!(descriptor.salesforce_name(), Some(object.xml_name()));
            }
        }
    }
}
