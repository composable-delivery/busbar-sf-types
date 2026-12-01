//! The API versions the descriptors state, and the strict checks of a document as a version,
//! with every feature enabled.

use busbar_sf_types::descriptor::{
    catalog, undeclared_elements, undeclared_values, ApiVersion, FieldDescriptor, FieldTarget,
    Multiplicity, ParseApiVersionError, Presence, TypeDescriptor, TypeKind, TypeRef,
    UnsupportedApiVersionError, VersionRange,
};
use busbar_sf_types::dyn_component::{parse_component_strict, ParseComponentError};
use busbar_sf_types::traits::XmlError;
use busbar_sf_types::{API_VERSION, SUPPORTED_API_VERSIONS};

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

const V66: ApiVersion = ApiVersion::new(66);
const V67: ApiVersion = ApiVersion::new(67);
const V68: ApiVersion = ApiVersion::new(68);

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
        .map(|element| (element.path().to_owned(), element.declared_in()))
        .collect()
}

/// A connected app whose OAuth configuration holds `isDPopEnabled`, a field that
/// `ConnectedAppOauthConfig` declares from 68.0.
fn connected_app() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ConnectedApp xmlns="{NAMESPACE}">
    <contactEmail>admin@example.com</contactEmail>
    <label>Example</label>
    <oauthConfig>
        <callbackUrl>https://example.com/callback</callbackUrl>
        <isDPopEnabled>true</isDPopEnabled>
        <scopes>Api</scopes>
    </oauthConfig>
</ConnectedApp>"#
    )
}

#[test]
fn a_version_is_its_major_number_written_with_point_zero() {
    assert_eq!("68.0".parse(), Ok(V68));
    assert_eq!(V68.to_string(), "68.0");
    assert_eq!(V68.major(), 68);
    assert!(V66 < V67 && V67 < V68);
    for text in [
        "", ".0", "68", "68.", "68.1", "68.00", "v68.0", " 68.0", "68.0 ", "+68.0", "-68.0",
        "6 8.0", "99999.0",
    ] {
        assert_eq!(
            text.parse::<ApiVersion>(),
            Err(ParseApiVersionError),
            "{text:?}"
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

#[test]
fn every_descriptor_states_supported_versions() {
    let within = |range: VersionRange| {
        SUPPORTED_API_VERSIONS.contains(range.since())
            && SUPPORTED_API_VERSIONS.contains(range.until())
    };
    for descriptor in catalog().types() {
        let name = descriptor.rust_name();
        assert!(within(descriptor.versions()), "{name}");
        for field in descriptor.fields() {
            assert!(within(field.versions()), "{name}.{}", field.wire_name());
        }
        let values = descriptor.declared_values();
        assert_eq!(descriptor.declared_value_versions().len(), values.len());
        for (value, versions) in values.iter().zip(descriptor.declared_value_versions()) {
            assert!(within(versions), "{name}: {value}");
            assert_eq!(descriptor.value_versions(value), Some(versions));
        }
        assert_eq!(descriptor.value_versions("not a declared value"), None);
    }
}

#[test]
fn a_type_in_every_supported_version_states_them_all() {
    let apex_class = named("ApexClass");
    assert_eq!(apex_class.versions(), SUPPORTED_API_VERSIONS);
    for field in apex_class.fields() {
        assert_eq!(
            field.versions(),
            SUPPORTED_API_VERSIONS,
            "{}",
            field.wire_name()
        );
    }
    let status = named("ApexCodeUnitStatus");
    assert!(status
        .declared_value_versions()
        .all(|versions| versions == SUPPORTED_API_VERSIONS));
}

#[test]
fn a_reply_type_of_an_api_states_the_latest_version_alone() {
    let latest = VersionRange::only(SUPPORTED_API_VERSIONS.until());
    for name in ["DeployResult", "CancelDeployResult", "RetrieveResult"] {
        let reply = named(name);
        assert_eq!(reply.versions(), latest, "{name}");
        for field in reply.fields() {
            assert_eq!(field.versions(), latest, "{name}.{}", field.wire_name());
        }
    }
}

#[test]
fn a_field_first_declared_in_the_latest_version_is_accepted_there_and_refused_before() {
    let oauth = named("ConnectedAppOauthConfig");
    assert_eq!(oauth.versions(), SUPPORTED_API_VERSIONS);
    let field = oauth.field("isDPopEnabled").expect("declared");
    assert_eq!(field.versions(), VersionRange::only(V68));

    let xml = connected_app();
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
                let declared_in = found[0].declared_in().expect("the type declares it");
                assert_eq!(declared_in.to_string(), "68.0");
            }
            other => panic!("{version}: {other:?}"),
        }
    }
}

