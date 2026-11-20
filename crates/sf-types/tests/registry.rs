//! The registry of metadata types and its lookups.

use busbar_sf_types::registry::{
    parent_of, strict_directory, type_named, type_with_suffix, types, types_in, Adapter,
    Decomposition, RegisteredType, Transformer, SOURCE_COMMIT,
};

#[test]
fn apex_class_lives_in_classes_and_matches_its_content_file() {
    let class = type_named("ApexClass").expect("ApexClass is registered");
    assert_eq!(class.name(), "ApexClass");
    assert_eq!(class.id(), "apexclass");
    assert_eq!(class.directory_name(), "classes");
    assert_eq!(class.suffix(), Some("cls"));
    assert_eq!(class.adapter(), Adapter::MatchingContentFile);
    assert_eq!(class.transformer(), None);
    assert!(!class.in_folder());
    assert!(class.is_addressable(), "an absent isAddressable is true");
}

#[test]
fn custom_object_is_decomposed_into_a_folder_for_each_child_type() {
    let custom_object = type_named("CustomObject").expect("CustomObject is registered");
    assert_eq!(custom_object.adapter(), Adapter::Decomposed);
    assert_eq!(custom_object.transformer(), Some(Transformer::Decomposed));
    assert_eq!(
        custom_object.decomposition(),
        Some(Decomposition::FolderPerType)
    );
    assert!(custom_object.strict_directory_name());
    let children: Vec<&str> = custom_object
        .children()
        .iter()
        .map(RegisteredType::name)
        .collect();
    assert!(children.contains(&"CustomField"), "{children:?}");
    assert!(
        children.windows(2).all(|pair| pair[0] < pair[1]),
        "the children are sorted by name: {children:?}"
    );
}

#[test]
fn a_child_type_is_found_by_name_and_has_its_parent() {
    let field = type_named("CustomField").expect("CustomField is registered");
    assert_eq!(field.suffix(), Some("field"));
    assert_eq!(
        parent_of(field).map(RegisteredType::name),
        Some("CustomObject")
    );
    assert!(
        types()
            .iter()
            .all(|top_level| top_level.name() != "CustomField"),
        "a child type is not a top-level type"
    );
    let class = type_named("ApexClass").expect("ApexClass is registered");
    assert!(parent_of(class).is_none());
}

#[test]
fn a_suffix_gives_the_type_of_the_registry_index() {
    assert_eq!(
        type_with_suffix("cls").map(RegisteredType::name),
        Some("ApexClass")
    );
    assert_eq!(
        type_with_suffix("field").map(RegisteredType::name),
        Some("CustomField")
    );
    assert_eq!(
        type_with_suffix("labels").map(RegisteredType::name),
        Some("CustomLabels"),
        "the top-level index is tried before the child indexes"
    );
    assert!(type_with_suffix("no-such-suffix").is_none());
}

#[test]
fn a_strict_directory_names_its_type() {
    assert_eq!(
        strict_directory("objects").map(RegisteredType::name),
        Some("CustomObject")
    );
    assert!(strict_directory("classes").is_none());
    assert!(strict_directory("no-such-directory").is_none());
}

#[test]
fn the_types_of_a_directory_are_found() {
    let names: Vec<&str> = types_in("classes").map(RegisteredType::name).collect();
    assert_eq!(names, ["ApexClass"]);
    assert!(types_in("reports").count() >= 2, "Report and ReportFolder");
    assert_eq!(types_in("no-such-directory").count(), 0);
}

#[test]
fn a_type_in_folders_names_its_folder_type() {
    let report = type_named("Report").expect("Report is registered");
    assert!(report.in_folder());
    assert_eq!(report.folder_type(), Some("reportfolder"));
    let folder = type_named("ReportFolder").expect("ReportFolder is registered");
    assert_eq!(folder.folder_content_type(), Some("report"));
    assert_eq!(
        type_named("ApexClass").and_then(RegisteredType::folder_type),
        None
    );
}

#[test]
fn static_resource_has_its_own_transformer() {
    let resource = type_named("StaticResource").expect("StaticResource is registered");
    assert_eq!(resource.transformer(), Some(Transformer::StaticResource));
    assert_eq!(resource.adapter(), Adapter::MixedContent);
    assert!(resource.supports_partial_delete());
}

#[test]
fn types_are_sorted_with_unique_names() {
    assert!(
        types()
            .windows(2)
            .all(|pair| pair[0].name() < pair[1].name()),
        "types() is sorted by name with no duplicate"
    );
    assert_eq!(types().len(), 543);
    assert_eq!(SOURCE_COMMIT.len(), 40);
}

#[test]
fn an_unknown_name_is_none() {
    assert!(type_named("NoSuchType").is_none());
}
