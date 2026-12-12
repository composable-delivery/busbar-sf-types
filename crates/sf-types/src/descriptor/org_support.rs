//! What an org's `describeMetadata` result and list of settings components say about which
//! types it supports.
//!
//! [`OrgSupport`] holds the names that two results of one org list: the result of
//! `describeMetadata`, and the result of `listMetadata` for the type `Settings`. It judges a
//! [`TypeDescriptor`] as a [`Support`], and names the types of a set that the org does not
//! declare. It needs the Cargo feature `metadata_api`, which holds the two result types, and
//! the Cargo feature `registry`, which names the type each folder type holds.

use crate::descriptor::{TypeDescriptor, TypeKind};
use crate::metadata::metadata_api::{DescribeMetadataResult, FileProperties};
use crate::registry::{self, RegisteredType};
use serde::Serialize;
use std::collections::BTreeSet;

/// The names of the types that the results of one org list.
///
/// [`new`](Self::new) reads two results, and [`of`](Self::of) judges a type by its Salesforce
/// name:
///
/// | Of a type | Declared when |
/// |---|---|
/// | a [`MetadataComponent`](TypeKind::MetadataComponent) that is not a folder type | its Salesforce name is the `xml_name` of a described object or one of its `child_xml_names` |
/// | a folder type of the [registry](crate::registry) | the Salesforce name of the type whose components it holds is such a name |
/// | a [`Settings`](TypeKind::Settings) type | the list of settings components has a component whose `full_name` is the type's [`settings_member`](TypeDescriptor::settings_member) |
///
/// A folder type, such as `ReportFolder`, is a type for which the registry gives a
/// [`folder_content_type`](RegisteredType::folder_content_type). A describe lists the type
/// that is stored in folders, such as `Report`, and not the folder type, although the folders
/// deploy with the type they hold. So a folder type is judged by the type whose components it
/// holds, whether or not the describe lists a type of the folder type's own name. A descriptor
/// whose registry type has no folder content type, or whose type is not in the registry, is
/// judged by its own name.
///
/// An org deploys each settings type as a member of the registry type `Settings`, so a
/// settings type is judged by the list of settings components alone, whether or not the
/// described objects list `Settings`. When that list is empty, every settings type is
/// [`NotDeclared`](Support::NotDeclared). A settings type with no
/// [`settings_member`](TypeDescriptor::settings_member) is not listed by any component, so it
/// is also [`NotDeclared`](Support::NotDeclared).
///
/// The judgement reads the type level only. A field that a type declares and the org lacks is
/// not checked here, and [`Declared`](Support::Declared) does not say that a deploy succeeds:
/// dependencies, limits and permissions are not read.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{OrgSupport, Support, TypeDescriptor, TypeKind};
/// use busbar_sf_types::metadata::metadata_api::{DescribeMetadataObject, DescribeMetadataResult};
///
/// static APEX_CLASS: TypeDescriptor = TypeDescriptor::new(
///     "ApexClass",
///     Some("ApexClass"),
///     TypeKind::MetadataComponent,
///     "example",
///     "example",
/// );
/// static FLOW: TypeDescriptor = TypeDescriptor::new(
///     "Flow",
///     Some("Flow"),
///     TypeKind::MetadataComponent,
///     "example",
///     "example",
/// );
/// static EXTRACTOR: TypeDescriptor = TypeDescriptor::new(
///     "AIFeatureExtractor",
///     Some("AIFeatureExtractor"),
///     TypeKind::NestedValue,
///     "example",
///     "example",
/// );
///
/// let describe = DescribeMetadataResult {
///     metadata_objects: vec![DescribeMetadataObject {
///         xml_name: "ApexClass".into(),
///         ..DescribeMetadataObject::default()
///     }],
///     ..DescribeMetadataResult::default()
/// };
/// let org = OrgSupport::new(&describe, &[]);
///
/// assert_eq!(org.of(&APEX_CLASS), Support::Declared);
/// assert_eq!(org.of(&FLOW), Support::NotDeclared);
/// assert_eq!(org.of(&EXTRACTOR), Support::NotAComponent);
/// assert_eq!(org.not_declared([&APEX_CLASS, &FLOW, &EXTRACTOR]), ["Flow"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrgSupport {
    component_names: BTreeSet<String>,
    settings_members: BTreeSet<String>,
}

