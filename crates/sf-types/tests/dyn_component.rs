//! `parse_component` and `read_component` against inline metadata documents, with every
//! feature enabled.

use busbar_sf_types::descriptor::{UNDECLARED_MAX_DEPTH, UNDECLARED_MAX_NAME_LEN};
use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::{
    parse_component, read_component, DynComponent, ParseComponentError,
};
use busbar_sf_types::metadata::apex::{ApexClass, ApexCodeUnitStatus};
use busbar_sf_types::metadata::objects::CustomFieldTranslation;
use busbar_sf_types::settings::org_settings::AccountSettings;
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// The retrieved class whose `apiVersion` is 53.0 and whose `status` is Active.
const ACCOUNT_MERGE_CLASS: &str = "retrieved/68.0/classes/ACCT_AccountMerge_TDTM.cls-meta.xml";

fn apex_class(extra: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ApexClass xmlns="{NAMESPACE}">
    <apiVersion>66.0</apiVersion>
    <status>Active</status>{extra}
</ApexClass>"#
    )
}

/// The error of a call that must fail.
fn error(result: Result<Box<dyn DynComponent>, ParseComponentError>) -> ParseComponentError {
    match result {
        Ok(component) => panic!("parsed a {:?}", component.descriptor().salesforce_name()),
        Err(error) => error,
    }
}

#[test]
fn a_type_named_by_a_string_parses_into_its_generated_type() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let component = parse_component("ApexClass", &xml).expect("a valid document");
    assert_eq!(component.descriptor().salesforce_name(), Some("ApexClass"));
    let class = component
        .as_any()
        .downcast_ref::<ApexClass>()
        .expect("an ApexClass");
    assert_eq!(class.api_version, "53.0".parse().expect("a decimal"));
}

#[test]
fn a_settings_type_parses_by_name() {
    let xml = format!(
        r#"<AccountSettings xmlns="{NAMESPACE}">
    <enableAccountDiscovery>true</enableAccountDiscovery>
</AccountSettings>"#
    );
    let component = parse_component("AccountSettings", &xml).expect("a valid document");
    assert_eq!(
        component.descriptor().salesforce_name(),
        Some("AccountSettings")
    );
    let settings = component
        .as_any()
        .downcast_ref::<AccountSettings>()
        .expect("an AccountSettings");
    assert_eq!(settings.enable_account_discovery, Some(true));
}

