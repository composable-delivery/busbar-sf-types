//! The list of components, and the components and files built from it.
//!
//! The private function `fixtures` is the one list. Each entry is a member name and the typed value the component
//! is built from; the files, the manifest and the round-trip test all derive from it, so a
//! component is added by one new entry.

use crate::component_file::{Component, ComponentFile};
use crate::error::Error;
use crate::fixture::{Declaration, Fixture};
use crate::{apex, connected_app, custom_metadata, manifest, objects, reports, workflow};

/// Returns every component, in a fixed order: objects, records, workflow, Apex, reports and
/// the connected app.
fn fixtures() -> Result<Vec<Box<dyn Fixture>>, Error> {
    Ok(vec![
        Box::new(Declaration::document(
            objects::RECORD_OBJECT_MEMBER,
            objects::built_record_object(),
        )),
        Box::new(Declaration::document(
            objects::VALUE_TYPE_MEMBER,
            objects::built_value_type(),
        )),
        Box::new(Declaration::document(
            custom_metadata::FILLED_MEMBER,
            custom_metadata::built_filled_record(),
        )),
        Box::new(Declaration::document(
            custom_metadata::EMPTY_MEMBER,
            custom_metadata::built_empty_record(),
        )),
        Box::new(Declaration::document(
            workflow::WORKFLOW_MEMBER,
            workflow::built_workflow(),
        )),
        Box::new(Declaration::document(
            apex::SUITE_MEMBER,
            apex::built_suite(),
        )),
        Box::new(Declaration::with_content(
            apex::TRIGGER_MEMBER,
            apex::built_trigger()?,
            apex::built_trigger_body(),
        )),
        Box::new(Declaration::folder(
            reports::FOLDER_MEMBER,
            reports::built_report_folder(),
        )),
        Box::new(Declaration::document(
            reports::SUMMARY_MEMBER,
            reports::built_summary_report(),
        )),
        Box::new(Declaration::document(
            reports::JOINED_MEMBER,
            reports::built_joined_report(),
        )),
        Box::new(Declaration::document(
            connected_app::APP_MEMBER,
            connected_app::built_connected_app(),
        )),
    ])
}

/// Returns the components in a fixed order: objects, records, workflow, Apex, reports and the
/// connected app.
///
/// # Errors
///
/// Returns [`Error::Unregistered`], [`Error::NoSuffix`], [`Error::NoFolderContent`],
/// [`Error::Xml`] or [`Error::PathOutsideDirectory`] for a component that is not placed or not
/// written, and [`Error::ApiVersion`] when the API version is not a decimal.
pub fn components() -> Result<Vec<Component>, Error> {
    fixtures()?
        .iter()
        .map(|fixture| fixture.component())
        .collect()
}

/// Returns every file of the directory: `package.xml` first, then the files of each component
/// in the order of [`components`].
///
/// # Errors
///
/// As [`components`], and [`Error::ManifestXml`] when the manifest does not serialize.
pub fn component_files() -> Result<Vec<ComponentFile>, Error> {
    let components = components()?;
    let mut files = vec![manifest::manifest_file(&components)?];
    files.extend(components.into_iter().flat_map(Component::into_files));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fmt::Debug;

    use busbar_sf_types::packaging::packages::Package;
    use busbar_sf_types::traits::XmlSerializable;
    use busbar_sf_types::API_VERSION;

    use super::*;

    #[test]
    fn built_documents_read_back_as_written() {
        let fixtures = fixtures().expect("the fixtures build");
        let failures: Vec<String> = fixtures
            .iter()
            .filter_map(|fixture| fixture.round_trip().err())
            .collect();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Asserts that the document written from `built` reads back as `built`.
    fn assert_round_trip<T: XmlSerializable + PartialEq + Debug>(built: &T) {
        let xml = built.to_metadata_xml().expect("the value serializes");
        let read = T::from_metadata_xml(&xml).expect("the document reads back");
        assert_eq!(&read, built, "document:\n{xml}");
    }

    #[test]
    fn manifest_reads_back_as_written() {
        let components = components().expect("the components build");
        assert_round_trip(&manifest::built_manifest(&components));
    }

    #[test]
    fn manifest_names_every_component_once() {
        let components = components().expect("the components build");
        let files = component_files().expect("the files build");
        let manifest_file = files.first().expect("the manifest is the first file");
        assert_eq!(manifest_file.path().to_str(), Some("package.xml"));
        let xml = std::str::from_utf8(manifest_file.contents()).expect("the manifest is UTF-8");
        let package = Package::from_metadata_xml(xml).expect("the manifest reads back");
        assert_eq!(package.version, API_VERSION);

        let listed: Vec<(String, String)> = package
            .types
            .iter()
            .flat_map(|group| {
                group
                    .members
                    .iter()
                    .map(|member| (group.name.clone(), member.clone()))
            })
            .collect();
        let distinct: BTreeSet<&(String, String)> = listed.iter().collect();
        assert_eq!(distinct.len(), listed.len(), "a member is listed twice");

        let built: BTreeSet<(String, String)> = components
            .iter()
            .map(|component| {
                (
                    component.manifest_type().to_owned(),
                    component.member().to_owned(),
                )
            })
            .collect();
        assert_eq!(built, listed.into_iter().collect::<BTreeSet<_>>());
        assert_eq!(built.len(), components.len(), "a component is built twice");
    }

    #[test]
    fn manifest_types_and_members_are_sorted() {
        let components = components().expect("the components build");
        let package = manifest::built_manifest(&components);
        let names: Vec<&str> = package
            .types
            .iter()
            .map(|group| group.name.as_str())
            .collect();
        assert!(names.is_sorted(), "types: {names:?}");
        for group in &package.types {
            assert!(group.members.is_sorted(), "members of {}", group.name);
        }
    }

    #[test]
    fn the_files_written_are_exactly_these_paths() {
        let files = component_files().expect("the files build");
        let mut paths: Vec<String> = files
            .iter()
            .map(|file| file.path().to_string_lossy().into_owned())
            .collect();
        paths.sort();
        let expected = [
            "connectedApps/Built_App.connectedApp",
            "customMetadata/Built_Value.Empty.md",
            "customMetadata/Built_Value.Filled.md",
            "objects/Built_Record__c.object",
            "objects/Built_Value__mdt.object",
            "package.xml",
            "reports/Built_Reports-meta.xml",
            "reports/Built_Reports/Built_Joined.report",
            "reports/Built_Reports/Built_Summary.report",
            "testSuites/Built_Suite.testSuite",
            "triggers/Built_Record_Inactive.trigger",
            "triggers/Built_Record_Inactive.trigger-meta.xml",
            "workflows/Built_Record__c.workflow",
        ];
        assert_eq!(paths, expected);
    }
}