impl OrgSupport {
    /// Reads the names that the results of one org list.
    ///
    /// `describe` is the result of `describeMetadata`: each described object contributes its
    /// `xml_name` and its `child_xml_names`. `settings` is the result of `listMetadata` for the
    /// type `Settings`: each component contributes its `full_name` as a settings member. No
    /// other field of either result is read.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{OrgSupport, Support, TypeDescriptor, TypeKind};
    /// use busbar_sf_types::metadata::metadata_api::{DescribeMetadataObject, DescribeMetadataResult};
    ///
    /// static CUSTOM_FIELD: TypeDescriptor = TypeDescriptor::new(
    ///     "CustomField",
    ///     Some("CustomField"),
    ///     TypeKind::MetadataComponent,
    ///     "example",
    ///     "example",
    /// );
    ///
    /// // A child type is listed under the object that holds it.
    /// let describe = DescribeMetadataResult {
    ///     metadata_objects: vec![DescribeMetadataObject {
    ///         xml_name: "CustomObject".into(),
    ///         child_xml_names: vec!["CustomField".into()],
    ///         ..DescribeMetadataObject::default()
    ///     }],
    ///     ..DescribeMetadataResult::default()
    /// };
    /// assert_eq!(
    ///     OrgSupport::new(&describe, &[]).of(&CUSTOM_FIELD),
    ///     Support::Declared
    /// );
    /// assert_eq!(
    ///     OrgSupport::new(&DescribeMetadataResult::default(), &[]).of(&CUSTOM_FIELD),
    ///     Support::NotDeclared
    /// );
    /// ```
    #[must_use]
    pub fn new(describe: &DescribeMetadataResult, settings: &[FileProperties]) -> Self {
        let component_names = describe
            .metadata_objects
            .iter()
            .flat_map(|object| {
                std::iter::once(&object.xml_name).chain(object.child_xml_names.iter())
            })
            .cloned()
            .collect();
        let settings_members = settings
            .iter()
            .map(|component| component.full_name.clone())
            .collect();
        Self {
            component_names,
            settings_members,
        }
    }

    /// Returns what the results say about `descriptor`.
    ///
    /// A type that is not a component or settings type, or that has no Salesforce name, is
    /// [`NotAComponent`](Support::NotAComponent), even when a listed name equals its own. A
    /// folder type is judged by the type whose components it holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{OrgSupport, Support, TypeDescriptor, TypeKind};
    /// use busbar_sf_types::metadata::metadata_api::{DescribeMetadataObject, DescribeMetadataResult};
    ///
    /// static UNNAMED: TypeDescriptor =
    ///     TypeDescriptor::new("Unnamed", None, TypeKind::MetadataComponent, "example", "example");
    /// static REPORT_FOLDER: TypeDescriptor = TypeDescriptor::new(
    ///     "ReportFolder",
    ///     Some("ReportFolder"),
    ///     TypeKind::MetadataComponent,
    ///     "example",
    ///     "example",
    /// )
    /// .with_registry_type_name("ReportFolder");
    ///
    /// let org = OrgSupport::new(&DescribeMetadataResult::default(), &[]);
    /// assert_eq!(org.of(&UNNAMED), Support::NotAComponent);
    /// assert_eq!(org.of(&REPORT_FOLDER), Support::NotDeclared);
    ///
    /// // The describe lists `Report`, the type stored in folders, and not `ReportFolder`.
    /// let describe = DescribeMetadataResult {
    ///     metadata_objects: vec![DescribeMetadataObject {
    ///         xml_name: "Report".into(),
    ///         ..DescribeMetadataObject::default()
    ///     }],
    ///     ..DescribeMetadataResult::default()
    /// };
    /// assert_eq!(
    ///     OrgSupport::new(&describe, &[]).of(&REPORT_FOLDER),
    ///     Support::Declared
    /// );
    /// ```
    #[must_use]
    pub fn of(&self, descriptor: &TypeDescriptor) -> Support {
        let Some(name) = descriptor.salesforce_name() else {
            return Support::NotAComponent;
        };
        let listed = match descriptor.kind() {
            TypeKind::MetadataComponent => {
                let judged = registry::type_of(descriptor)
                    .and_then(RegisteredType::folder_content)
                    .map_or(name, RegisteredType::name);
                self.component_names.contains(judged)
            }
            TypeKind::Settings => descriptor
                .settings_member()
                .is_some_and(|member| self.settings_members.contains(member)),
            _ => return Support::NotAComponent,
        };
        if listed {
            Support::Declared
        } else {
            Support::NotDeclared
        }
    }

