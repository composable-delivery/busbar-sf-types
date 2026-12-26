//! The registry of metadata types and its lookups.

use busbar_sf_types::registry::{
    self, child_components, parent_of, strict_directory, type_named, type_with_id,
    type_with_suffix, types, types_in, Adapter, ChildComponent, Decomposition, RegisteredType,
    Transformer, CHILDREN_MAX, CHILDREN_MAX_DEPTH, CHILDREN_MAX_NAME_LEN, SOURCE_COMMIT,
};
use busbar_sf_types::traits::XmlError;
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

/// Every top-level type and every child type.
fn every_type() -> impl Iterator<Item = &'static RegisteredType> {
    types()
        .iter()
        .flat_map(|parent| std::iter::once(parent).chain(parent.children()))
}

fn registered(name: &str) -> &'static RegisteredType {
    type_named(name).unwrap_or_else(|| panic!("{name} is registered"))
}

/// The type and name of each child, in order.
fn summary(children: &[ChildComponent]) -> Vec<(&'static str, &str)> {
    children
        .iter()
        .map(|child| (child.metadata_type().name(), child.name()))
        .collect()
}

/// The message of `error` and the messages of its sources, which hold what the message does
/// not.
fn message(error: XmlError) -> String {
    let mut text = error.to_string();
    let mut cause = std::error::Error::source(&error);
    while let Some(source) = cause {
        text.push_str(": ");
        text.push_str(&source.to_string());
        cause = source.source();
    }
    text
}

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
fn a_legacy_suffix_gives_its_type_as_the_suffix_does_and_only_two_types_have_one() {
    let mut with_legacy: Vec<(&str, Option<&str>, Option<&str>)> = every_type()
        .filter(|entry| entry.legacy_suffix().is_some())
        .map(|entry| (entry.name(), entry.suffix(), entry.legacy_suffix()))
        .collect();
    with_legacy.sort_unstable();
    assert_eq!(
        with_legacy,
        [
            (
                "CustomPageWebLink",
                Some("weblink"),
                Some("custompageweblink")
            ),
            ("Index", Some("index"), Some("indexe")),
        ]
    );
    // A file of either suffix is recognised as the type; the type is written with `suffix`.
    for (name, suffix, legacy_suffix) in with_legacy {
        for recognised in [suffix, legacy_suffix].into_iter().flatten() {
            assert_eq!(
                type_with_suffix(recognised).map(RegisteredType::name),
                Some(name),
                "{recognised}"
            );
        }
        assert_ne!(suffix, legacy_suffix, "{name}");
    }
    assert_eq!(
        parent_of(registered("Index")).map(RegisteredType::name),
        Some("CustomObject"),
        "the legacy suffix of a child type is in the child index"
    );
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
    assert_eq!(types().len(), 568);
    assert_eq!(SOURCE_COMMIT.len(), 40);
}

#[test]
fn an_unknown_name_is_none() {
    assert!(type_named("NoSuchType").is_none());
}

#[test]
fn every_type_is_found_by_its_id() {
    for entry in every_type() {
        let found = type_with_id(entry.id()).unwrap_or_else(|| panic!("{}", entry.id()));
        assert_eq!(found, entry, "the id {}", entry.id());
    }
}

#[test]
fn a_child_type_is_found_by_id_and_an_unknown_id_is_none() {
    assert_eq!(
        type_with_id("customfield").map(RegisteredType::name),
        Some("CustomField")
    );
    assert_eq!(
        type_with_id("apexclass").map(RegisteredType::name),
        Some("ApexClass")
    );
    assert!(type_with_id("no-such-id").is_none());
    assert!(type_with_id("").is_none());
    assert!(
        type_with_id("ApexClass").is_none(),
        "an id is matched in its own case"
    );
}

