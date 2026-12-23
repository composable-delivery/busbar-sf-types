//! The registry type and the component name that each generated type states, against the
//! registry, the documents the types write and the `.settings` files of the fixtures, with
//! every feature enabled.

use busbar_sf_types::descriptor::{catalog, Described, TypeDescriptor, TypeKind};
use busbar_sf_types::document::Document;
use busbar_sf_types::dyn_component::{
    parse_component, read_component, DynComponent, ParseComponentError,
};
use busbar_sf_types::metadata::fleetmanagement::IndustriesManufacturingSettings;
use busbar_sf_types::metadata::objects::CustomFieldTranslation;
use busbar_sf_types::registry::{self, RegisteredType};
use busbar_sf_types::settings::org_settings::{LeadConvertSettings, SecuritySettings};
use busbar_sf_types::traits::{MetadataType, SettingsType};
use std::fs;
use std::path::{Path, PathBuf};

mod fixture_files;

const NAMESPACE: &str = "http://soap.sforce.com/2006/04/metadata";

/// The number of generated settings types, recorded for the committed generated types.
const SETTINGS_TYPES: usize = 306;

/// The generated types whose kind is [`TypeKind::Settings`].
fn settings_types() -> impl Iterator<Item = &'static TypeDescriptor> {
    catalog()
        .types()
        .iter()
        .copied()
        .filter(|descriptor| descriptor.kind() == TypeKind::Settings)
}

/// The Salesforce name of `descriptor`, which a declared type has.
fn name_of(descriptor: &TypeDescriptor) -> &'static str {
    descriptor
        .salesforce_name()
        .unwrap_or_else(|| panic!("{} has a Salesforce name", descriptor.rust_name()))
}

/// The one settings type whose component is named `member`.
fn settings_type_of(member: &str) -> &'static TypeDescriptor {
    let found: Vec<&'static TypeDescriptor> = settings_types()
        .filter(|descriptor| descriptor.settings_member() == Some(member))
        .collect();
    match found.as_slice() {
        [one] => one,
        other => panic!("{} settings types have the member {member}", other.len()),
    }
}

/// The registry type whose entry describes the document of `descriptor`.
fn registered(descriptor: &TypeDescriptor) -> &'static RegisteredType {
    registry::type_of(descriptor)
        .unwrap_or_else(|| panic!("{} has a registry type", descriptor.rust_name()))
}

/// Every file below `directory` whose name ends in `.settings` or `.settings-meta.xml`.
fn settings_files(directory: &Path, found: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{} is listed: {error}", directory.display()));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            settings_files(&path, found);
        } else if member_of(&path).is_some() {
            found.push(path);
        }
    }
}

/// The component name in the name of a settings file: `Security` of `Security.settings` and
/// of `Security.settings-meta.xml`.
fn member_of(path: &Path) -> Option<&str> {
    let name = path.file_name()?.to_str()?;
    name.strip_suffix(".settings-meta.xml")
        .or_else(|| name.strip_suffix(".settings"))
}

#[test]
fn security_settings_is_deployed_as_the_member_security_of_the_registry_type_settings() {
    let descriptor = SecuritySettings::DESCRIPTOR;
    assert_eq!(descriptor.kind(), TypeKind::Settings);
    assert_eq!(descriptor.registry_type_name(), Some("Settings"));
    assert_eq!(descriptor.settings_member(), Some("Security"));
    assert_eq!(SecuritySettings::MEMBER_NAME, "Security");
    assert_eq!(SecuritySettings::XML_ROOT_ELEMENT, "SecuritySettings");
    let entry = registered(descriptor);
    assert_eq!(
        (entry.name(), entry.directory_name(), entry.suffix()),
        ("Settings", "settings", Some("settings"))
    );
}

