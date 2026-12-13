//! The constructors and setters of the `builders` feature build the value that the struct
//! literal builds, and the built value is a document that reads back as itself.

use busbar_sf_types::common::ReportSummaryType;
use busbar_sf_types::metadata::ai::{AIFilterOperation, MLFilter};
use busbar_sf_types::metadata::apex::ApexTestSuite;
use busbar_sf_types::metadata::automation::WorkflowAlert;
use busbar_sf_types::metadata::custommetadata::CustomMetadataValue;
use busbar_sf_types::metadata::objects::{CustomField, CustomObject, DeploymentStatus, FieldType};
use busbar_sf_types::metadata::permissions::{PermissionSet, PermissionSetObjectPermissions};
use busbar_sf_types::metadata::reports::{Report, ReportColumn, ReportFormat};
use busbar_sf_types::text::ObjectName;
use busbar_sf_types::traits::XmlSerializable;
use busbar_sf_types::xsi_value::XsiValue;

/// The object name `name`, which these tests state as valid.
fn object_name(name: &str) -> ObjectName {
    name.parse()
        .unwrap_or_else(|error| panic!("{name} is an object name: {error}"))
}

/// A report of accounts with a column that states the totals of its field.
fn built_report() -> Report {
    Report::new(ReportFormat::Summary, "Accounts", "AccountList").with_columns([
        ReportColumn::new("ACCOUNT.NAME"),
        ReportColumn::new("EMPLOYEES")
            .with_aggregate_types([ReportSummaryType::Sum, ReportSummaryType::Average]),
    ])
}

#[test]
fn a_report_with_nested_columns_equals_its_struct_literal() {
    let literal = Report {
        columns: vec![
            ReportColumn {
                field: "ACCOUNT.NAME".to_owned(),
                ..ReportColumn::default()
            },
            ReportColumn {
                aggregate_types: vec![ReportSummaryType::Sum, ReportSummaryType::Average],
                field: "EMPLOYEES".to_owned(),
                ..ReportColumn::default()
            },
        ],
        format: ReportFormat::Summary,
        name: "Accounts".to_owned(),
        report_type: "AccountList".to_owned(),
        ..Report::default()
    };
    assert_eq!(built_report(), literal);
}

#[test]
fn a_list_setter_called_twice_appends() {
    let field = |name: &str| CustomField::new().with_full_name(name);
    let built = CustomObject::new()
        .with_fields([field("A__c")])
        .with_fields([field("B__c"), field("C__c")]);
    let literal = CustomObject {
        fields: vec![field("A__c"), field("B__c"), field("C__c")],
        ..CustomObject::default()
    };
    assert_eq!(built, literal);
}

#[test]
fn an_optional_enum_is_set_to_some() {
    let built = CustomObject::new()
        .with_deployment_status(DeploymentStatus::Deployed)
        .with_fields([CustomField::new().with_type(FieldType::Date)]);
    let literal = CustomObject {
        deployment_status: Some(DeploymentStatus::Deployed),
        fields: vec![CustomField {
            r#type: Some(FieldType::Date),
            ..CustomField::default()
        }],
        ..CustomObject::default()
    };
    assert_eq!(built, literal);
}

#[test]
fn a_string_list_takes_str_and_string_items() {
    let literal = ApexTestSuite {
        test_class_name: vec!["First_TEST".to_owned(), "Second_TEST".to_owned()],
        ..ApexTestSuite::default()
    };
    let from_str = ApexTestSuite::new().with_test_class_name(["First_TEST", "Second_TEST"]);
    let from_string = ApexTestSuite::new()
        .with_test_class_name(vec!["First_TEST".to_owned()])
        .with_test_class_name(["Second_TEST"]);
    assert_eq!(from_str, literal);
    assert_eq!(from_string, literal);
}

#[test]
fn an_xsi_value_in_a_custom_metadata_value() {
    let built = CustomMetadataValue::new("Flag__c").with_value(XsiValue::boolean(true));
    let literal = CustomMetadataValue {
        field: "Flag__c".to_owned(),
        value: Some(XsiValue::boolean(true)),
    };
    assert_eq!(built, literal);
}

#[test]
fn a_struct_without_default_is_built_by_new() {
    let built = PermissionSetObjectPermissions::new(object_name("Account"))
        .with_allow_create(true)
        .with_allow_edit(true)
        .with_allow_read(true)
        .with_view_all_fields(true);
    let literal = PermissionSetObjectPermissions {
        allow_create: true,
        allow_delete: false,
        allow_edit: true,
        allow_read: true,
        modify_all_records: false,
        object: object_name("Account"),
        view_all_fields: Some(true),
        view_all_records: false,
    };
    assert_eq!(built, literal);
}

#[test]
fn a_boxed_field_takes_the_unboxed_value() {
    let built = MLFilter::new("outer", AIFilterOperation::And)
        .with_lh_filter(MLFilter::new("inner", AIFilterOperation::Or));
    let literal = MLFilter {
        filter_name: "outer".to_owned(),
        lh_filter: Some(Box::new(MLFilter {
            filter_name: "inner".to_owned(),
            operation: AIFilterOperation::Or,
            ..MLFilter::default()
        })),
        operation: AIFilterOperation::And,
        ..MLFilter::default()
    };
    assert_eq!(built, literal);
}

#[test]
fn a_required_bool_starts_false_in_a_type_with_and_without_default() {
    // `WorkflowAlert` derives `Default`; `PermissionSetObjectPermissions` does not.
    let alert = WorkflowAlert::new("Built alert");
    assert!(!alert.protected);
    assert_eq!(
        alert,
        WorkflowAlert::new("Built alert").with_protected(false)
    );
    assert!(alert.with_protected(true).protected);

    let permissions = PermissionSetObjectPermissions::new(object_name("Account"));
    assert!(
        !(permissions.allow_create
            || permissions.allow_delete
            || permissions.allow_edit
            || permissions.allow_read
            || permissions.modify_all_records
            || permissions.view_all_records)
    );
    assert!(permissions.with_allow_read(true).allow_read);
}

#[test]
fn a_built_report_reads_back_as_itself() {
    let report = built_report();
    let xml = report
        .to_metadata_xml()
        .unwrap_or_else(|error| panic!("the report writes: {error}"));
    let read = Report::from_metadata_xml(&xml)
        .unwrap_or_else(|error| panic!("the written report reads: {error}"));
    assert_eq!(read, report);
}

#[test]
fn a_built_permission_set_reads_back_as_itself() {
    let permission_set = PermissionSet::new("Built Set").with_object_permissions([
        PermissionSetObjectPermissions::new(object_name("Account"))
            .with_allow_create(true)
            .with_allow_delete(true)
            .with_allow_edit(true)
            .with_allow_read(true),
    ]);
    let xml = permission_set
        .to_metadata_xml()
        .unwrap_or_else(|error| panic!("the permission set writes: {error}"));
    let read = PermissionSet::from_metadata_xml(&xml)
        .unwrap_or_else(|error| panic!("the written permission set reads: {error}"));
    assert_eq!(read, permission_set);
}
