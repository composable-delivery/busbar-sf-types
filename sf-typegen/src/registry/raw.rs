//! The shape of `metadataRegistry.json`, one struct per object of the file.
//!
//! Every struct refuses a field it does not name, so a field a later registry adds is an error
//! rather than data the generator silently drops. The field set is that of `MetadataRegistry`
//! and `MetadataType` in the `types.ts` of the same source-deploy-retrieve commit.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The whole file: the types and the three indexes over them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RegistryFile {
    /// The top-level types, by id.
    pub types: BTreeMap<String, RegistryType>,
    /// File suffix to the id of the type it belongs to.
    pub suffixes: BTreeMap<String, String>,
    /// Directory name to the id of the type that requires that directory.
    pub strict_directory_names: BTreeMap<String, String>,
    /// Child type id to the id of its parent type.
    pub child_types: BTreeMap<String, String>,
}

/// A [`RegistryFile`] offered beside the registry, with the name it is known by.
///
/// The name is the file name of the preset in messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryPreset {
    name: String,
    file: RegistryFile,
}

impl RegistryPreset {
    /// A preset called `name` holding `file`.
    #[must_use]
    pub fn new(name: impl Into<String>, file: RegistryFile) -> Self {
        Self {
            name: name.into(),
            file,
        }
    }

    /// The name of the preset.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The registry file of the preset.
    #[must_use]
    pub fn file(&self) -> &RegistryFile {
        &self.file
    }
}

/// One type, top-level or child: `MetadataType` of `types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RegistryType {
    /// The type's identifier, usually its name in lower case.
    pub id: String,
    /// The Metadata API name.
    pub name: String,
    /// The directory the components are stored in.
    pub directory_name: String,
    /// Whether components are stored in folders (deprecated by `folder_type`). Absent is false.
    #[serde(default)]
    pub in_folder: bool,
    /// The file suffix, absent for a type made of files with varying extensions.
    pub suffix: Option<String>,
    /// An override of the default `-meta.xml` suffix of the companion file.
    pub meta_file_suffix: Option<String>,
    /// Whether components must reside in a folder named after the directory. Absent is false.
    #[serde(default)]
    pub strict_directory_name: bool,
    /// The character between a component name and its version number.
    pub version_separator: Option<String>,
    /// Whether the full name parsed from the path is ignored. Absent is false.
    #[serde(default)]
    pub ignore_parsed_full_name: bool,
    /// For a folder type, the id of the type it contains.
    pub folder_content_type: Option<String>,
    /// For a type kept in folders, the id of the folder type.
    pub folder_type: Option<String>,
    /// Whether the parent's name is left out of the full name. Absent is false.
    #[serde(default)]
    pub ignore_parent_name: bool,
    /// The XML element name of the type in its parent's file.
    pub xml_element_name: Option<String>,
    /// An older, mistaken suffix by which existing source files of the type are still
    /// recognised. A new file is never given it: the type is written with `suffix`, except
    /// that a tool that merges into an existing source file keeps that file's name, legacy
    /// suffix included. The committed file has a key for it in the `suffixes` index, or in `children.suffixes` for a child
    /// type, beside the key for `suffix`.
    pub legacy_suffix: Option<String>,
    /// The XML element that identifies a component when parsing.
    pub unique_id_element: Option<String>,
    /// Whether the Metadata API addresses the type. Absent is true: the library tests
    /// `isAddressable !== false`.
    #[serde(default = "yes")]
    pub is_addressable: bool,
    /// Whether the component needs its parent present. Absent is false.
    #[serde(default)]
    pub unaddressable_without_parent: bool,
    /// Whether a manifest may use both the wildcard and names. Absent is false.
    #[serde(default)]
    pub supports_wildcard_and_name: bool,
    /// Whether the component can be partially deleted. Absent is false.
    #[serde(default)]
    pub supports_partial_delete: bool,
    /// Whether a manifest leaves the component out, though its files are sent. Absent is false.
    #[serde(default)]
    pub exclude_from_manifest: bool,
    /// For an enrichment type, the type whose components it is attached to.
    pub enrichment: Option<Enrichment>,
    /// The id of the type returned whenever this type is requested.
    pub alias_for: Option<String>,
    /// The child types.
    pub children: Option<Children>,
    /// How components are resolved and converted.
    pub strategies: Option<Strategies>,
}

fn yes() -> bool {
    true
}

/// The `enrichment` of a type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Enrichment {
    /// The name of the type the enrichment is attached to.
    pub target_type: String,
    /// The directory of that type.
    pub target_directory: String,
    /// The last segment of the enrichment's directory.
    pub directory: String,
}

/// The `children` of a type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Children {
    /// The child types, by id.
    pub types: BTreeMap<String, RegistryType>,
    /// File suffix to the id of the child type.
    pub suffixes: BTreeMap<String, String>,
    /// Directory name to a child type id. Read so the file is accepted; the generated table
    /// does not use it, because the registry's own `directories` index names `sharingRules`,
    /// the parent, for four child types.
    #[serde(default)]
    pub directories: BTreeMap<String, String>,
}

/// The `strategies` of a type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strategies {
    /// How the files of a component are found.
    pub adapter: Adapter,
    /// How a component is converted between formats.
    pub transformer: Option<Transformer>,
    /// Where the elements of child types are written.
    pub decomposition: Option<Decomposition>,
    /// How a decomposed component is put back together.
    pub recomposition: Option<Recomposition>,
    /// How a component is deployed and retrieved, when not through the Metadata API.
    pub transport: Option<Transport>,
}

/// The values of `strategies.adapter`. The variant names are the library's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Adapter {
    /// `default`
    Default,
    /// `mixedContent`
    MixedContent,
    /// `matchingContentFile`
    MatchingContentFile,
    /// `decomposed`
    Decomposed,
    /// `digitalExperience`
    DigitalExperience,
    /// `bundle`
    Bundle,
    /// `partiallyDecomposed`
    PartiallyDecomposed,
    /// `uiBundles`
    UiBundles,
    /// `computeApp`
    ComputeApp,
    /// `d360`
    D360,
    /// `enrichment`
    Enrichment,
}

/// The values of `strategies.transformer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Transformer {
    /// `standard`
    Standard,
    /// `decomposed`
    Decomposed,
    /// `staticResource`
    StaticResource,
    /// `nonDecomposed`
    NonDecomposed,
    /// `decomposedLabels`
    DecomposedLabels,
    /// `decomposedPermissionSet`
    DecomposedPermissionSet,
    /// `decomposeExternalServiceRegistration`
    DecomposeExternalServiceRegistration,
    /// `uiBundle`
    UiBundle,
    /// `profile`
    Profile,
    /// `computeApp`
    ComputeApp,
    /// `d360`
    D360,
    /// `enrichment`
    Enrichment,
}

/// The values of `strategies.decomposition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Decomposition {
    /// `topLevel`
    TopLevel,
    /// `folderPerType`
    FolderPerType,
}

/// The values of `strategies.recomposition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Recomposition {
    /// `startEmpty`
    StartEmpty,
}

/// The values of `strategies.transport`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Transport {
    /// `computeApp`
    ComputeApp,
}
