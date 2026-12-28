//! What the `api-versions` feature adds: the API versions the descriptors state, and the
//! checks of a document as a version, with every feature enabled.

use busbar_sf_types::descriptor::{
    catalog, undeclared_elements, undeclared_elements_at, undeclared_values, undeclared_values_at,
    ApiVersion, FieldDescriptor, FieldTarget, MemberVersions, Multiplicity, Presence, ScalarKind,
    TypeDescriptor, TypeKind, TypeRef, UnsupportedApiVersionError, VersionRange,
};
use busbar_sf_types::dyn_component::{parse_component, parse_component_at, ParseComponentError};
use busbar_sf_types::traits::XmlError;
use busbar_sf_types::{API_VERSION, SUPPORTED_API_VERSIONS};
use std::fs;

mod fixture_files;

use fixture_files::fixture_path;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

const V66: ApiVersion = ApiVersion::new(66);
const V67: ApiVersion = ApiVersion::new(67);
const V68: ApiVersion = ApiVersion::new(68);

const SUPPORTED: [ApiVersion; 3] = [V66, V67, V68];

/// The one generated type whose Salesforce name is `name`.
fn named(name: &str) -> &'static TypeDescriptor {
    let mut types = catalog().types_named(name);
    let found = types
        .next()
        .unwrap_or_else(|| panic!("no type is named {name}"));
    assert!(types.next().is_none(), "two types are named {name}");
    found
}

/// The path and the `declared_in` of each undeclared element of `xml` at `version`.
fn elements(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Vec<(String, Option<VersionRange>)> {
    undeclared_elements_at(descriptor, version, xml)
        .expect("the document is well-formed and the version supported")
        .iter()
        .map(|element| {
            assert_eq!(element.version(), version);
            (element.path().to_owned(), element.declared_in())
        })
        .collect()
}

/// The path, the text and the `declared_in` of each undeclared value of `xml` at `version`.
fn values(
    descriptor: &'static TypeDescriptor,
    version: ApiVersion,
    xml: &str,
) -> Vec<(String, String, Option<VersionRange>)> {
    undeclared_values_at(descriptor, version, xml)
        .expect("the document is well-formed and the version supported")
        .iter()
        .map(|value| {
            assert_eq!(value.version(), version);
            (
                value.path().to_owned(),
                value.text().to_owned(),
                value.declared_in(),
            )
        })
        .collect()
}

/// A connected app whose OAuth configuration holds `oauth_extra` after its callback URL.
fn connected_app(oauth_extra: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ConnectedApp xmlns="{NAMESPACE}">
    <contactEmail>admin@example.com</contactEmail>
    <label>Example</label>
    <oauthConfig>
        <callbackUrl>https://example.com/callback</callbackUrl>
        {oauth_extra}
        <scopes>Api</scopes>
    </oauthConfig>
</ConnectedApp>"#
    )
}

/// A connected app with `isDPopEnabled`, which an org's replies list for
/// `ConnectedAppOauthConfig` at 68.0 and not at 66.0 or 67.0.
fn dpop_app() -> String {
    connected_app("<isDPopEnabled>true</isDPopEnabled>")
}

/// A record-triggered flow with a decision whose condition has an `operator`, as Flow Builder
/// writes it.
const FLOW: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Flow xmlns="http://soap.sforce.com/2006/04/metadata">
    <apiVersion>66.0</apiVersion>
    <decisions>
        <name>Is_Closed_Won</name>
        <label>Is Closed Won</label>
        <locationX>182</locationX>
        <locationY>323</locationY>
        <defaultConnectorLabel>Default Outcome</defaultConnectorLabel>
        <rules>
            <name>Closed_Won</name>
            <conditionLogic>and</conditionLogic>
            <conditions>
                <leftValueReference>$Record.StageName</leftValueReference>
                <operator>EqualTo</operator>
                <rightValue>
                    <stringValue>Closed Won</stringValue>
                </rightValue>
            </conditions>
            <conditions>
                <leftValueReference>$Record.Amount</leftValueReference>
                <operator>GreaterThan</operator>
                <rightValue>
                    <numberValue>1000.0</numberValue>
                </rightValue>
            </conditions>
            <connector>
                <targetReference>Mark_Account</targetReference>
            </connector>
            <label>Closed Won</label>
        </rules>
    </decisions>
    <environments>Default</environments>
    <interviewLabel>Mark Account {!$Flow.CurrentDateTime}</interviewLabel>
    <label>Mark Account</label>
    <processMetadataValues>
        <name>BuilderType</name>
        <value>
            <stringValue>LightningFlowBuilder</stringValue>
        </value>
    </processMetadataValues>
    <processType>AutoLaunchedFlow</processType>
    <recordUpdates>
        <name>Mark_Account</name>
        <label>Mark Account</label>
        <locationX>50</locationX>
        <locationY>431</locationY>
        <inputAssignments>
            <field>Rating</field>
            <value>
                <stringValue>Hot</stringValue>
            </value>
        </inputAssignments>
        <inputReference>$Record.Account</inputReference>
    </recordUpdates>
    <start>
        <locationX>56</locationX>
        <locationY>0</locationY>
        <connector>
            <targetReference>Is_Closed_Won</targetReference>
        </connector>
        <object>Opportunity</object>
        <recordTriggerType>CreateAndUpdate</recordTriggerType>
        <triggerType>RecordAfterSave</triggerType>
    </start>
    <status>Active</status>
