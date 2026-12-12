//! What `OrgSupport` says about real generated descriptors and about hand-built ones, for
//! results built as values of the generated result types.

use busbar_sf_types::descriptor::{Described, OrgSupport, Support, TypeDescriptor, TypeKind};
use busbar_sf_types::metadata::ai::AIFeatureExtractor;
use busbar_sf_types::metadata::apex::ApexClass;
use busbar_sf_types::metadata::documents::DocumentFolder;
use busbar_sf_types::metadata::email::{EmailFolder, EmailTemplateFolder};
use busbar_sf_types::metadata::metadata_api::{
    DescribeMetadataObject, DescribeMetadataResult, FileProperties, ManageableState,
};
use busbar_sf_types::metadata::objects::{CustomField, CustomObject};
use busbar_sf_types::metadata::reports::{DashboardFolder, ReportFolder};
use busbar_sf_types::packaging::packages::InstalledPackageBundleVersion;
use busbar_sf_types::settings::org_settings::{
    AccountSettings, LeadConvertSettings, SecuritySettings,
};
use busbar_sf_types::temporal_value::TemporalValue;

const APEX_CLASS: &TypeDescriptor = ApexClass::DESCRIPTOR;
const CUSTOM_OBJECT: &TypeDescriptor = CustomObject::DESCRIPTOR;
const CUSTOM_FIELD: &TypeDescriptor = CustomField::DESCRIPTOR;
const SECURITY_SETTINGS: &TypeDescriptor = SecuritySettings::DESCRIPTOR;
const ACCOUNT_SETTINGS: &TypeDescriptor = AccountSettings::DESCRIPTOR;
const LEAD_CONVERT_SETTINGS: &TypeDescriptor = LeadConvertSettings::DESCRIPTOR;
const NESTED_VALUE: &TypeDescriptor = AIFeatureExtractor::DESCRIPTOR;
const ENUM: &TypeDescriptor = ManageableState::DESCRIPTOR;
const TOOLING_RECORD: &TypeDescriptor = InstalledPackageBundleVersion::DESCRIPTOR;

/// Each folder type with the Salesforce name of the type whose components it holds.
const FOLDERS: [(&TypeDescriptor, &str); 5] = [
    (DashboardFolder::DESCRIPTOR, "Dashboard"),
    (DocumentFolder::DESCRIPTOR, "Document"),
    (EmailFolder::DESCRIPTOR, "EmailTemplate"),
    (EmailTemplateFolder::DESCRIPTOR, "EmailTemplate"),
    (ReportFolder::DESCRIPTOR, "Report"),
];

fn described(xml_name: &str, child_xml_names: &[&str]) -> DescribeMetadataObject {
    DescribeMetadataObject {
        xml_name: xml_name.into(),
        child_xml_names: child_xml_names.iter().map(|name| (*name).into()).collect(),
        ..DescribeMetadataObject::default()
    }
}

fn describe(objects: Vec<DescribeMetadataObject>) -> DescribeMetadataResult {
    DescribeMetadataResult {
        metadata_objects: objects,
        ..DescribeMetadataResult::default()
    }
}

fn listed(full_name: &str) -> FileProperties {
    let date: TemporalValue = "2026-01-01".parse().expect("a calendar date");
    FileProperties {
        created_by_id: String::new(),
        created_by_name: String::new(),
        created_date: date.clone(),
        file_name: format!("settings/{full_name}.settings"),
        full_name: full_name.into(),
        id: String::new(),
        last_modified_by_id: String::new(),
        last_modified_by_name: String::new(),
        last_modified_date: date,
        manageable_state: None,
        namespace_prefix: None,
        r#type: "Settings".into(),
    }
}

#[test]
fn a_top_level_type_listed_by_xml_name_is_declared() {
    let org = OrgSupport::new(&describe(vec![described("ApexClass", &[])]), &[]);
    assert_eq!(org.of(APEX_CLASS), Support::Declared);
}