#[test]
fn the_member_of_every_settings_type_followed_by_settings_is_its_root_element() {
    let mut count = 0;
    let mut read = 0;
    for descriptor in settings_types() {
        count += 1;
        let name = name_of(descriptor);
        let member = descriptor
            .settings_member()
            .unwrap_or_else(|| panic!("{name} has a member"));
        let root = format!("{member}Settings");
        assert_eq!(root, name);
        // The refusal of a `Document` with another root element names the root the type reads,
        // and a text with another root element is refused for that element.
        let mismatch = format!("the root element is not named {root}");
        let other = format!(r#"<Other xmlns="{NAMESPACE}"/>"#);
        let document = Document::parse(&other).expect("well-formed");
        assert_eq!(
            refusal(read_component(name, &document)).last(),
            Some(&mismatch),
            "{name}"
        );
        assert_eq!(
            refusal(parse_component(name, &other)),
            ["the document holds elements or attributes the type does not declare: Other"],
            "{name}"
        );
        // A document with that root is read, or refused for its content: an empty document
        // lacks the required elements of some types. One that is read is written with the
        // same root.
        match parse_component(name, &format!(r#"<{root} xmlns="{NAMESPACE}"/>"#)) {
            Ok(component) => {
                assert!(std::ptr::eq(component.descriptor(), descriptor), "{name}");
                let written = component
                    .erased_to_metadata_xml()
                    .unwrap_or_else(|error| panic!("{name} is written: {error}"));
                assert!(
                    written.contains(&format!("\n<{root} xmlns=\"{NAMESPACE}\"")),
                    "{name} is written as {written}"
                );
                read += 1;
            }
            refused => assert_ne!(refusal(refused).last(), Some(&mismatch), "{name}"),
        }
        let entry = registered(descriptor);
        assert_eq!(entry.name(), "Settings", "{name}");
    }
    assert_eq!(count, SETTINGS_TYPES);
    assert!(
        read > SETTINGS_TYPES / 2,
        "{read} types read an empty document"
    );
}

/// The messages of the error of `result` and of each of its sources, outermost first.
fn refusal(result: Result<Box<dyn DynComponent>, ParseComponentError>) -> Vec<String> {
    let error = match result {
        Ok(component) => panic!("read as {}", component.descriptor().rust_name()),
        Err(error) => error,
    };
    let mut messages = Vec::new();
    let mut next: Option<&dyn std::error::Error> = Some(&error);
    while let Some(error) = next {
        messages.push(error.to_string());
        next = error.source();
    }
    messages
}

#[test]
fn only_a_settings_type_has_a_member_and_no_two_have_the_same() {
    let mut members: Vec<&str> = Vec::new();
    for descriptor in catalog().types() {
        match (descriptor.kind(), descriptor.settings_member()) {
            (TypeKind::Settings, Some(member)) => members.push(member),
            (TypeKind::Settings, None) => panic!("{} has no member", descriptor.rust_name()),
            (_, Some(member)) => panic!("{} has the member {member}", descriptor.rust_name()),
            (_, None) => {}
        }
    }
    let count = members.len();
    members.sort_unstable();
    members.dedup();
    assert_eq!(members.len(), count);
}

#[test]
fn every_settings_file_of_the_fixtures_is_read_by_the_type_its_name_gives() {
    let mut files = Vec::new();
    settings_files(&fixture_files::fixture_path("retrieved"), &mut files);
    files.sort();
    let mut members: Vec<&str> = Vec::new();
    let mut refused: Vec<String> = Vec::new();
    for path in &files {
        let member = member_of(path).expect("a settings file");
        members.push(member);
        let descriptor = settings_type_of(member);
        let entry = registered(descriptor);
        let directory = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str());
        assert_eq!(
            directory,
            Some(entry.directory_name()),
            "{}",
            path.display()
        );
        assert_eq!(entry.suffix(), Some("settings"));
        let xml = fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("{} is read: {error}", path.display()));
        match parse_component(name_of(descriptor), &xml) {
            Ok(component) => assert!(
                std::ptr::eq(component.descriptor(), descriptor),
                "{}",
                path.display()
            ),
            Err(error) => refused.push(format!("{member}: {error}")),
        }
    }
    members.sort_unstable();
    members.dedup();
    assert_eq!(members.len(), SETTINGS_MEMBERS, "{members:?}");
    refused.sort_unstable();
    refused.dedup();
    assert_eq!(refused, [""; 0]);
}

/// The number of settings members the retrieves hold a file of.
const SETTINGS_MEMBERS: usize = 259;