</Flow>"#;

/// The account settings of the org retrieved at 68.0, a file of the checkout of
/// sf-metadata-fixtures under `tests/fixtures`, which the published package leaves out. A test
/// that reads it fails when it is absent; `git submodule update --init` fetches the checkout.
static ACCOUNT_SETTINGS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/retrieved/68.0/settings/Account.settings");
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
});

#[test]
fn a_version_is_its_major_number_written_with_point_zero() {
    assert_eq!("68.0".parse(), Ok(V68));
    assert_eq!("0.0".parse(), Ok(ApiVersion::new(0)));
    assert_eq!(V68.to_string(), "68.0");
    assert_eq!(V68.major(), 68);
    assert!(V66 < V67 && V67 < V68);
}

#[test]
fn only_the_spelling_a_version_is_written_as_is_read_and_the_error_shows_the_text() {
    for text in [
        "", ".0", "68", "68.", "68.1", "68.00", "v68.0", " 68.0", "68.0 ", "+68.0", "-68.0",
        "6 8.0", "068.0", "00.0", "99999.0",
    ] {
        let error = text.parse::<ApiVersion>().expect_err(text);
        assert_eq!(error.text(), text);
        assert_eq!(
            error.to_string(),
            format!("`{text}` is not an API version, which is written as `68.0` is")
        );
    }
}

#[test]
fn a_version_serializes_as_its_text() {
    let json = serde_json::to_string(&V68).expect("serializes");
    assert_eq!(json, "\"68.0\"");
    assert_eq!(
        serde_json::from_str::<ApiVersion>(&json).expect("reads"),
        V68
    );
    assert!(serde_json::from_str::<ApiVersion>("68").is_err());
    assert!(serde_json::from_str::<ApiVersion>("\"68\"").is_err());
    let error = serde_json::from_str::<ApiVersion>("\"068.0\"").expect_err("a leading zero");
    assert!(error.to_string().contains("`068.0`"), "{error}");
}

#[test]
fn a_range_holds_its_two_ends_and_what_is_between() {
    let range = VersionRange::new(V66, V67);
    assert_eq!((range.since(), range.until()), (V66, V67));
    assert!(range.contains(V66) && range.contains(V67) && !range.contains(V68));
    assert_eq!(range.to_string(), "66.0 to 67.0");
    assert_eq!(VersionRange::only(V68), VersionRange::new(V68, V68));
    assert_eq!(VersionRange::only(V68).to_string(), "68.0");
    assert_eq!(
        serde_json::to_value(range).expect("serializes"),
        serde_json::json!({ "since": "66.0", "until": "67.0" })
    );
}

#[test]
fn the_supported_versions_end_at_the_generated_version() {
    assert_eq!(SUPPORTED_API_VERSIONS.until().to_string(), API_VERSION);
    assert_eq!(SUPPORTED_API_VERSIONS, VersionRange::new(V66, V68));
}

/// Every range a generated descriptor states is evidence about an earlier version: it lies
/// inside the supported versions and is not all of them.
#[test]
fn every_stated_range_is_inside_the_supported_versions_and_narrower() {
    let narrower = |range: VersionRange| {
        SUPPORTED_API_VERSIONS.contains(range.since())
            && SUPPORTED_API_VERSIONS.contains(range.until())
            && range != SUPPORTED_API_VERSIONS
    };
    let before_latest = |range: VersionRange| range.until() < SUPPORTED_API_VERSIONS.until();
    let (mut types, mut fields) = (0, 0);
    for descriptor in catalog().types() {
        let name = descriptor.rust_name();
        if let Some(range) = descriptor.versions() {
            types += 1;
            assert!(narrower(range), "{name}: {range}");
            assert_ne!(descriptor.kind(), TypeKind::Enum, "{name}");
        }
        for field in descriptor.fields() {
            if let Some(range) = descriptor.field_versions(field.wire_name()) {
                fields += 1;
                assert!(narrower(range), "{name}.{}: {range}", field.wire_name());
            }
        }
        for value in descriptor.versioned_values() {
            let range = value.versions();
            assert!(narrower(range), "{name}: {} {range}", value.name());
            assert!(descriptor.declared_values().contains(&value.name()));
            assert_eq!(descriptor.value_versions(value.name()), Some(range));
        }
        for former in descriptor.former_fields() {
            let range = former.versions();
            assert!(
                narrower(range) && before_latest(range),
                "{name}.{}: {range}",
                former.name()
            );
            assert!(descriptor.field(former.name()).is_none(), "{name}");
        }
        for former in descriptor.former_values() {
            let range = former.versions();
            assert!(
                narrower(range) && before_latest(range),
                "{name}: {} {range}",
                former.name()
            );
            assert!(!descriptor.declared_values().contains(&former.name()));
        }
        assert_eq!(descriptor.value_versions("not a declared value"), None);
    }
    assert!(types > 0, "no type states a range");
    assert!(fields > 0, "no field states a range");
}

