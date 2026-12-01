//! The API versions the descriptors state, and the strict checks of a document as a version,
//! with every feature enabled.

use busbar_sf_types::descriptor::{
    catalog, undeclared_elements, undeclared_values, ApiVersion, FieldDescriptor, FieldTarget,
    MemberVersions, Multiplicity, Presence, ScalarKind, TypeDescriptor, TypeKind, TypeRef,
    UnsupportedApiVersionError, VersionRange,
};
use busbar_sf_types::dyn_component::{parse_component_strict, ParseComponentError};
use busbar_sf_types::traits::XmlError;
use busbar_sf_types::{API_VERSION, SUPPORTED_API_VERSIONS};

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
    undeclared_elements(descriptor, version, xml)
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
    undeclared_values(descriptor, version, xml)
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

/// The account settings of the NPSP fixtures.
const ACCOUNT_SETTINGS: &str =
    include_str!("fixtures/npsp/unpackaged/config/trial_tso/settings/Account.settings");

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
            if let Some(range) = field.versions() {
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
        assert_eq!(field.versions(), None, "{}", field.wire_name());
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
            assert_eq!(field.versions(), None, "{name}.{}", field.wire_name());
        }
    }
}

#[test]
fn an_ordinary_flow_is_accepted_at_every_supported_version() {
    let flow = named("Flow");
    assert_eq!(flow.versions(), None);
    let condition = named("FlowCondition");
    assert_eq!(
        condition.field("operator").expect("declared").versions(),
        None
    );
    let operator = named("FlowComparisonOperator");
    assert_eq!(operator.versions(), None);
    assert_eq!(operator.value_versions("EqualTo"), None);
    for version in SUPPORTED {
        assert_eq!(elements(flow, version, FLOW), [], "{version}");
        assert_eq!(values(flow, version, FLOW), [], "{version}");
        parse_component_strict("Flow", version, FLOW)
            .unwrap_or_else(|error| panic!("{version}: {error}"));
    }
}

#[test]
fn a_flow_field_with_evidence_is_refused_only_where_the_org_shows_it_absent() {
    // An org's replies list `aggregationField` for FlowCondition at 67.0 and 68.0, not at 66.0.
    let since_67 = VersionRange::new(V67, V68);
    let field = named("FlowCondition")
        .field("aggregationField")
        .expect("declared");
    assert_eq!(field.versions(), Some(since_67));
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
        assert_eq!(elements(settings, version, ACCOUNT_SETTINGS), []);
        parse_component_strict("AccountSettings", version, ACCOUNT_SETTINGS)
            .unwrap_or_else(|error| panic!("{version}: {error}"));
    }
}

