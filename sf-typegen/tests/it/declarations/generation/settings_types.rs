//! Which component is a settings type, the rule on `TypeKind::Settings`, and the registry type
//! and component name each descriptor states.
//!
//! The rule is checked on a fixture and against the committed evidence of what an org calls
//! settings: the components an org lists under the type `Settings`, which the baseline file
//! holds, and the types the committed `describeMetadata` result lists by a name of their own.

use crate::generated::{
    committed_generation, fixture_source, generate, generate_from, named, sources, Generated,
};
use sf_typegen::declarations::{TypeDescriptor, TypeKind, BASELINE_FILE};
use sf_typegen::registry::describe::MetadataDescribe;
use sf_typegen::registry::MetadataRegistry;
use sf_typegen::type_requirements::BaselineTypes;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const SOURCE: &str = "https://example.org/repository\n0123456789abcdef0123456789abcdef01234567\n";

/// A registry that lists `Settings`, `IndustriesManufacturingSettings` and `Widget`, and has
/// no type named `SecuritySettings` or `Gadget`.
const REGISTRY: &str = r#"{
  "types": {
    "settings": {"id": "settings", "name": "Settings", "directoryName": "settings", "suffix": "settings"},
    "industriesmanufacturingsettings": {
      "id": "industriesmanufacturingsettings", "name": "IndustriesManufacturingSettings",
      "directoryName": "IndustriesManufacturingSettings", "suffix": "settings",
      "strictDirectoryName": true
    },
    "widget": {"id": "widget", "name": "Widget", "directoryName": "widgets", "suffix": "widget"}
  },
  "suffixes": {"settings": "settings", "widget": "widget"},
  "strictDirectoryNames": {"IndustriesManufacturingSettings": "industriesmanufacturingsettings"},
  "childTypes": {}
}"#;

fn with_registry() -> Generated {
    let registry = MetadataRegistry::parse(REGISTRY, SOURCE).unwrap_or_else(|e| panic!("{e}"));
    generate_from(sources([fixture_source("settings_types")]).with_registry(registry.file))
}

/// The kind, registry type name and settings member of the type named `name`.
fn placed<'g>(
    generated: &'g Generated,
    name: &str,
) -> (TypeKind, Option<&'g str>, Option<&'g str>) {
    let descriptor = generated.descriptor(name);
    (
        descriptor.kind,
        descriptor.registry_type_name.as_deref(),
        descriptor.settings_member.as_deref(),
    )
}

#[test]
fn a_settings_named_component_the_registry_does_not_list_is_a_settings_type() {
    let generated = with_registry();
    assert_eq!(
        placed(&generated, "SecuritySettings"),
        (TypeKind::Settings, Some("Settings"), Some("Security"))
    );
    assert!(generated.implements("SecuritySettings", "SettingsType"));
    assert!(generated.implements("SecuritySettings", "MetadataType"));
}

#[test]
fn a_settings_named_component_the_registry_lists_is_a_component_of_that_registry_type() {
    let generated = with_registry();
    let name = "IndustriesManufacturingSettings";
    assert_eq!(
        placed(&generated, name),
        (TypeKind::MetadataComponent, Some(name), None)
    );
    assert!(!generated.implements(name, "SettingsType"));
    assert!(generated.implements(name, "MetadataType"));
}

#[test]
fn a_component_states_the_registry_type_of_its_own_name_or_none() {
    let generated = with_registry();
    assert_eq!(
        placed(&generated, "Widget"),
        (TypeKind::MetadataComponent, Some("Widget"), None)
    );
    assert_eq!(
        placed(&generated, "Gadget"),
        (TypeKind::MetadataComponent, None, None)
    );
    // The component named `Settings` alone has no member name to be the settings of.
    assert_eq!(
        placed(&generated, "Settings"),
        (TypeKind::MetadataComponent, Some("Settings"), None)
    );
}

#[test]
fn a_settings_named_type_that_does_not_reach_metadata_is_a_nested_value() {
    let generated = with_registry();
    assert_eq!(
        placed(&generated, "PasswordSettings"),
        (TypeKind::NestedValue, None, None)
    );
}

#[test]
fn without_a_registry_every_settings_named_component_is_a_settings_type_of_no_registry_type() {
    let generated = generate("settings_types");
    for (name, member) in [
        ("SecuritySettings", "Security"),
        ("IndustriesManufacturingSettings", "IndustriesManufacturing"),
    ] {
        assert_eq!(
            placed(&generated, name),
            (TypeKind::Settings, None, Some(member)),
            "{name}"
        );
    }
    assert_eq!(
        placed(&generated, "Widget"),
        (TypeKind::MetadataComponent, None, None)
    );
}