#[test]
fn a_type_with_no_evidence_states_no_versions() {
    let apex_class = named("ApexClass");
    assert_eq!(apex_class.versions(), None);
    for field in apex_class.fields() {
        let name = field.wire_name();
        assert_eq!(apex_class.field_versions(name), None, "{name}");
    }
    let status = named("ApexCodeUnitStatus");
    assert_eq!(status.versions(), None);
    assert_eq!(status.versioned_values(), []);
    assert_eq!(status.value_versions("Active"), None);
}

#[test]
fn a_reply_type_of_an_api_states_no_versions() {
    for name in ["DeployResult", "CancelDeployResult", "RetrieveResult"] {
        let reply = named(name);
        assert_eq!(reply.versions(), None, "{name}");
        assert_eq!(reply.former_fields(), [], "{name}");
        for field in reply.fields() {
            let field = field.wire_name();
            assert_eq!(reply.field_versions(field), None, "{name}.{field}");
        }
    }
}

#[test]
fn an_ordinary_flow_is_accepted_at_every_supported_version() {
    let flow = named("Flow");
    assert_eq!(flow.versions(), None);
    assert_eq!(named("FlowCondition").field_versions("operator"), None);
    let operator = named("FlowComparisonOperator");
    assert_eq!(operator.versions(), None);
    assert_eq!(operator.value_versions("EqualTo"), None);
    let xml = fs::read_to_string(fixture_path(
        "retrieved/68.0/flows/sfdc_default_ReportExport_Protection_Flow.flow",
    ))
    .expect("the fixture is readable");
    for version in SUPPORTED {
        assert_eq!(elements(flow, version, &xml), [], "{version}");
        assert_eq!(values(flow, version, &xml), [], "{version}");
        parse_component_at("Flow", version, &xml)
            .unwrap_or_else(|error| panic!("{version}: {error}"));
    }
}

#[test]
fn a_flow_field_with_evidence_is_refused_only_where_the_org_shows_it_absent() {
    // An org's replies list `aggregationField` for FlowCondition at 67.0 and 68.0, not at 66.0.
    let since_67 = VersionRange::new(V67, V68);
    let condition = named("FlowCondition");
    assert!(condition.field("aggregationField").is_some());
    assert_eq!(condition.field_versions("aggregationField"), Some(since_67));
    let xml = FLOW.replacen(
        "<operator>EqualTo</operator>",
        "<aggregationField>Amount</aggregationField><operator>EqualTo</operator>",
        1,
    );
    let flow = named("Flow");
    assert_eq!(
        elements(flow, V66, &xml),
        [(
            "Flow/decisions/rules/conditions/aggregationField".to_owned(),
            Some(since_67)
        )]
    );
    assert_eq!(elements(flow, V67, &xml), []);
    assert_eq!(elements(flow, V68, &xml), []);
}

#[test]
fn a_settings_document_of_a_type_with_no_evidence_is_accepted_at_the_earliest_version() {
    let settings = named("AccountSettings");
    assert_eq!(settings.kind(), TypeKind::Settings);
    assert_eq!(settings.versions(), None);
    for version in SUPPORTED {
        assert_eq!(elements(settings, version, ACCOUNT_SETTINGS.as_str()), []);
        parse_component_at("AccountSettings", version, ACCOUNT_SETTINGS.as_str())
            .unwrap_or_else(|error| panic!("{version}: {error}"));
    }
}