#[test]
fn the_message_of_a_refusal_lists_paths_and_no_versions() {
    let error = parse_component_strict("ConnectedApp", V67, &connected_app())
        .expect_err("isDPopEnabled is not declared at 67.0");
    assert_eq!(
        error.to_string(),
        "the document holds elements the type does not declare: \
         ConnectedApp/oauthConfig/isDPopEnabled"
    );
}

#[test]
fn a_field_declared_from_a_middle_version_is_refused_only_before_it() {
    let list = named("ActionableListDefinition");
    let since_67 = VersionRange::new(V67, V68);
    assert_eq!(
        list.field("description").expect("declared").versions(),
        since_67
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
        [before.clone(), never.clone()],
        "in document order"
    );
    assert_eq!(elements(list, V67, &xml), std::slice::from_ref(&never));
    assert_eq!(elements(list, V68, &xml), [never]);
    assert_eq!(
        before.1.map(|versions| versions.to_string()),
        Some("67.0 to 68.0".to_owned())
    );
}

#[test]
fn a_root_type_first_declared_in_the_latest_version_is_refused_before() {
    let app = named("AppFrameworkApp");
    assert_eq!(app.versions(), VersionRange::only(V68));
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
    match parse_component_strict("AppFrameworkApp", V66, &xml) {
        Err(ParseComponentError::Undeclared(found)) => {
            assert_eq!(found[0].path(), "AppFrameworkApp");
            assert_eq!(found[0].declared_in(), Some(VersionRange::only(V68)));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_root_of_another_name_is_declared_in_no_version() {
    let xml = format!(r#"<ApexTrigger xmlns="{NAMESPACE}"/>"#);
    assert_eq!(
        elements(named("ApexClass"), V68, &xml),
        [("ApexTrigger".to_owned(), None)]
    );
}

/// The message of the refusal of `version`, which is outside the supported versions.
fn unsupported(version: ApiVersion) -> String {
    let xml = connected_app();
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

static SHAPE: TypeDescriptor = TypeDescriptor::new(
    "Shape",
    Some("Shape"),
    TypeKind::Enum,
    "tests::widget",
    "widget",
)
.with_versions(SUPPORTED_API_VERSIONS)
.with_declared_values(&["Round", "Square", "Oval"])
.with_declared_value_versions(&[
    SUPPORTED_API_VERSIONS,
    VersionRange::new(V67, V68),
    VersionRange::new(V66, V67),
]);

static SIZE: TypeDescriptor = TypeDescriptor::new(
    "Size",
    Some("Size"),
    TypeKind::Enum,
    "tests::widget",
    "widget",
)
.with_versions(VersionRange::new(V67, V68))
.with_declared_values(&["Small", "Large"]);

static WIDGET_FIELDS: [FieldDescriptor; 3] = [
    FieldDescriptor::new(
        "shapes",
        "shapes",
        Presence::Optional,
        Multiplicity::List,
        FieldTarget::Type(TypeRef::new(&SHAPE)),
    )
    .with_versions(SUPPORTED_API_VERSIONS),
    FieldDescriptor::new(
        "size",
        "size",
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Type(TypeRef::new(&SIZE)),
    )
    .with_versions(SUPPORTED_API_VERSIONS),
    FieldDescriptor::new(
        "label",
        "label",
        Presence::Optional,
        Multiplicity::One,
        FieldTarget::Scalar(busbar_sf_types::descriptor::ScalarKind::String),
    ),
];

static WIDGET: TypeDescriptor = TypeDescriptor::new(
    "Widget",
    Some("Widget"),
    TypeKind::MetadataComponent,
    "tests::widget",
    "widget",
)
.with_versions(SUPPORTED_API_VERSIONS)
.with_fields(&WIDGET_FIELDS);

/// The path, the text and the `declared_in` of each undeclared value of a `Widget` document
/// with `body` at `version`.
fn widget_values(version: ApiVersion, body: &str) -> Vec<(String, String, Option<VersionRange>)> {
    let xml = format!("<Widget>{body}</Widget>");
    undeclared_values(&WIDGET, version, &xml)
        .expect("the document is well-formed and the version supported")
        .iter()
        .map(|value| {
            (
                value.path().to_owned(),
                value.text().to_owned(),
                value.declared_in(),
            )
        })
        .collect()
}

#[test]
fn a_value_is_refused_at_a_version_its_enum_does_not_declare_it_in() {
    let body = "<shapes>Round</shapes><shapes>Square</shapes><shapes>Oval</shapes>\
                <shapes>Star</shapes><shapes></shapes>";
    let shapes = "Widget/shapes".to_owned();
    let square = (
        shapes.clone(),
        "Square".to_owned(),
        Some(VersionRange::new(V67, V68)),
    );
    let oval = (
        shapes.clone(),
        "Oval".to_owned(),
        Some(VersionRange::new(V66, V67)),
    );
    let star = (shapes, "Star".to_owned(), None);
    assert_eq!(widget_values(V66, body), [square, star.clone()]);
    assert_eq!(widget_values(V67, body), std::slice::from_ref(&star));
    assert_eq!(widget_values(V68, body), [oval, star]);
}

#[test]
fn a_value_without_versions_of_its_own_has_those_of_its_enum() {
    assert_eq!(
        SIZE.declared_value_versions().collect::<Vec<_>>(),
        [VersionRange::new(V67, V68); 2]
    );
    let small = (
        "Widget/size".to_owned(),
        "Small".to_owned(),
        Some(VersionRange::new(V67, V68)),
    );
    assert_eq!(widget_values(V66, "<size>Small</size>"), [small]);
    assert_eq!(widget_values(V67, "<size>Small</size>"), []);
}

#[test]
fn a_descriptor_built_without_versions_states_the_latest_alone() {
    let latest = VersionRange::only(SUPPORTED_API_VERSIONS.until());
    let label = WIDGET.field("label").expect("declared");
    assert_eq!(label.versions(), latest);
    let xml = "<Widget><label>A</label></Widget>";
    assert_eq!(elements(&WIDGET, V68, xml), []);
    assert_eq!(
        elements(&WIDGET, V67, xml),
        [("Widget/label".to_owned(), Some(latest))]
    );
    let built = TypeDescriptor::new(
        "Built",
        None,
        TypeKind::NestedValue,
        "tests::widget",
        "widget",
    );
    assert_eq!(built.versions(), latest);
}

#[test]
fn the_debug_output_of_an_undeclared_value_shows_its_versions_and_not_its_text() {
    let values = undeclared_values(&WIDGET, V66, "<Widget><shapes>Square</shapes></Widget>")
        .expect("well-formed");
    let debug = format!("{:?}", values[0]);
    assert!(debug.contains("declared_in"), "{debug}");
    assert!(!debug.contains("Square"), "{debug}");
}

#[test]
#[should_panic(expected = "each declared value has one version range")]
fn value_versions_that_do_not_match_the_declared_values_are_refused() {
    let _ = TypeDescriptor::new("Shape", None, TypeKind::Enum, "tests::widget", "widget")
        .with_declared_values(&["Round", "Square"])
        .with_declared_value_versions(&[SUPPORTED_API_VERSIONS]);
}

#[test]
#[should_panic(expected = "a version range begins at or before the version it ends at")]
fn a_range_that_ends_before_it_begins_is_refused() {
    let _ = VersionRange::new(V68, V67);
}