#[test]
fn the_scratch_org_settings_hold_only_settings_types() {
    let generated = with_registry();
    assert_eq!(
        generated.field_names("ScratchOrgSettings"),
        ["security_settings"]
    );
}

fn committed_text(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} is readable: {e}", path.display()))
}

/// The committed descriptors whose kind is [`TypeKind::Settings`].
fn committed_settings() -> Vec<&'static TypeDescriptor> {
    committed_generation()
        .types
        .iter()
        .filter(|t| t.kind == TypeKind::Settings)
        .collect()
}

#[test]
fn every_component_an_org_lists_under_settings_is_a_committed_settings_type_of_that_member() {
    let baseline = BaselineTypes::from_json(&committed_text(BASELINE_FILE))
        .unwrap_or_else(|e| panic!("the committed baseline is read: {e}"));
    assert!(!baseline.settings.is_empty());
    for type_name in &baseline.settings {
        let descriptor = named(committed_generation(), type_name);
        let member = type_name
            .strip_suffix("Settings")
            .unwrap_or_else(|| panic!("{type_name} of the baseline ends in Settings"));
        assert_eq!(
            (
                descriptor.kind,
                descriptor.registry_type_name.as_deref(),
                descriptor.settings_member.as_deref()
            ),
            (TypeKind::Settings, Some("Settings"), Some(member)),
            "{type_name}"
        );
    }
}

#[test]
fn no_type_an_org_describes_by_its_own_name_is_a_committed_settings_type() {
    let describe = MetadataDescribe::parse(
        &committed_text("sf-typegen/describe/metadata/describe-metadata.xml"),
        committed_text("sf-typegen/describe/metadata/api-version.txt").trim(),
    )
    .unwrap_or_else(|e| panic!("the committed describe is read: {e}"));
    let described: BTreeSet<&str> = describe
        .objects
        .iter()
        .flat_map(|object| std::iter::once(&object.xml_name).chain(object.child_xml_names.iter()))
        .map(String::as_str)
        .collect();
    assert!(described.contains("Settings"));
    assert!(described.contains("LeadConvertSettings"));
    let both: Vec<&str> = committed_settings()
        .into_iter()
        .filter_map(|t| t.salesforce_name.as_deref())
        .filter(|name| described.contains(name))
        .collect();
    assert_eq!(both, [""; 0]);
}

#[test]
fn the_committed_settings_named_components_of_a_registry_type_of_their_own_are_these() {
    let own: Vec<&str> = committed_generation()
        .types
        .iter()
        .filter(|t| t.kind == TypeKind::MetadataComponent)
        .filter_map(|t| t.salesforce_name.as_deref())
        .filter(|name| name.ends_with("Settings"))
        .collect();
    assert_eq!(
        own,
        [
            "AccountForecastSettings",
            "AcctMgrTargetSettings",
            "CareBenefitVerifySettings",
            "EmbeddedServiceMenuSettings",
            "ExtlClntAppCanvasSettings",
            "ExtlClntAppGlobalOauthSettings",
            "ExtlClntAppMobileSettings",
            "ExtlClntAppNotificationSettings",
            "ExtlClntAppOauthSecuritySettings",
            "ExtlClntAppOauthSettings",
            "ExtlClntAppPushSettings",
            "IframeWhiteListUrlSettings",
            "IndustriesManufacturingSettings",
            "LeadConvertSettings",
            "SalesAgreementSettings",
        ]
    );
    for name in own {
        let descriptor = named(committed_generation(), name);
        assert_eq!(descriptor.registry_type_name.as_deref(), Some(name));
        assert_eq!(descriptor.settings_member, None, "{name}");
    }
}

#[test]
fn a_committed_settings_type_states_the_settings_registry_type_and_its_member() {
    let settings = committed_settings();
    assert_eq!(settings.len(), 305);
    for descriptor in settings {
        let name = descriptor
            .salesforce_name
            .as_deref()
            .expect("a declared type");
        assert_eq!(
            descriptor.registry_type_name.as_deref(),
            Some("Settings"),
            "{name}"
        );
        let member = descriptor.settings_member.as_deref().expect("a member");
        assert_eq!(format!("{member}Settings"), name);
    }
}