#[test]
fn a_field_first_seen_in_the_latest_version_is_accepted_there_and_refused_before() {
    let oauth = named("ConnectedAppOauthConfig");
    assert_eq!(oauth.versions(), None);
    assert!(oauth.field("isDPopEnabled").is_some());
    assert_eq!(
        oauth.field_versions("isDPopEnabled"),
        Some(VersionRange::only(V68))
    );
    assert_eq!(oauth.field_versions("callbackUrl"), None);

    let xml = dpop_app();
    let connected_app = named("ConnectedApp");
    assert_eq!(elements(connected_app, V68, &xml), []);
    parse_component_at("ConnectedApp", V68, &xml).expect("declared at 68.0");
    parse_component("ConnectedApp", &xml).expect("declared by the types");

    let refused = vec![(
        "ConnectedApp/oauthConfig/isDPopEnabled".to_owned(),
        Some(VersionRange::only(V68)),
    )];
    for version in [V66, V67] {
        assert_eq!(elements(connected_app, version, &xml), refused, "{version}");
        match parse_component_at("ConnectedApp", version, &xml) {
            Err(ParseComponentError::Undeclared(found)) => {
                assert_eq!(found.len(), 1);
                assert_eq!(found[0].path(), "ConnectedApp/oauthConfig/isDPopEnabled");
                assert_eq!(found[0].version(), version);
                assert_eq!(found[0].declared_in(), Some(VersionRange::only(V68)));
            }
            other => panic!("{version}: {other:?}"),
        }
    }
}

#[test]
fn the_message_of_a_refusal_names_the_version_checked_and_the_versions_that_declare() {
    let error = parse_component_at("ConnectedApp", V67, &dpop_app())
        .expect_err("isDPopEnabled is absent at 67.0");
    assert_eq!(
        error.to_string(),
        "the document holds elements or attributes the type does not declare at 67.0: \
         ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)"
    );
    let xml = connected_app("<notAField>1</notAField>");
    let error = parse_component_at("ConnectedApp", V67, &xml).expect_err("not a field");
    assert_eq!(
        error.to_string(),
        "the document holds elements or attributes the type does not declare at 67.0: \
         ConnectedApp/oauthConfig/notAField"
    );
}

#[test]
fn an_empty_element_of_a_field_absent_at_the_version_is_refused() {
    let connected_app_type = named("ConnectedApp");
    let refused = [(
        "ConnectedApp/oauthConfig/isDPopEnabled".to_owned(),
        Some(VersionRange::only(V68)),
    )];
    for tag in ["<isDPopEnabled/>", "<isDPopEnabled></isDPopEnabled>"] {
        let xml = connected_app(tag);
        assert_eq!(elements(connected_app_type, V67, &xml), refused, "{tag}");
        assert_eq!(elements(connected_app_type, V68, &xml), [], "{tag}");
    }
}

#[test]
fn a_field_seen_from_a_middle_version_is_refused_only_before_it() {
    let list = named("ActionableListDefinition");
    let since_67 = VersionRange::new(V67, V68);
    assert_eq!(list.field_versions("description"), Some(since_67));
    let xml = format!(
        r#"<ActionableListDefinition xmlns="{NAMESPACE}">
    <description>Open cases</description>
    <notAField>1</notAField>
</ActionableListDefinition>"#
    );
    let never = ("ActionableListDefinition/notAField".to_owned(), None);
    let before = (
        "ActionableListDefinition/description".to_owned(),
        Some(since_67),
    );
    assert_eq!(
        elements(list, V66, &xml),
        [before, never.clone()],
        "in document order"
    );
    assert_eq!(elements(list, V67, &xml), std::slice::from_ref(&never));
    assert_eq!(elements(list, V68, &xml), [never]);
}

#[test]
fn a_root_type_absent_before_the_latest_version_is_refused_there() {
    let app = named("AppFrameworkApp");
    assert_eq!(app.versions(), Some(VersionRange::only(V68)));
    let xml = format!(
        r#"<AppFrameworkApp xmlns="{NAMESPACE}"><notAField>1</notAField></AppFrameworkApp>"#
    );
    assert_eq!(
        elements(app, V68, &xml),
        [("AppFrameworkApp/notAField".to_owned(), None)]
    );
    // The root alone is reported, and nothing below it is checked.
    let refused = [("AppFrameworkApp".to_owned(), Some(VersionRange::only(V68)))];
    assert_eq!(elements(app, V66, &xml), refused);
    assert_eq!(elements(app, V67, &xml), refused);
    let error = parse_component_at("AppFrameworkApp", V66, &xml).expect_err("absent at 66.0");
    assert_eq!(
        error.to_string(),
        "the document holds elements or attributes the type does not declare at 66.0: \
         AppFrameworkApp (declared in 68.0)"
    );
}