#[test]
fn a_child_type_listed_only_as_a_child_name_is_declared() {
    let org = OrgSupport::new(
        &describe(vec![described("CustomObject", &["CustomField"])]),
        &[],
    );
    assert_eq!(org.of(CUSTOM_FIELD), Support::Declared);
    assert_eq!(org.of(CUSTOM_OBJECT), Support::Declared);
}

#[test]
fn a_component_the_describe_does_not_list_is_not_declared() {
    let org = OrgSupport::new(&describe(vec![described("CustomObject", &[])]), &[]);
    assert_eq!(org.of(APEX_CLASS), Support::NotDeclared);
    assert_eq!(org.of(CUSTOM_FIELD), Support::NotDeclared);
}

#[test]
fn a_folder_type_is_declared_when_the_type_it_holds_is_listed() {
    for (folder, content) in FOLDERS {
        let org = OrgSupport::new(&describe(vec![described(content, &[])]), &[]);
        assert_eq!(
            org.of(folder),
            Support::Declared,
            "{} holds {content}, and the describe lists no type of the folder type's own name",
            folder.rust_name()
        );
    }
}

#[test]
fn a_folder_type_is_not_declared_when_the_type_it_holds_is_not_listed() {
    for (folder, content) in FOLDERS {
        let other = if content == "Report" {
            "Dashboard"
        } else {
            "Report"
        };
        let org = OrgSupport::new(&describe(vec![described(other, &[])]), &[]);
        assert_eq!(
            org.of(folder),
            Support::NotDeclared,
            "{} holds {content}, and the describe lists only {other}",
            folder.rust_name()
        );
    }
}

#[test]
fn a_folder_type_is_judged_by_the_type_it_holds_and_not_by_its_own_name() {
    for (folder, content) in FOLDERS {
        let own = folder.salesforce_name().expect("a Salesforce name");
        let org = OrgSupport::new(&describe(vec![described(own, &[])]), &[]);
        assert_eq!(
            org.of(folder),
            Support::NotDeclared,
            "the describe lists {own} and not {content}"
        );
    }
}

#[test]
fn a_settings_type_is_judged_by_the_list_of_settings_components() {
    let org = OrgSupport::new(&describe(vec![]), &[listed("Security")]);
    assert_eq!(SECURITY_SETTINGS.settings_member(), Some("Security"));
    assert_eq!(org.of(SECURITY_SETTINGS), Support::Declared);
    assert_eq!(org.of(ACCOUNT_SETTINGS), Support::NotDeclared);
}

#[test]
fn a_describe_that_lists_settings_does_not_declare_a_settings_type() {
    let org = OrgSupport::new(
        &describe(vec![described("Settings", &[])]),
        &[listed("Security")],
    );
    assert_eq!(org.of(SECURITY_SETTINGS), Support::Declared);
    assert_eq!(org.of(ACCOUNT_SETTINGS), Support::NotDeclared);
}

#[test]
fn a_describe_that_names_a_settings_type_does_not_declare_it() {
    let org = OrgSupport::new(&describe(vec![described("SecuritySettings", &[])]), &[]);
    assert_eq!(org.of(SECURITY_SETTINGS), Support::NotDeclared);
}

#[test]
fn a_settings_member_does_not_declare_a_component_of_that_name() {
    let org = OrgSupport::new(&describe(vec![]), &[listed("ApexClass")]);
    assert_eq!(org.of(APEX_CLASS), Support::NotDeclared);
}

#[test]
fn a_component_whose_name_ends_in_settings_is_judged_by_the_describe_when_an_org_lists_it() {
    assert_eq!(LEAD_CONVERT_SETTINGS.kind(), TypeKind::MetadataComponent);
    let by_describe = OrgSupport::new(&describe(vec![described("LeadConvertSettings", &[])]), &[]);
    assert_eq!(by_describe.of(LEAD_CONVERT_SETTINGS), Support::Declared);
    let by_list = OrgSupport::new(&describe(vec![]), &[listed("LeadConvert")]);
    assert_eq!(by_list.of(LEAD_CONVERT_SETTINGS), Support::NotDeclared);
}