#[test]
fn an_unknown_type_name_is_unknown_type() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    match error(parse_component("NoSuchType", &xml)) {
        ParseComponentError::UnknownType { type_name } => assert_eq!(type_name, "NoSuchType"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_unknown_type_error_names_the_type_through_layers() {
    let error = parse_component("NoSuchType", "").expect_err("no such type");
    assert_eq!(
        error.to_string(),
        "no metadata component type is named NoSuchType"
    );
    let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(error);
    assert!(boxed.to_string().contains("NoSuchType"));
}

#[test]
fn a_document_that_is_not_xml_is_an_xml_error() {
    assert!(matches!(
        error(parse_component("ApexClass", "this is not xml")),
        ParseComponentError::Xml(_)
    ));
}

#[test]
fn an_undeclared_enum_value_is_refused_as_one_and_an_empty_required_one_is_an_xml_error() {
    let xml = apex_class("").replace("<status>Active</status>", "<status>Sleeping</status>");
    let refused = error(parse_component("ApexClass", &xml));
    assert!(
        matches!(refused, ParseComponentError::UndeclaredValues(_)),
        "{refused:?}"
    );
    assert!(std::error::Error::source(&refused).is_none());
    let component = parse_component("ApexClass", &apex_class("")).expect("a declared value");
    let class = component
        .as_any()
        .downcast_ref::<ApexClass>()
        .expect("an ApexClass");
    assert_eq!(class.status, Some(ApexCodeUnitStatus::Active));
    // The status of an `ApexTrigger` is required, so its empty element is not an absent one.
    let xml = format!(
        r#"<ApexTrigger xmlns="{NAMESPACE}">
    <apiVersion>66.0</apiVersion>
    <status></status>
</ApexTrigger>"#
    );
    assert!(matches!(
        error(parse_component("ApexTrigger", &xml)),
        ParseComponentError::Xml(_)
    ));
    let valid = xml.replace("<status></status>", "<status>Active</status>");
    parse_component("ApexTrigger", &valid).expect("the trigger with a status parses");
}

#[test]
fn an_unknown_element_is_refused_and_listed() {
    let xml = apex_class("\n    <notAField>x</notAField>");
    match error(parse_component("ApexClass", &xml)) {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            assert_eq!(paths, ["ApexClass/notAField"]);
        }
        other => panic!("{other:?}"),
    }
}

/// The paths and enum names of an undeclared-values refusal.
fn undeclared_values(error: ParseComponentError) -> Vec<(String, &'static str)> {
    match error {
        ParseComponentError::UndeclaredValues(values) => values
            .iter()
            .map(|value| (value.path().to_owned(), value.enum_type().rust_name()))
            .collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_undeclared_enum_value_is_located() {
    let xml = apex_class("").replace("<status>Active</status>", "<status>Sleeping</status>");
    assert_eq!(
        undeclared_values(error(parse_component("ApexClass", &xml))),
        [("ApexClass/status".to_owned(), "ApexCodeUnitStatus")]
    );
}

#[test]
fn an_undeclared_value_holds_its_text_and_the_message_does_not() {
    let xml = apex_class("").replace("<status>Active</status>", "<status>Sleep&amp;ing</status>");
    let error = error(parse_component("ApexClass", &xml));
    assert!(!error.to_string().contains("Sleep"), "{error}");
    match error {
        ParseComponentError::UndeclaredValues(values) => {
            let texts: Vec<&str> = values.iter().map(|value| value.text()).collect();
            assert_eq!(texts, ["Sleep&ing"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn undeclared_elements_are_reported_before_undeclared_values() {
    let xml = apex_class("\n    <notAField>x</notAField>")
        .replace("<status>Active</status>", "<status>Sleeping</status>");
    match error(parse_component("ApexClass", &xml)) {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            assert_eq!(paths, ["ApexClass/notAField"]);
        }
        other => panic!("{other:?}"),
    }
}

/// An optional enum element that is empty is `None`, and no value.
#[test]
fn an_empty_optional_enum_element_parses_as_absent() {
    let xml = apex_class("").replace("<status>Active</status>", "<status></status>");
    let component = parse_component("ApexClass", &xml).expect("an empty status is absent");
    let class = component
        .as_any()
        .downcast_ref::<ApexClass>()
        .expect("an ApexClass");
    assert_eq!(class.status, None);
}

#[test]
fn the_undeclared_values_message_lists_ten_paths_and_holds_no_text() {
    let report = |count: usize| {
        format!(
            "<Report><columns>{}<field>X</field></columns><format>s3cret</format></Report>",
            "<aggregateTypes>s3cret</aggregateTypes>".repeat(count)
        )
    };
    let refusal = |count: usize| error(parse_component("Report", &report(count)));

    let one = refusal(0);
    assert_eq!(
        one.to_string(),
        "the document holds enum values the type does not declare, in: Report/format"
    );
    assert!(std::error::Error::source(&one).is_none());
    assert!(!format!("{one:?}").contains("s3cret"), "{one:?}");

    let ten = refusal(9).to_string();
    assert!(ten.ends_with("Report/columns/aggregateTypes, Report/format"));
    assert!(!ten.contains("more"), "{ten}");

    let twelve = refusal(11).to_string();
    assert_eq!(twelve.matches("Report/columns/aggregateTypes").count(), 10);
    assert!(!twelve.contains("Report/format"), "{twelve}");
    assert!(twelve.ends_with(" and 2 more"), "{twelve}");
    assert!(!twelve.contains("s3cret"), "{twelve}");
}

#[test]
fn a_document_that_declares_only_known_elements_parses() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let component = parse_component("ApexClass", &xml).expect("a valid document");
    assert!(component.as_any().is::<ApexClass>());
}

/// What a check finds in a `Document` is the variant of `ParseComponentError`, as it is for a
/// text, and never an `XmlError` inside `Xml`.
#[test]
fn read_component_refuses_what_parse_component_refuses_with_the_same_variant() {
    let nil = format!(
        r#"<ApexClass xmlns="{NAMESPACE}" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <apiVersion xsi:nil="true"/>
</ApexClass>"#
    );
    let documents = [
        apex_class("\n    <notAField>x</notAField>"),
        apex_class("").replace("<status>Active</status>", "<status>Sleeping</status>"),
        nil,
    ];
    let variant = |error: &ParseComponentError| match error {
        ParseComponentError::Undeclared(_) => "Undeclared",
        ParseComponentError::UndeclaredValues(_) => "UndeclaredValues",
        ParseComponentError::NilRequired(_) => "NilRequired",
        other => panic!("{other:?}"),
    };
    let mut variants = Vec::new();
    for xml in &documents {
        let document = Document::parse(xml).expect("well-formed");
        let read = error(read_component("ApexClass", &document));
        let parsed = error(parse_component("ApexClass", xml));
        assert_eq!(read.to_string(), parsed.to_string());
        assert_eq!(variant(&read), variant(&parsed));
        variants.push(variant(&read));
    }
    assert_eq!(variants, ["Undeclared", "UndeclaredValues", "NilRequired"]);

    let document = Document::parse(&apex_class("")).expect("well-formed");
    let component = read_component("ApexClass", &document).expect("a valid document");
    assert!(component.as_any().is::<ApexClass>());
}

#[test]
fn a_serialized_component_parses_again_to_an_equal_value() {
    let fixture =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let component = parse_component("ApexClass", &fixture).expect("a valid document");
    let xml = component.erased_to_metadata_xml().expect("serializes");
    let again = parse_component("ApexClass", &xml).expect("the serialized document parses");
    let (first, second) = (
        component.as_any().downcast_ref::<ApexClass>(),
        again.as_any().downcast_ref::<ApexClass>(),
    );
    assert!(first.is_some());
    assert_eq!(first, second);
}

#[test]
fn a_boxed_component_downcasts_by_value() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let component = parse_component("ApexClass", &xml).expect("a valid document");
    let class = component
        .into_any()
        .downcast::<ApexClass>()
        .expect("an ApexClass");
    assert_eq!(class.api_version, "53.0".parse().expect("a decimal"));
}

#[test]
fn the_api_name_is_the_documents_full_name() {
    let xml = apex_class("\n    <fullName>MyClass</fullName>");
    let component = parse_component("ApexClass", &xml).expect("a valid document");
    assert_eq!(component.erased_api_name(), Some("MyClass"));
}

#[test]
fn a_concrete_type_calls_the_per_type_methods_with_both_traits_imported() {
    use busbar_sf_types::component::MetadataType;
    use busbar_sf_types::traits::XmlSerializable;

    let xml = apex_class("\n    <fullName>MyClass</fullName>");
    let class = ApexClass::from_metadata_xml(&xml).expect("a valid document");
    assert_eq!(class.api_name(), Some("MyClass"));
    let written = class.to_metadata_xml().expect("serializes");
    assert!(
        written.contains("<fullName>MyClass</fullName>"),
        "{written}"
    );

    let component: Box<dyn DynComponent> = Box::new(class);
    assert_eq!(component.erased_api_name(), Some("MyClass"));
    assert_eq!(
        component.erased_to_metadata_xml().expect("serializes"),
        written
    );
}

#[test]
fn the_xml_error_message_is_fixed_and_the_cause_is_the_source() {
    let error = parse_component("ApexClass", "this is not xml").expect_err("not xml");
    assert_eq!(error.to_string(), "the document is not valid for the type");
    let source = std::error::Error::source(&error).expect("the XmlError is the source");
    assert_eq!(source.to_string(), "the document does not deserialize");
    assert!(std::error::Error::source(source).is_some());
    assert_ne!(source.to_string(), error.to_string());
}

#[test]
fn the_undeclared_message_lists_ten_paths_and_counts_the_rest() {
    let extras =
        |count: usize| -> String { (0..count).map(|n| format!("<e{n}/>")).collect::<String>() };
    let message =
        |count: usize| error(parse_component("ApexClass", &apex_class(&extras(count)))).to_string();

    let ten = message(10);
    assert!(ten.contains("ApexClass/e9"), "{ten}");
    assert!(!ten.contains("more"), "{ten}");

    let twelve = message(12);
    assert!(twelve.contains("ApexClass/e9"), "{twelve}");
    assert!(!twelve.contains("ApexClass/e10"), "{twelve}");
    assert!(twelve.ends_with(" and 2 more"), "{twelve}");
}

#[test]
fn a_parsed_component_is_debug_and_names_its_type() {
    let xml =
        fs::read_to_string(fixture_path(ACCOUNT_MERGE_CLASS)).expect("the fixture is readable");
    let component = parse_component("ApexClass", &xml).expect("a valid document");
    assert!(format!("{component:?}").contains("ApexClass"));
}

#[test]
fn expect_err_on_an_unknown_type_is_unknown_type() {
    let error = parse_component("NoSuchType", "").expect_err("no such type");
    assert!(matches!(
        error,
        ParseComponentError::UnknownType { ref type_name } if type_name == "NoSuchType"
    ));
}

/// An `ApexClass` document whose root holds `depth - 1` elements nested in one another, so
/// `depth` elements are open at the deepest point.
fn nested_apex_class(depth: usize) -> String {
    let nesting = depth - 1;
    let open = "<a>".repeat(nesting);
    let close = "</a>".repeat(nesting);
    apex_class(&format!("{open}{close}"))
}

#[test]
fn a_document_nested_deeper_than_the_limit_is_refused_for_its_depth() {
    let xml = nested_apex_class(UNDECLARED_MAX_DEPTH + 1);
    let refused = error(parse_component("ApexClass", &xml));
    assert!(
        matches!(refused, ParseComponentError::Xml(_)),
        "{refused:?}"
    );
    let xml_error = std::error::Error::source(&refused).expect("an Xml error has a source");
    let source = xml_error
        .source()
        .expect("an XmlError has the refusal as its source")
        .to_string();
    assert!(source.contains("nested deeper"), "{source}");
}

/// The elements nested in the root are not fields of the type, so the document is refused for
/// them and not for its depth.
#[test]
fn a_document_nested_at_the_limit_is_not_refused_for_its_depth() {
    let xml = nested_apex_class(UNDECLARED_MAX_DEPTH);
    match error(parse_component("ApexClass", &xml)) {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            assert_eq!(paths, ["ApexClass/a"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_over_long_element_name_is_refused() {
    let name = "n".repeat(UNDECLARED_MAX_NAME_LEN + 1);
    let xml = apex_class(&format!("<{name}/>"));
    assert!(matches!(
        error(parse_component("ApexClass", &xml)),
        ParseComponentError::Xml(_)
    ));
}

/// A `*.fieldTranslation-meta.xml` document: the root element is the child type
/// `CustomFieldTranslation`, which the Metadata API holds only inside `CustomObjectTranslation`.
fn field_translation(extra: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<CustomFieldTranslation xmlns="{NAMESPACE}">
    <help>Help text</help>
    <label>Label</label>
    <name>Object__c</name>{extra}
</CustomFieldTranslation>"#
    )
}

#[test]
fn a_registry_child_type_parses_into_its_generated_type() {
    let component = parse_component("CustomFieldTranslation", &field_translation(""))
        .expect("a valid document");
    assert_eq!(
        component.descriptor().salesforce_name(),
        Some("CustomFieldTranslation")
    );
    let translation = component
        .as_any()
        .downcast_ref::<CustomFieldTranslation>()
        .expect("a CustomFieldTranslation");
    assert_eq!(translation.name, "Object__c");
    assert_eq!(translation.label.as_deref(), Some("Label"));
}

#[test]
fn the_api_name_of_a_registry_child_type_is_its_unique_id_element() {
    let component = parse_component("CustomFieldTranslation", &field_translation(""))
        .expect("a valid document");
    assert_eq!(component.erased_api_name(), Some("Object__c"));
}

#[test]
fn a_registry_child_type_serializes_under_its_root_element_and_the_namespace() {
    let component = parse_component("CustomFieldTranslation", &field_translation(""))
        .expect("a valid document");
    let xml = component.erased_to_metadata_xml().expect("serializes");
    assert!(
        xml.contains(&format!("<CustomFieldTranslation xmlns=\"{NAMESPACE}\">")),
        "{xml}"
    );
    assert!(
        xml.trim_end().ends_with("</CustomFieldTranslation>"),
        "{xml}"
    );
    let again = parse_component("CustomFieldTranslation", &xml).expect("parses again");
    assert_eq!(
        component.as_any().downcast_ref::<CustomFieldTranslation>(),
        again.as_any().downcast_ref::<CustomFieldTranslation>()
    );
}

#[test]
fn an_undeclared_element_of_a_registry_child_type_is_refused_and_listed() {
    let xml = field_translation("\n    <notAField>x</notAField>");
    match error(parse_component("CustomFieldTranslation", &xml)) {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            assert_eq!(paths, ["CustomFieldTranslation/notAField"]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_name_that_is_neither_a_component_nor_a_registry_child_type_is_still_unknown() {
    assert!(matches!(
        error(parse_component(
            "CustomFieldTranslations",
            &field_translation("")
        )),
        ParseComponentError::UnknownType { .. }
    ));
}

#[test]
fn every_message_names_a_type_or_element_paths() {
    let undeclared = error(parse_component(
        "ApexClass",
        &apex_class("\n    <notAField>x</notAField>"),
    ));
    assert!(undeclared.to_string().contains("ApexClass/notAField"));
    assert!(!error(parse_component("NoSuchType", ""))
        .to_string()
        .is_empty());
}

/// The most undeclared elements `undeclared_elements` returns, which the report stops at.
const REPORT_CAP: usize = 1000;

/// An `ApexClass` document that holds more undeclared elements than the report holds, and
/// after them something a limit refuses.
fn past_the_report_cap(refused: &str) -> String {
    apex_class(&format!("{}{refused}", "<a/>".repeat(REPORT_CAP + 1)))
}

#[test]
fn the_limits_are_checked_after_the_report_is_full() {
    let too_deep = format!(
        "{}{}",
        "<y>".repeat(UNDECLARED_MAX_DEPTH),
        "</y>".repeat(UNDECLARED_MAX_DEPTH)
    );
    let too_long = format!("<{}/>", "n".repeat(UNDECLARED_MAX_NAME_LEN + 1));
    for refused in [too_deep, too_long] {
        let xml = past_the_report_cap(&refused);
        assert!(matches!(
            error(parse_component("ApexClass", &xml)),
            ParseComponentError::Xml(_)
        ));
    }
}

#[test]
fn content_after_the_root_is_refused_when_the_report_is_full() {
    let xml = format!("{}<ApexClass/>", past_the_report_cap(""));
    assert!(matches!(
        error(parse_component("ApexClass", &xml)),
        ParseComponentError::Xml(_)
    ));
}

/// A root element of another name is the one undeclared element: nothing below it is checked.
#[test]
fn parse_component_refuses_a_document_whose_root_is_another_type() {
    match error(parse_component(
        "ApexClass",
        "<Other><status>Active</status></Other>",
    )) {
        ParseComponentError::Undeclared(elements) => {
            let paths: Vec<&str> = elements.iter().map(|element| element.path()).collect();
            assert_eq!(paths, ["Other"]);
        }
        other => panic!("{other:?}"),
    }
}