#[test]
fn every_link_between_types_resolves() {
    let (mut folders, mut contents, mut aliases) = (0, 0, 0);
    for entry in every_type() {
        if let Some(id) = entry.folder_type() {
            folders += 1;
            assert_eq!(entry.folder().map(RegisteredType::id), Some(id));
        }
        if let Some(id) = entry.folder_content_type() {
            contents += 1;
            assert_eq!(entry.folder_content().map(RegisteredType::id), Some(id));
        }
        if let Some(id) = entry.alias_for() {
            aliases += 1;
            assert_eq!(entry.alias().map(RegisteredType::id), Some(id));
        }
    }
    assert!(folders > 0 && contents > 0 && aliases > 0);
    assert!(registered("ApexClass").folder().is_none());
    assert!(registered("ApexClass").folder_content().is_none());
    assert!(registered("ApexClass").alias().is_none());
}

#[test]
fn links_name_the_types_they_point_to() {
    assert_eq!(
        registered("Report").folder().map(RegisteredType::name),
        Some("ReportFolder")
    );
    assert_eq!(
        registered("ReportFolder")
            .folder_content()
            .map(RegisteredType::name),
        Some("Report")
    );
    assert_eq!(
        registered("EmailTemplateFolder")
            .alias()
            .map(RegisteredType::name),
        Some("EmailFolder")
    );
}

#[test]
fn the_child_types_of_a_parent_have_distinct_element_names() {
    for parent in types() {
        let mut names: Vec<&str> = parent
            .children()
            .iter()
            .map(|child| {
                child
                    .xml_element_name()
                    .unwrap_or_else(|| child.directory_name())
            })
            .collect();
        names.sort_unstable();
        assert!(
            names.windows(2).all(|pair| pair[0] != pair[1]),
            "{}: {names:?}",
            parent.name()
        );
    }
}

#[test]
fn a_custom_object_holds_fields_list_views_and_validation_rules() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomObject xmlns="http://soap.sforce.com/2006/04/metadata">
    <label>Thing</label>
    <fields>
        <fullName>Status__c</fullName>
        <label>Status</label>
    </fields>
    <listViews>
        <fullName>All</fullName>
    </listViews>
    <fields>
        <fullName>Size__c</fullName>
    </fields>
    <validationRules>
        <fullName>Needs_Size</fullName>
        <active>true</active>
    </validationRules>
</CustomObject>"#;
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [
            ("CustomField", "Status__c"),
            ("ListView", "All"),
            ("CustomField", "Size__c"),
            ("ValidationRule", "Needs_Size"),
        ]
    );
    assert_eq!(children[0].metadata_type(), registered("CustomField"));
}

#[test]
fn a_workflow_holds_alerts_field_updates_and_rules() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/workflows/Opportunity.workflow",
    ))
    .expect("the fixture is readable");
    let children = child_components(registered("Workflow"), &xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [
            ("WorkflowAlert", "Opportunity_Email_Acknowledgment"),
            (
                "WorkflowFieldUpdate",
                "Opportunity_AcknowledgmentStatus_Update"
            ),
            (
                "WorkflowFieldUpdate",
                "Opportunity_Acknowledgment_Date_Update"
            ),
            ("WorkflowFieldUpdate", "Opportunity_Copy_FMV_to_Amount"),
            ("WorkflowRule", "Opportunity Copy FMV to Amount"),
            ("WorkflowRule", "Opportunity Email Acknowledgment"),
        ]
    );
}

#[test]
fn custom_labels_hold_labels() {
    let xml = r#"<CustomLabels xmlns="http://soap.sforce.com/2006/04/metadata">
    <labels><fullName>Hello</fullName><value>Hi</value></labels>
    <labels><fullName>Bye</fullName><value>Ciao</value></labels>
</CustomLabels>"#;
    let children =
        child_components(registered("CustomLabels"), xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [("CustomLabel", "Hello"), ("CustomLabel", "Bye")]
    );
}

#[test]
fn a_child_type_with_its_own_identifying_element_is_named_by_it() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/objectTranslations/Data_Import_Field_Mapping_Set__mdt-de.objectTranslation",
    ))
    .expect("the fixture is readable");
    let parent = registered("CustomObjectTranslation");
    let children = child_components(parent, &xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [(
            "CustomFieldTranslation",
            "Data_Import_Object_Mapping_Set__c"
        )]
    );
    assert!(!children[0].metadata_type().is_addressable());
}