#[test]
fn a_settings_type_with_no_member_is_not_declared() {
    static MEMBERLESS: TypeDescriptor = TypeDescriptor::new(
        "MemberlessSettings",
        Some("MemberlessSettings"),
        TypeKind::Settings,
        "tests",
        "tests",
    );
    assert_eq!(MEMBERLESS.settings_member(), None);
    let org = OrgSupport::new(
        &describe(vec![described("MemberlessSettings", &[])]),
        &[listed("Memberless"), listed("")],
    );
    assert_eq!(org.of(&MEMBERLESS), Support::NotDeclared);
}

#[test]
fn a_type_that_is_no_component_is_not_a_component_even_when_its_name_is_listed() {
    static BASE: TypeDescriptor = TypeDescriptor::new(
        "ListedBase",
        Some("ListedBase"),
        TypeKind::MetadataBase,
        "tests",
        "tests",
    );
    static INDEX: TypeDescriptor = TypeDescriptor::new(
        "ListedIndex",
        Some("ListedIndex"),
        TypeKind::Index,
        "tests",
        "tests",
    );
    let types = [NESTED_VALUE, ENUM, TOOLING_RECORD, &BASE, &INDEX];
    let objects = types
        .iter()
        .map(|descriptor| {
            described(
                descriptor.salesforce_name().expect("a Salesforce name"),
                &[],
            )
        })
        .collect();
    let org = OrgSupport::new(&describe(objects), &[]);
    for descriptor in types {
        assert!(!descriptor.kind().is_metadata_component());
        assert_eq!(
            org.of(descriptor),
            Support::NotAComponent,
            "{}",
            descriptor.rust_name()
        );
    }
}

#[test]
fn a_component_with_no_salesforce_name_is_not_a_component() {
    static UNNAMED: TypeDescriptor = TypeDescriptor::new(
        "Unnamed",
        None,
        TypeKind::MetadataComponent,
        "tests",
        "tests",
    );
    let org = OrgSupport::new(&describe(vec![described("", &[])]), &[]);
    assert_eq!(org.of(&UNNAMED), Support::NotAComponent);
}

#[test]
fn not_declared_gives_the_sorted_names_with_no_repeat() {
    let org = OrgSupport::new(
        &describe(vec![described("CustomObject", &[])]),
        &[listed("Security")],
    );
    let names = org.not_declared([
        CustomField::DESCRIPTOR,
        ApexClass::DESCRIPTOR,
        CustomObject::DESCRIPTOR,
        SecuritySettings::DESCRIPTOR,
        AccountSettings::DESCRIPTOR,
        NESTED_VALUE,
        ApexClass::DESCRIPTOR,
        CustomField::DESCRIPTOR,
    ]);
    assert_eq!(names, ["AccountSettings", "ApexClass", "CustomField"]);
}

#[test]
fn an_empty_describe_and_an_empty_list_declare_nothing() {
    let org = OrgSupport::new(&DescribeMetadataResult::default(), &[]);
    for descriptor in [
        APEX_CLASS,
        CUSTOM_OBJECT,
        CUSTOM_FIELD,
        SECURITY_SETTINGS,
        ACCOUNT_SETTINGS,
        ReportFolder::DESCRIPTOR,
    ] {
        assert_eq!(org.of(descriptor), Support::NotDeclared);
    }
    assert_eq!(
        org.not_declared([APEX_CLASS, SECURITY_SETTINGS]),
        ["ApexClass", "SecuritySettings"]
    );
    assert!(org.not_declared([]).is_empty());
}

#[test]
fn support_serializes_as_the_name_of_the_variant() {
    for (support, json) in [
        (Support::Declared, r#""Declared""#),
        (Support::NotDeclared, r#""NotDeclared""#),
        (Support::NotAComponent, r#""NotAComponent""#),
    ] {
        assert_eq!(
            serde_json::to_string(&support).expect("a unit variant serializes"),
            json
        );
    }
}