/// The registry lists a type named `IndustriesManufacturingSettings` with a directory of its
/// own. An org returns the component as `settings/IndustriesManufacturing.settings`, so the
/// type is a settings type, and the registry type of its name still gives its descriptor.
#[test]
fn a_registry_listed_type_an_org_returns_under_settings_is_a_settings_type() {
    let manufacturing = IndustriesManufacturingSettings::DESCRIPTOR;
    assert_eq!(manufacturing.kind(), TypeKind::Settings);
    assert_eq!(
        manufacturing.settings_member(),
        Some("IndustriesManufacturing")
    );
    assert_eq!(
        IndustriesManufacturingSettings::MEMBER_NAME,
        "IndustriesManufacturing"
    );
    let entry = registered(manufacturing);
    assert_eq!(
        (entry.name(), entry.directory_name(), entry.suffix()),
        ("Settings", "settings", Some("settings"))
    );
    let own = registry::type_named("IndustriesManufacturingSettings")
        .expect("the registry lists the type by its name");
    assert!(own
        .descriptor()
        .is_some_and(|found| std::ptr::eq(found, manufacturing)));
}

#[test]
fn a_type_named_settings_that_the_registry_lists_is_deployed_under_its_own_registry_type() {
    let lead_convert = LeadConvertSettings::DESCRIPTOR;
    assert_eq!(lead_convert.kind(), TypeKind::MetadataComponent);
    assert_eq!(lead_convert.settings_member(), None);
    let entry = registered(lead_convert);
    assert_eq!(
        (entry.name(), entry.directory_name(), entry.suffix()),
        (
            "LeadConvertSettings",
            "LeadConvertSettings",
            Some("LeadConvertSetting")
        )
    );
}

#[test]
fn the_one_settings_type_with_the_name_of_a_registry_type_is_industries_manufacturing() {
    let listed: Vec<&str> = settings_types()
        .map(name_of)
        .filter(|name| registry::type_named(name).is_some())
        .collect();
    assert_eq!(listed, ["IndustriesManufacturingSettings"]);
}

#[test]
fn every_stated_registry_type_is_in_the_registry_and_names_the_type_or_settings() {
    let mut stated = 0;
    for descriptor in catalog().types() {
        let Some(name) = descriptor.registry_type_name() else {
            assert!(registry::type_of(descriptor).is_none());
            continue;
        };
        stated += 1;
        let entry = registered(descriptor);
        assert_eq!(entry.name(), name);
        match descriptor.kind() {
            TypeKind::Settings => assert_eq!(name, "Settings"),
            TypeKind::MetadataComponent => {
                assert_eq!(Some(name), descriptor.salesforce_name());
                assert!(
                    entry
                        .descriptor()
                        .is_some_and(|found| std::ptr::eq(found, *descriptor)),
                    "{name}"
                );
            }
            // A type that reads the document of a child type.
            _ => assert!(registry::parent_of(entry).is_some(), "{name}"),
        }
    }
    assert!(stated > SETTINGS_TYPES);
}

#[test]
fn the_registry_type_of_a_child_document_type_is_the_child_type_and_a_manifest_names_its_parent() {
    let descriptor = CustomFieldTranslation::DESCRIPTOR;
    assert_eq!(descriptor.kind(), TypeKind::NestedValue);
    let entry = registered(descriptor);
    assert_eq!(entry.name(), "CustomFieldTranslation");
    assert_eq!(
        (entry.directory_name(), entry.suffix()),
        ("fields", Some("fieldTranslation"))
    );
    assert!(!entry.is_addressable());
    assert!(entry.unaddressable_without_parent());
    assert_eq!(
        registry::parent_of(entry).map(RegisteredType::name),
        Some("CustomObjectTranslation")
    );
}

#[test]
fn a_component_the_registry_does_not_list_and_a_nested_value_have_no_registry_type() {
    let unlisted: Vec<&str> = catalog()
        .types()
        .iter()
        .filter(|descriptor| descriptor.kind() == TypeKind::MetadataComponent)
        .filter(|descriptor| descriptor.registry_type_name().is_none())
        .map(|descriptor| name_of(descriptor))
        .collect();
    for name in &unlisted {
        assert!(registry::type_named(name).is_none(), "{name}");
    }
    assert!(!unlisted.is_empty());
}