#[test]
fn an_element_nested_below_the_root_children_is_not_a_child() {
    let xml = r#"<CustomObject>
    <wrapper><fields><fullName>Deep__c</fullName></fields></wrapper>
    <fields><other><fields><fullName>Inner</fullName></fields></other><fullName>Top__c</fullName></fields>
</CustomObject>"#;
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(summary(&children), [("CustomField", "Top__c")]);
}

#[test]
fn an_identifying_element_must_be_a_direct_child() {
    let xml = "<CustomObject><fields><inner><fullName>X</fullName></inner></fields></CustomObject>";
    let error = child_components(registered("CustomObject"), xml).expect_err("no fullName");
    assert!(message(error).contains("CustomField"));
}

#[test]
fn a_child_without_its_identifying_element_is_an_error_that_quotes_nothing() {
    const MARKER: &str = "SECRET-MARKER-7f3a";
    let documents = [
        format!("<CustomObject><fields><label>{MARKER}</label></fields></CustomObject>"),
        format!("<CustomObject><fields><fullName>   </fullName><label>{MARKER}</label></fields></CustomObject>"),
        format!("<CustomObject><fields><fullName/><label>{MARKER}</label></fields></CustomObject>"),
        format!("<CustomObject><fields/><{MARKER}>x</{MARKER}></CustomObject>"),
        format!("<CustomObject><fields {MARKER}=\"{MARKER}\"></fields></CustomObject>"),
    ];
    for xml in &documents {
        let error = child_components(registered("CustomObject"), xml).expect_err(xml);
        assert!(matches!(error, XmlError::Deserialize(_)), "{xml}");
        let text = message(error);
        assert!(text.contains("CustomField"), "{text}");
        assert!(!text.contains(MARKER), "{text}");
    }
}

#[test]
fn only_the_first_identifying_element_counts() {
    let xml = "<CustomObject><fields><fullName>One</fullName><fullName>Two</fullName></fields></CustomObject>";
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(summary(&children), [("CustomField", "One")]);
}

#[test]
fn a_namespaced_root_and_prefixed_elements_are_matched_by_local_name() {
    let xml = r#"<md:CustomObject xmlns:md="http://soap.sforce.com/2006/04/metadata">
    <md:fields><md:fullName>Status__c</md:fullName></md:fields>
    <x:listViews xmlns:x="urn:other"><x:fullName>All</x:fullName></x:listViews>
</md:CustomObject>"#;
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [("CustomField", "Status__c"), ("ListView", "All")]
    );
}

#[test]
fn the_root_element_name_is_not_checked() {
    let xml = "<Anything><fields><fullName>A</fullName></fields></Anything>";
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(summary(&children), [("CustomField", "A")]);
}

#[test]
fn a_document_without_matching_elements_has_no_children() {
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/objects/AITestSuiteRunJob.object",
    ))
    .expect("the fixture is readable");
    let children =
        child_components(registered("CustomObject"), &xml).expect("a well-formed document");
    assert!(children.is_empty());
}

#[test]
fn a_name_is_unescaped_and_trimmed() {
    let xml = "<CustomObject>
    <fields><fullName>  A &amp; B &lt;&#67;&#x44;&gt;
    </fullName></fields>
    <fields><fullName><![CDATA[ C & D ]]></fullName></fields>
    <fields><fullName>a<!-- note -->b</fullName></fields>
</CustomObject>";
    let children =
        child_components(registered("CustomObject"), xml).expect("a well-formed document");
    assert_eq!(
        summary(&children),
        [
            ("CustomField", "A & B <CD>"),
            ("CustomField", "C & D"),
            ("CustomField", "ab"),
        ]
    );
}

#[test]
fn an_unknown_entity_is_an_error_that_quotes_nothing() {
    let xml = "<CustomObject><fields><fullName>A&secret;B</fullName></fields></CustomObject>";
    let error = child_components(registered("CustomObject"), xml).expect_err("unknown entity");
    assert!(!message(error).contains("secret"));
}

#[test]
fn a_parent_without_child_types_returns_nothing_for_any_input() {
    let class = registered("ApexClass");
    assert!(class.children().is_empty());
    for xml in ["", "<<<", "<a><b></a>", "<ApexClass><fields>", "text only"] {
        let children = child_components(class, xml).expect(xml);
        assert!(children.is_empty(), "{xml}");
    }
}