#[test]
fn a_field_first_seen_in_the_latest_version_is_accepted_there_and_refused_before() {
    let oauth = named("ConnectedAppOauthConfig");
    assert_eq!(oauth.versions(), None);
    let field = oauth.field("isDPopEnabled").expect("declared");
    assert_eq!(field.versions(), Some(VersionRange::only(V68)));
    assert_eq!(
        oauth.field("callbackUrl").expect("declared").versions(),
        None
    );

    let xml = dpop_app();
    let connected_app = named("ConnectedApp");
    assert_eq!(elements(connected_app, V68, &xml), []);
    parse_component_strict("ConnectedApp", V68, &xml).expect("declared at 68.0");

    let refused = vec![(
        "ConnectedApp/oauthConfig/isDPopEnabled".to_owned(),
        Some(VersionRange::only(V68)),
    )];
    for version in [V66, V67] {
        assert_eq!(elements(connected_app, version, &xml), refused, "{version}");
        match parse_component_strict("ConnectedApp", version, &xml) {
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
    let error = parse_component_strict("ConnectedApp", V67, &dpop_app())
        .expect_err("isDPopEnabled is absent at 67.0");
    assert_eq!(
        error.to_string(),
        "the document holds elements the type does not declare at 67.0: \
         ConnectedApp/oauthConfig/isDPopEnabled (declared in 68.0)"
    );
    let xml = connected_app("<notAField>1</notAField>");
    let error = parse_component_strict("ConnectedApp", V67, &xml).expect_err("not a field");
    assert_eq!(
        error.to_string(),
        "the document holds elements the type does not declare at 67.0: \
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
    assert_eq!(
        list.field("description").expect("declared").versions(),
        Some(since_67)
    );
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
    let error = parse_component_strict("AppFrameworkApp", V66, &xml).expect_err("absent at 66.0");
    assert_eq!(
        error.to_string(),
        "the document holds elements the type does not declare at 66.0: \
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
    assert_eq!(
        bot_version.former_fields(),
        [MemberVersions::new(
            "aiAgentFieldLevelRecordAccesses",
            until_67
        )]
    );
    assert!(bot_version
        .field("aiAgentFieldLevelRecordAccesses")
        .is_none());

    let xml = format!(
        r#"<BotVersion xmlns="{NAMESPACE}">
    <aiAgentFieldLevelRecordAccesses><x>1</x></aiAgentFieldLevelRecordAccesses>
    <neverAField>1</neverAField>
</BotVersion>"#
    );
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

    let displayed = |version: ApiVersion| {
        undeclared_elements(bot_version, version, &xml).expect("well-formed")[0].to_string()
    };
    assert_eq!(
        displayed(V68),
        "BotVersion/aiAgentFieldLevelRecordAccesses (declared in 66.0 to 67.0)"
    );
    assert_eq!(
        displayed(V66),
        "BotVersion/aiAgentFieldLevelRecordAccesses \
         (declared in 66.0 to 67.0, which the types of 68.0 do not hold)"
    );
}

#[test]
fn an_xsi_type_that_names_a_subtype_absent_at_the_version_is_refused() {
    // `ReadResult.records` holds `Metadata`, which `AppFrameworkApp` extends.
    let read_result = named("ReadResult");
    let records = read_result.field("records").expect("declared");
    assert_eq!(records.versions(), None);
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
    assert_eq!(resources.versions(), None);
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

    // The same with descriptors built here.
    let widget_xml = "<Widget><part><label>A</label></part></Widget>";
    assert_eq!(
        elements(&WIDGET, V66, widget_xml),
        [("Widget/part".to_owned(), Some(since_67))]
    );
    assert_eq!(elements(&WIDGET, V67, widget_xml), []);
    assert_eq!(WIDGET.field("part").expect("declared").versions(), None);
}

/// The message of the refusal of `version`, which is outside the supported versions.
fn unsupported(version: ApiVersion) -> String {
    let xml = dpop_app();
    let checked = |error: UnsupportedApiVersionError| {
        assert_eq!(error.version(), version);
        assert_eq!(error.supported(), SUPPORTED_API_VERSIONS);
        error.to_string()
    };
    let message = match undeclared_elements(named("ConnectedApp"), version, &xml) {
        Err(XmlError::UnsupportedApiVersion(error)) => checked(error),
        other => panic!("{version}: {other:?}"),
    };
    match undeclared_values(named("ConnectedApp"), version, &xml) {
        Err(XmlError::UnsupportedApiVersion(error)) => assert_eq!(checked(error), message),
        other => panic!("{version}: {other:?}"),
    }
    match parse_component_strict("ConnectedApp", version, &xml) {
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
        parse_component_strict("NotAType", ApiVersion::new(65), "<NotAType/>"),
        Err(ParseComponentError::UnknownType { .. })
    ));
}

/// An enum whose `Square` an org shows absent at 66.0, and whose `Oval` it declared until 67.0.
static SHAPE: TypeDescriptor = TypeDescriptor::new(
    "Shape",
    Some("Shape"),
    TypeKind::Enum,
    "tests::widget",
    "widget",
)
.with_declared_values(&["Round", "Square"])
.with_versioned_values(&[MemberVersions::new("Square", VersionRange::new(V67, V68))])
.with_former_values(&[MemberVersions::new("Oval", VersionRange::new(V66, V67))]);

/// A struct that an org shows absent at 66.0.
static PART: TypeDescriptor = TypeDescriptor::new(
    "Part",
    Some("Part"),
    TypeKind::NestedValue,
    "tests::widget",
    "widget",
)
.with_versions(VersionRange::new(V67, V68))
.with_fields(&PART_FIELDS);

static PART_FIELDS: [FieldDescriptor; 1] = [string_field("label")];

const fn string_field(name: &'static str) -> FieldDescriptor {
    FieldDescriptor::new(
        name,
        name,
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Scalar(ScalarKind::String),
    )
}

/// `size` is a field that an org shows absent before 68.0; the base declares it and the
/// subtype has it merged in.
const SIZE: FieldDescriptor = string_field("size").with_versions(VersionRange::only(V68));

static BASE_FIELDS: [FieldDescriptor; 1] = [SIZE];

static BASE: TypeDescriptor = TypeDescriptor::new(
    "WidgetBase",
    Some("WidgetBase"),
    TypeKind::MetadataBase,
    "tests::widget",
    "widget",
)
.with_fields(&BASE_FIELDS);

static WIDGET_FIELDS: [FieldDescriptor; 4] = [
    SIZE,
    FieldDescriptor::new(
        "shapes",
        "shapes",
        Presence::Optional,
        Multiplicity::List,
        FieldTarget::Type(TypeRef::new(&SHAPE)),
    ),
    FieldDescriptor::new(
        "part",
        "part",
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Type(TypeRef::new(&PART)),
    ),
    string_field("label"),
];

static WIDGET: TypeDescriptor = TypeDescriptor::new(
    "Widget",
    Some("Widget"),
    TypeKind::MetadataComponent,
    "tests::widget",
    "widget",
)
.with_bases(&[TypeRef::new(&BASE)])
.with_fields(&WIDGET_FIELDS)
.with_former_fields(&[MemberVersions::new("legacy", VersionRange::only(V66))]);

/// The undeclared values of a `Widget` document with `body` at `version`.
fn widget_values(version: ApiVersion, body: &str) -> Vec<(String, String, Option<VersionRange>)> {
    values(&WIDGET, version, &format!("<Widget>{body}</Widget>"))
}

#[test]
fn a_descriptor_built_without_versions_states_none_and_is_accepted_at_every_version() {
    let label = WIDGET.field("label").expect("declared");
    assert_eq!(label.versions(), None);
    assert_eq!(WIDGET.versions(), None);
    assert_eq!(BASE.former_fields(), []);
    for version in SUPPORTED {
        assert_eq!(
            elements(&WIDGET, version, "<Widget><label>A</label></Widget>"),
            [],
            "{version}"
        );
    }
}

#[test]
fn an_inherited_field_is_refused_where_the_subtype_states_it_absent() {
    assert!(WIDGET.extends(&BASE));
    let only_68 = VersionRange::only(V68);
    assert_eq!(
        WIDGET.field("size").expect("merged in").versions(),
        Some(only_68)
    );
    let xml = "<Widget><size>1</size></Widget>";
    let refused = [("Widget/size".to_owned(), Some(only_68))];
    assert_eq!(elements(&WIDGET, V66, xml), refused);
    assert_eq!(elements(&WIDGET, V67, xml), refused);
    assert_eq!(elements(&WIDGET, V68, xml), []);
}

#[test]
fn a_value_is_refused_only_where_its_enum_states_it_absent() {
    let body = "<shapes>Round</shapes><shapes>Square</shapes><shapes>Oval</shapes>\
                <shapes>Star</shapes><shapes></shapes>";
    let shapes = "Widget/shapes".to_owned();
    let square = (
        shapes.clone(),
        "Square".to_owned(),
        Some(VersionRange::new(V67, V68)),
    );
    // A former value is refused at every version, those that declared it included.
    let oval = (
        shapes.clone(),
        "Oval".to_owned(),
        Some(VersionRange::new(V66, V67)),
    );
    let star = (shapes, "Star".to_owned(), None);
    assert_eq!(
        widget_values(V66, body),
        [square, oval.clone(), star.clone()]
    );
    assert_eq!(widget_values(V67, body), [oval.clone(), star.clone()]);
    assert_eq!(widget_values(V68, body), [oval, star]);

    assert_eq!(SHAPE.value_versions("Round"), None);
    assert_eq!(
        SHAPE.value_versions("Square"),
        Some(VersionRange::new(V67, V68))
    );
    assert_eq!(SHAPE.value_versions("Oval"), None, "not a declared value");
    assert_eq!(
        SHAPE.former_values(),
        [MemberVersions::new("Oval", VersionRange::new(V66, V67))]
    );
}

#[test]
fn an_undeclared_value_is_displayed_as_its_path_and_versions_and_never_its_text() {
    let found = undeclared_values(
        &WIDGET,
        V66,
        "<Widget><shapes>Square</shapes><shapes>Oval</shapes><shapes>s3cret</shapes></Widget>",
    )
    .expect("well-formed");
    let displayed: Vec<String> = found.iter().map(ToString::to_string).collect();
    assert_eq!(
        displayed,
        [
            "Widget/shapes (declared in 67.0 to 68.0)",
            "Widget/shapes (declared in 66.0 to 67.0, which the types of 68.0 do not hold)",
            "Widget/shapes",
        ]
    );
    let debug = format!("{found:?}");
    assert!(debug.contains("declared_in"), "{debug}");
    assert!(
        !debug.contains("Square") && !debug.contains("s3cret"),
        "{debug}"
    );
}

#[test]
fn a_former_field_of_a_built_descriptor_is_refused_with_its_versions() {
    let xml = "<Widget><legacy>1</legacy></Widget>";
    for version in SUPPORTED {
        assert_eq!(
            elements(&WIDGET, version, xml),
            [("Widget/legacy".to_owned(), Some(VersionRange::only(V66)))],
            "{version}"
        );
    }
}

#[test]
fn a_descriptor_serializes_its_versions_by_name() {
    let json = serde_json::to_value(SHAPE).expect("serializes");
    assert_eq!(json["versions"], serde_json::Value::Null);
    assert_eq!(
        json["declared_values"],
        serde_json::json!(["Round", "Square"])
    );
    assert_eq!(
        json["versioned_values"],
        serde_json::json!([
            { "name": "Square", "versions": { "since": "67.0", "until": "68.0" } }
        ])
    );
    assert_eq!(
        json["former_values"],
        serde_json::json!([
            { "name": "Oval", "versions": { "since": "66.0", "until": "67.0" } }
        ])
    );
    let json = serde_json::to_value(WIDGET).expect("serializes");
    assert_eq!(
        json["former_fields"],
        serde_json::json!([
            { "name": "legacy", "versions": { "since": "66.0", "until": "66.0" } }
        ])
    );
    assert_eq!(
        json["fields"][0]["versions"],
        serde_json::json!({ "since": "68.0", "until": "68.0" })
    );
    assert_eq!(json["fields"][3]["versions"], serde_json::Value::Null);
}

static OVAL_AT_66: [MemberVersions; 1] = [MemberVersions::new("Oval", VersionRange::only(V66))];
static ROUND_AT_66: [MemberVersions; 1] = [MemberVersions::new("Round", VersionRange::only(V66))];
static LABEL_AT_66: [MemberVersions; 1] = [MemberVersions::new("label", VersionRange::only(V66))];

#[test]
#[should_panic(expected = "a value with a range is one of the declared values")]
fn a_range_for_a_value_the_enum_does_not_declare_is_refused() {
    let _ = TypeDescriptor::new("Shape", None, TypeKind::Enum, "tests::widget", "widget")
        .with_declared_values(&["Round", "Square"])
        .with_versioned_values(&OVAL_AT_66);
}

#[test]
#[should_panic(expected = "a former value is not one of the declared values")]
fn a_former_value_that_the_enum_declares_is_refused() {
    let _ = TypeDescriptor::new("Shape", None, TypeKind::Enum, "tests::widget", "widget")
        .with_declared_values(&["Round", "Square"])
        .with_former_values(&ROUND_AT_66);
}

#[test]
#[should_panic(expected = "the declared values are set before")]
fn declared_values_set_after_the_values_with_a_range_are_refused() {
    let _ = TypeDescriptor::new("Shape", None, TypeKind::Enum, "tests::widget", "widget")
        .with_former_values(&OVAL_AT_66)
        .with_declared_values(&["Oval"]);
}

#[test]
#[should_panic(expected = "a former field is not a field of the type")]
fn a_former_field_that_the_type_has_is_refused() {
    let _ = TypeDescriptor::new(
        "Widget",
        None,
        TypeKind::NestedValue,
        "tests::widget",
        "widget",
    )
    .with_fields(&PART_FIELDS)
    .with_former_fields(&LABEL_AT_66);
}

#[test]
#[should_panic(expected = "a former field is not a field of the type")]
fn fields_that_hold_a_former_field_set_before_them_are_refused() {
    let _ = TypeDescriptor::new(
        "Widget",
        None,
        TypeKind::NestedValue,
        "tests::widget",
        "widget",
    )
    .with_former_fields(&LABEL_AT_66)
    .with_fields(&PART_FIELDS);
}

#[test]
#[should_panic(expected = "a version range begins at or before the version it ends at")]
fn a_range_that_ends_before_it_begins_is_refused() {
    let _ = VersionRange::new(V68, V67);
}