#[test]
fn a_root_of_another_name_is_declared_in_no_version() {
    let xml = format!(r#"<ApexTrigger xmlns="{NAMESPACE}"/>"#);
    assert_eq!(
        elements(named("ApexClass"), V68, &xml),
        [("ApexTrigger".to_owned(), None)]
    );
}

#[test]
fn a_former_field_is_refused_at_every_version_with_the_versions_that_declared_it() {
    // An org's replies list `aiAgentFieldLevelRecordAccesses` for BotVersion at 66.0 and 67.0
    // and not at 68.0, and the type does not hold it.
    let bot_version = named("BotVersion");
    let until_67 = VersionRange::new(V66, V67);
    let former: Vec<(&str, VersionRange)> = bot_version
        .former_fields()
        .iter()
        .map(|member| (member.name(), member.versions()))
        .collect();
    assert_eq!(former, [("aiAgentFieldLevelRecordAccesses", until_67)]);
    assert!(bot_version
        .field("aiAgentFieldLevelRecordAccesses")
        .is_none());
    assert_eq!(
        bot_version.field_versions("aiAgentFieldLevelRecordAccesses"),
        None,
        "not a field of the type"
    );

    let xml = bot_version_with_a_former_field();
    let former = (
        "BotVersion/aiAgentFieldLevelRecordAccesses".to_owned(),
        Some(until_67),
    );
    let never = ("BotVersion/neverAField".to_owned(), None);
    for version in SUPPORTED {
        assert_eq!(
            elements(bot_version, version, &xml),
            [former.clone(), never.clone()],
            "{version}"
        );
    }

    let message = |parsed: Result<_, ParseComponentError>| match parsed {
        Ok(_) => panic!("the document is refused"),
        Err(error) => error.to_string(),
    };
    let at_latest = "the document holds elements or attributes the type does not declare: \
                     BotVersion/aiAgentFieldLevelRecordAccesses (declared in 66.0 to 67.0), \
                     BotVersion/neverAField";
    assert_eq!(
        message(parse_component_at("BotVersion", V68, &xml)),
        at_latest
    );
    assert_eq!(message(parse_component("BotVersion", &xml)), at_latest);
    assert_eq!(
        message(parse_component_at("BotVersion", V66, &xml)),
        "the document holds elements or attributes the type does not declare at 66.0: \
         BotVersion/aiAgentFieldLevelRecordAccesses \
         (declared in 66.0 to 67.0, which the types of 68.0 do not hold), \
         BotVersion/neverAField"
    );
}

#[test]
fn an_xsi_type_that_names_a_subtype_absent_at_the_version_is_refused() {
    // `ReadResult.records` holds `Metadata`, which `AppFrameworkApp` extends.
    let read_result = named("ReadResult");
    let records = read_result.field("records").expect("declared");
    assert_eq!(read_result.field_versions("records"), None);
    let metadata = records.target_type().expect("a generated type");
    assert_eq!(metadata.versions(), None);
    assert!(named("AppFrameworkApp").extends(metadata));

    let xml = format!(
        r#"<ReadResult xmlns="{NAMESPACE}" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
    <records xsi:type="AppFrameworkApp"><fullName>A</fullName><notAField>1</notAField></records>
    <records xsi:type="ApexClass"><fullName>B</fullName></records>
</ReadResult>"#
    );
    let refused = [(
        "ReadResult/records".to_owned(),
        Some(VersionRange::only(V68)),
    )];
    assert_eq!(elements(read_result, V66, &xml), refused);
    assert_eq!(elements(read_result, V67, &xml), refused);
    // At 68.0 the subtype is accepted and its content is checked against it.
    assert_eq!(
        elements(read_result, V68, &xml),
        [("ReadResult/records/notAField".to_owned(), None)]
    );
}

#[test]
fn a_field_that_holds_a_type_absent_at_the_version_is_refused_without_an_xsi_type() {
    // `McpServerDefinition.resources` holds `McpServerResourceDefinition`, a type that
    // `describeMetadata` lists at 67.0 and 68.0 and not at 66.0.
    let since_67 = VersionRange::new(V67, V68);
    let server = named("McpServerDefinition");
    let resources = server.field("resources").expect("declared");
    assert_eq!(server.field_versions("resources"), None);
    let resource = resources.target_type().expect("a generated type");
    assert_eq!(
        resource.salesforce_name(),
        Some("McpServerResourceDefinition")
    );
    assert_eq!(resource.versions(), Some(since_67));
    let xml =
        format!(r#"<McpServerDefinition xmlns="{NAMESPACE}"><resources/></McpServerDefinition>"#);
    assert_eq!(
        elements(server, V66, &xml),
        [("McpServerDefinition/resources".to_owned(), Some(since_67))]
    );
    assert_eq!(elements(server, V67, &xml), []);
}

/// The message of the refusal of `version`, which is outside the supported versions.
fn unsupported(version: ApiVersion) -> String {
    let xml = dpop_app();
    let checked = |error: UnsupportedApiVersionError| {
        assert_eq!(error.version(), version);
        assert_eq!(error.supported(), SUPPORTED_API_VERSIONS);
        error.to_string()
    };
    let message = match undeclared_elements_at(named("ConnectedApp"), version, &xml) {
        Err(XmlError::UnsupportedApiVersion(error)) => checked(error),
        other => panic!("{version}: {other:?}"),
    };
    match undeclared_values_at(named("ConnectedApp"), version, &xml) {
        Err(XmlError::UnsupportedApiVersion(error)) => assert_eq!(checked(error), message),
        other => panic!("{version}: {other:?}"),
    }
    match parse_component_at("ConnectedApp", version, &xml) {
        Err(error @ ParseComponentError::UnsupportedApiVersion(_)) => {
            assert_eq!(error.to_string(), message);
        }
        other => panic!("{version}: {other:?}"),
    }
    message
}

#[test]
fn a_version_outside_the_supported_versions_is_an_error_that_names_both() {
    assert_eq!(
        unsupported(ApiVersion::new(65)),
        "the API version 65.0 is not one of the supported versions, 66.0 to 68.0"
    );
    assert_eq!(
        unsupported(ApiVersion::new(69)),
        "the API version 69.0 is not one of the supported versions, 66.0 to 68.0"
    );
}

#[test]
fn an_unknown_type_is_reported_before_an_unsupported_version() {
    assert!(matches!(
        parse_component_at("NotAType", ApiVersion::new(65), "<NotAType/>"),
        Err(ParseComponentError::UnknownType { .. })
    ));
}

const fn string_field(name: &'static str) -> FieldDescriptor {
    FieldDescriptor::new(
        name,
        name,
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    )
}

static BASE_FIELDS: [FieldDescriptor; 2] =
    [string_field("callbackUrl"), string_field("isDPopEnabled")];

/// A base built here under the Salesforce name of a generated type,
/// `ConnectedAppOauthConfig`, whose `isDPopEnabled` an org's replies list at 68.0 alone.
static BASE: TypeDescriptor = TypeDescriptor::new(
    "WidgetBase",
    Some("ConnectedAppOauthConfig"),
    TypeKind::MetadataBase,
    "tests::widget",
    "widget",
)
.with_fields(&BASE_FIELDS);

static WIDGET_FIELDS: [FieldDescriptor; 3] = [
    string_field("callbackUrl"),
    string_field("isDPopEnabled"),
    string_field("label"),
];

/// A type under a name that no generated type has, with the fields of [`BASE`] merged in.
static WIDGET: TypeDescriptor = TypeDescriptor::new(
    "Widget",
    Some("Widget"),
    TypeKind::MetadataComponent,
    "tests::widget",
    "widget",
)
.with_bases(&[TypeRef::new(&BASE)])
.with_fields(&WIDGET_FIELDS);

#[test]
fn a_descriptor_built_under_no_generated_name_states_no_versions_of_its_own() {
    assert_eq!(WIDGET.versions(), None);
    assert_eq!(WIDGET.field_versions("label"), None);
    assert_eq!(WIDGET.field_versions("notAField"), None);
    assert_eq!(WIDGET.former_fields(), []);
    assert_eq!(WIDGET.versioned_values(), []);
    assert_eq!(WIDGET.former_values(), []);
    for version in SUPPORTED {
        assert_eq!(
            elements(&WIDGET, version, "<Widget><label>A</label></Widget>"),
            [],
            "{version}"
        );
    }
}

#[test]
fn a_descriptor_built_under_the_name_of_a_generated_type_has_that_type_s_versions() {
    let only_68 = VersionRange::only(V68);
    assert_eq!(BASE.field_versions("isDPopEnabled"), Some(only_68));
    assert_eq!(BASE.field_versions("callbackUrl"), None);
    let named_for = |name: &'static str, kind: TypeKind| {
        TypeDescriptor::new("Built", Some(name), kind, "tests::widget", "widget")
            .with_fields(&BASE_FIELDS)
    };
    let app = named_for("AppFrameworkApp", TypeKind::MetadataComponent);
    assert_eq!(app.versions(), Some(only_68));
    let bot_version = named_for("BotVersion", TypeKind::NestedValue);
    assert_eq!(
        bot_version.former_fields(),
        named("BotVersion").former_fields()
    );
    // The table describes Metadata API types, and not a Tooling API record or an index of
    // the same name.
    for kind in [TypeKind::ToolingRecord, TypeKind::Index] {
        assert_eq!(named_for("AppFrameworkApp", kind).versions(), None);
        let oauth = named_for("ConnectedAppOauthConfig", kind);
        assert_eq!(oauth.field_versions("isDPopEnabled"), None);
        assert_eq!(named_for("BotVersion", kind).former_fields(), []);
    }
    let unnamed = TypeDescriptor::new(
        "Built",
        None,
        TypeKind::NestedValue,
        "tests::widget",
        "widget",
    );
    assert_eq!(unnamed.versions(), None);
}

#[test]
fn an_inherited_field_is_refused_where_the_base_that_declares_it_states_it_absent() {
    assert!(WIDGET.extends(&BASE));
    let only_68 = VersionRange::only(V68);
    assert_eq!(WIDGET.field_versions("isDPopEnabled"), Some(only_68));
    assert_eq!(WIDGET.field_versions("callbackUrl"), None);
    let xml = "<Widget><callbackUrl>u</callbackUrl><isDPopEnabled>true</isDPopEnabled></Widget>";
    let refused = [("Widget/isDPopEnabled".to_owned(), Some(only_68))];
    assert_eq!(elements(&WIDGET, V66, xml), refused);
    assert_eq!(elements(&WIDGET, V67, xml), refused);
    assert_eq!(elements(&WIDGET, V68, xml), []);
}

/// An ApexClass whose `status` holds `status`, with `extra` after it.
fn apex_class(status: &str, extra: &str) -> String {
    format!(
        r#"<ApexClass xmlns="{NAMESPACE}">
    <apiVersion>66.0</apiVersion>
    <status>{status}</status>
    {extra}
</ApexClass>"#
    )
}

/// A BotVersion with a former field and an element that was never a field.
fn bot_version_with_a_former_field() -> String {
    format!(
        r#"<BotVersion xmlns="{NAMESPACE}">
    <aiAgentFieldLevelRecordAccesses><x>1</x></aiAgentFieldLevelRecordAccesses>
    <neverAField>1</neverAField>
</BotVersion>"#
    )
}

#[test]
fn a_check_without_a_version_is_the_check_as_the_last_supported_version() {
    let latest = SUPPORTED_API_VERSIONS.until();
    let documents = [
        // An undeclared element and an undeclared enum value.
        (
            "ApexClass",
            apex_class("Retired", "<packageName>p</packageName>"),
        ),
        // A field with a range and an element that was never a field.
        (
            "ConnectedApp",
            connected_app("<isDPopEnabled>true</isDPopEnabled><notAField>1</notAField>"),
        ),
        // A former field.
        ("BotVersion", bot_version_with_a_former_field()),
        // A type with a range, under another root name.
        (
            "AppFrameworkApp",
            format!(r#"<Other xmlns="{NAMESPACE}"/>"#),
        ),
        ("Flow", FLOW.to_owned()),
    ];
    let (mut any_element, mut any_value) = (false, false);
    for (name, xml) in &documents {
        let descriptor = named(name);
        let without = undeclared_elements(descriptor, xml).expect("well-formed");
        let at_latest = undeclared_elements_at(descriptor, latest, xml).expect("well-formed");
        assert_eq!(without, at_latest, "{name}");
        assert!(without.iter().all(|element| element.version() == latest));
        any_element |= !without.is_empty();

        let without = undeclared_values(descriptor, xml).expect("well-formed");
        let at_latest = undeclared_values_at(descriptor, latest, xml).expect("well-formed");
        assert_eq!(without, at_latest, "{name}");
        assert!(without.iter().all(|value| value.version() == latest));
        any_value |= !without.is_empty();

        let outcome = |parsed: Result<_, ParseComponentError>| match parsed {
            Ok(_) => "parsed".to_owned(),
            Err(error) => format!("{error:?}: {error}"),
        };
        assert_eq!(
            outcome(parse_component(name, xml)),
            outcome(parse_component_at(name, latest, xml)),
            "{name}"
        );
    }
    assert!(any_element && any_value, "the documents hold neither");
}

#[test]
fn the_message_of_a_check_as_the_last_version_names_no_version() {
    let message = |parsed: Result<_, ParseComponentError>| match parsed {
        Ok(_) => panic!("the document is refused"),
        Err(error) => error.to_string(),
    };
    let xml = connected_app("<notAField>1</notAField>");
    let elements = "the document holds elements or attributes the type does not declare: \
                    ConnectedApp/oauthConfig/notAField";
    assert_eq!(message(parse_component("ConnectedApp", &xml)), elements);
    assert_eq!(
        message(parse_component_at("ConnectedApp", V68, &xml)),
        elements
    );

    let xml = apex_class("s3cret", "");
    let values = "the document holds enum values the type does not declare, in: ApexClass/status";
    assert_eq!(message(parse_component("ApexClass", &xml)), values);
    assert_eq!(
        message(parse_component_at("ApexClass", V67, &xml)),
        "the document holds enum values the type does not declare at 67.0, in: ApexClass/status"
    );
}

#[test]
fn the_debug_output_of_an_undeclared_value_shows_its_versions_and_never_its_text() {
    let xml = apex_class("s3cret", "<packageName>p</packageName>");
    let values = undeclared_values_at(named("ApexClass"), V67, &xml).expect("well-formed");
    let debug = format!("{values:?}");
    assert!(
        debug.contains("version: ApiVersion(67)") && debug.contains("declared_in: None"),
        "{debug}"
    );
    assert!(!debug.contains("s3cret"), "{debug}");
    let elements = undeclared_elements_at(named("ApexClass"), V67, &xml).expect("well-formed");
    assert_eq!(
        format!("{elements:?}"),
        "[UndeclaredElement { path: \"ApexClass/packageName\", version: ApiVersion(67), \
         declared_in: None }]"
    );
}

#[test]
fn the_members_of_a_type_serialize_by_name_with_their_versions() {
    assert_eq!(
        serde_json::to_value(named("BotVersion").former_fields()).expect("serializes"),
        serde_json::json!([{
            "name": "aiAgentFieldLevelRecordAccesses",
            "versions": { "since": "66.0", "until": "67.0" }
        }])
    );
}

/// One name of the committed version table: its section, its owner when the section lists
/// members, and the name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct TableEntry {
    section: String,
    owner: Option<String>,
    name: String,
}

/// Every name the committed `version_table.rs` lists, in the order it lists them.
fn committed_table() -> Vec<TableEntry> {
    let text = include_str!("../src/version_table.rs");
    assert!(!text.contains('\\'), "a name is written with an escape");
    let spaced: String = text
        .lines()
        .filter(|line| !line.starts_with("//"))
        .flat_map(|line| line.chars().chain(['\n']))
        .flat_map(|c| match c {
            '[' | ']' | '{' | '}' => vec![' ', c, ' '],
            ',' => vec![' '],
            other => vec![other],
        })
        .collect();
    let mut entries = Vec::new();
    let (mut section, mut owner, mut in_members) = (String::new(), None::<String>, false);
    for token in spaced.split_whitespace() {
        match token {
            "[" => in_members = true,
            "]" => (in_members, owner) = (false, None),
            "{" | "}" | "crate::descriptor::version_table!" => {}
            number if number.bytes().all(|b| b.is_ascii_digit()) => {}
            literal if literal.starts_with('"') => {
                let name = literal.trim_matches('"').to_owned();
                if section == "types" || in_members {
                    entries.push(TableEntry {
                        section: section.clone(),
                        owner: owner.clone(),
                        name,
                    });
                } else {
                    owner = Some(name);
                }
            }
            name => name.clone_into(&mut section),
        }
    }
    entries
}

/// The committed table names only what the generated types have, in the order the lookups
/// need, and every entry is what the accessor of its section returns.
#[test]
fn the_committed_version_table_names_only_generated_types_and_their_members() {
    let entries = committed_table();
    let mut sorted = entries.clone();
    sorted.sort();
    sorted.dedup();
    let by_section = |entries: &[TableEntry]| -> Vec<TableEntry> {
        let mut entries = entries.to_vec();
        entries.sort_by(|a, b| a.section.cmp(&b.section));
        entries
    };
    assert_eq!(by_section(&entries), sorted, "an unsorted or repeated name");

    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for entry in &entries {
        *counts.entry(entry.section.as_str()).or_default() += 1;
        let TableEntry {
            section,
            owner,
            name,
        } = entry;
        let owners: Vec<&TypeDescriptor> = catalog()
            .types_named(owner.as_deref().unwrap_or(name))
            .collect();
        assert!(!owners.is_empty(), "{entry:?}: no generated type");
        let listed =
            |members: &[MemberVersions]| members.iter().any(|member| member.name() == name);
        let holds = |owner: &&TypeDescriptor| match section.as_str() {
            "types" => owner.kind() != TypeKind::Enum && owner.versions().is_some(),
            "FIELDS" => owner.field(name).is_some() && owner.field_versions(name).is_some(),
            "VALUES" => {
                owner.declared_values().contains(&name.as_str())
                    && owner.value_versions(name).is_some()
            }
            "FORMER_FIELDS" => owner.field(name).is_none() && listed(owner.former_fields()),
            "FORMER_VALUES" => {
                !owner.declared_values().contains(&name.as_str()) && listed(owner.former_values())
            }
            other => panic!("{other} is not a section of the table"),
        };
        assert!(owners.iter().any(holds), "{entry:?}: not in the types");
    }
    assert_eq!(counts.get("types"), Some(&79));
    // The history names 213 fields: 4 are former fields, and 7 are of a type whose generated
    // struct lacks them, which the generator lists in its summary.
    assert_eq!(counts.get("FIELDS"), Some(&202));
    assert_eq!(counts.get("FORMER_FIELDS"), Some(&4));
    assert_eq!(counts.get("VALUES"), None);
    assert_eq!(counts.get("FORMER_VALUES"), None);
}

#[test]
#[should_panic(expected = "a version range begins at or before the version it ends at")]
fn a_range_that_ends_before_it_begins_is_refused() {
    let _ = VersionRange::new(V68, V67);
}