#[test]
fn a_malformed_document_is_an_error_with_a_fixed_message() {
    const MARKER: &str = "SECRET-MARKER-7f3a";
    let parent = registered("CustomObject");
    let documents = [
        String::new(),
        "just text".to_owned(),
        format!("<CustomObject><fields><fullName>{MARKER}</fullName>"),
        format!("<CustomObject><{MARKER}></CustomObject>"),
        format!("<CustomObject></{MARKER}>"),
        format!("</{MARKER}>"),
        format!("<CustomObject/><{MARKER}/>"),
        format!("<CustomObject><fields><fullName>{MARKER}</fullName></fields></CustomObject><{MARKER}/>"),
    ];
    for xml in &documents {
        let error = child_components(parent, xml).expect_err(xml);
        assert!(matches!(error, XmlError::Deserialize(_)), "{xml}");
        assert!(!message(error).contains(MARKER), "{xml}");
    }
}

/// A document of `depth` nested elements, the innermost empty.
fn nested(depth: usize) -> String {
    format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth))
}

#[test]
fn the_depth_limit_is_inclusive() {
    let parent = registered("CustomObject");
    let at_limit = child_components(parent, &nested(CHILDREN_MAX_DEPTH));
    assert!(at_limit.expect("at the limit").is_empty());
    let error = child_components(parent, &nested(CHILDREN_MAX_DEPTH + 1)).expect_err("past it");
    assert!(message(error).contains(&CHILDREN_MAX_DEPTH.to_string()));
}

#[test]
fn the_name_limit_is_inclusive() {
    let parent = registered("CustomObject");
    let document = |name: &str| format!("<o><fields><fullName>{name}</fullName></fields></o>");
    let at_limit = "x".repeat(CHILDREN_MAX_NAME_LEN);
    let children = child_components(parent, &document(&at_limit)).expect("at the limit");
    assert_eq!(children[0].name(), at_limit);
    let padded = format!("  {at_limit}  ");
    let children = child_components(parent, &document(&padded)).expect("whitespace is trimmed");
    assert_eq!(children[0].name(), at_limit);
    let past = "x".repeat(CHILDREN_MAX_NAME_LEN + 1);
    let error = child_components(parent, &document(&past)).expect_err("past the limit");
    let text = message(error);
    assert!(text.contains(&CHILDREN_MAX_NAME_LEN.to_string()), "{text}");
    assert!(!text.contains(&past));
    let split = format!("{}&amp;{}", "x".repeat(CHILDREN_MAX_NAME_LEN - 1), "y");
    assert!(child_components(parent, &document(&split)).is_err());
}

#[test]
fn the_child_limit_is_inclusive() {
    let parent = registered("CustomObject");
    let field = "<fields><fullName>a</fullName></fields>";
    let document = |count: usize| format!("<o>{}</o>", field.repeat(count));
    let children = child_components(parent, &document(CHILDREN_MAX)).expect("at the limit");
    assert_eq!(children.len(), CHILDREN_MAX);
    let error = child_components(parent, &document(CHILDREN_MAX + 1)).expect_err("past the limit");
    assert!(message(error).contains(&CHILDREN_MAX.to_string()));
}

#[test]
fn the_fields_of_an_enrichment_a_transport_and_a_manifest_exclusion_are_stated() {
    let enrichment_type =
        registry::type_named("CustomObject.PilotAIGeneratedDescriptionEnrichment")
            .expect("the registry lists the enrichment");
    let enrichment = enrichment_type.enrichment().expect("it is an enrichment");
    assert_eq!(enrichment.target_type(), "CustomObject");
    assert_eq!(enrichment.target_directory(), "objects");
    assert_eq!(enrichment.directory(), "aiGeneratedDescriptions");
    assert_eq!(enrichment_type.adapter(), Adapter::Enrichment);

    let app = registry::type_named("ComputeApp").expect("the registry lists ComputeApp");
    assert_eq!(app.transport(), Some(registry::Transport::ComputeApp));
    assert_eq!(app.enrichment(), None);

    let member = registry::type_named("DataspaceMember").expect("the registry lists it");
    assert!(member.exclude_from_manifest());
    assert!(!app.exclude_from_manifest());
}