    /// Returns the Salesforce names of the types of `types` that are
    /// [`NotDeclared`](Support::NotDeclared), sorted, with no repeat.
    ///
    /// A type that is [`NotAComponent`](Support::NotAComponent) is left out.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{OrgSupport, TypeDescriptor, TypeKind};
    /// use busbar_sf_types::metadata::metadata_api::DescribeMetadataResult;
    ///
    /// static FLOW: TypeDescriptor =
    ///     TypeDescriptor::new("Flow", Some("Flow"), TypeKind::MetadataComponent, "example", "example");
    ///
    /// let org = OrgSupport::new(&DescribeMetadataResult::default(), &[]);
    /// assert_eq!(org.not_declared([&FLOW, &FLOW]), ["Flow"]);
    /// assert!(org.not_declared([]).is_empty());
    /// ```
    #[must_use]
    pub fn not_declared(
        &self,
        types: impl IntoIterator<Item = &'static TypeDescriptor>,
    ) -> Vec<&'static str> {
        let names: BTreeSet<&'static str> = types
            .into_iter()
            .filter(|descriptor| self.of(descriptor) == Support::NotDeclared)
            .filter_map(TypeDescriptor::salesforce_name)
            .collect();
        names.into_iter().collect()
    }
}

/// What an org's `describeMetadata` result or list of settings components says about one type.
///
/// [`OrgSupport::of`] returns it. The describe result and the list of settings components speak
/// only about components, so a type that is not one has no judgement, which is different from
/// "not declared".
///
/// | Variant | The type |
/// |---|---|
/// | [`Declared`](Self::Declared) | is a component or settings type that the describe result or the list of settings components lists |
/// | [`NotDeclared`](Self::NotDeclared) | is a component or settings type that the describe result or the list of settings components does not list |
/// | [`NotAComponent`](Self::NotAComponent) | is not a component or settings type, or has no Salesforce name, so the describe result and the list of settings components do not speak about it |
///
/// A folder type is [`Declared`](Self::Declared) exactly when the type whose components it
/// holds is listed; see [`OrgSupport`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum Support {
    /// The describe result or the list of settings components lists the component.
    ///
    /// For a folder type, the type whose components it holds is listed. This does not say that
    /// a deploy of the component succeeds: its dependencies, the org's limits and the
    /// permissions of the user are not read.
    Declared,
    /// The describe result or the list of settings components does not list the component.
    ///
    /// For a folder type, the type whose components it holds is not listed.
    NotDeclared,
    /// The type is not deployed on its own, so the describe result and the list of settings
    /// components do not speak about it: a nested value type, an enum, an abstract base, a
    /// Tooling record, an index, or a type with no Salesforce name.
    ///
    /// With the `scratch-org-requirements` feature, this is the meaning of
    /// `ScratchOrgRequirement::NotAComponent`.
    NotAComponent,
}
