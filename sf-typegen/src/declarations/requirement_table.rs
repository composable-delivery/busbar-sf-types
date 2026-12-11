//! [`RequirementTable`]: the scratch org requirements the generated `requirement_table.rs`
//! lists for the generated types.

use super::model::GenType;
use super::TypeKind;
use crate::registry::raw::{RegistryFile, RegistryType};
use crate::type_requirements::{BaselineTypes, Source, TypeRequirements};
use std::collections::{BTreeMap, BTreeSet};

/// Whether a type of `kind` is a Metadata API component, one the requirement table can state a
/// requirement for: a [`MetadataComponent`](TypeKind::MetadataComponent) or a
/// [`Settings`](TypeKind::Settings) type.
const fn is_listed_component(kind: TypeKind) -> bool {
    matches!(kind, TypeKind::MetadataComponent | TypeKind::Settings)
}

/// The features and settings the sample definition of one type names, each in ascending order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sample {
    /// The scratch org features of the definition.
    pub features: BTreeSet<String>,
    /// The keys of the `settings` object of the definition.
    pub settings: BTreeSet<String>,
}

/// What the generated `requirement_table.rs` lists, by Salesforce name of a generated
/// component or settings type. A name that only a nested value type, an enum, an abstract base,
/// a Tooling record or an index has is listed nowhere.
///
/// | The type | Listed |
/// |---|---|
/// | the baseline file lists it, as a type or as a settings type | in `baseline`, whatever the requirements file holds for it |
/// | the requirements file has a sample definition for it | in `samples`, with that definition's features and settings |
/// | neither | nowhere: a type in `undefined` of the requirements file is nowhere either |
///
/// A generated folder type, one that the registry gives a `folderContentType`, is looked up in
/// the files under the name of the type whose components it holds, unless a file states the
/// folder type's own name, in the baseline or among the `types` of the requirements file. A
/// folder type deploys with the type it holds, but no file names it: the coverage report lists
/// it in `undefined`, and an org's `describeMetadata` does not list it. Without a registry in
/// the sources, every type is looked up under its own name.
///
/// Without a requirements file or without a baseline file, nothing is listed: the baseline's
/// precedence over a sample definition cannot be applied, so no type is said to need a feature.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RequirementTable {
    /// The pages of the coverage report the samples come from, in the file's order.
    pub requirement_sources: Vec<Source>,
    /// The orgs the baseline was read from, in the file's order.
    pub baseline_sources: Vec<Source>,
    /// The types an org with no added feature supports.
    pub baseline: BTreeSet<String>,
    /// The sample definitions of the types not in `baseline`.
    pub samples: BTreeMap<String, Sample>,
    /// The names that the baseline or the `types` of the requirements file lists, that are
    /// the Salesforce name of no generated component or settings type, and so are not in the
    /// table, in ascending order.
    pub unlisted: Vec<String>,
}

impl RequirementTable {
    /// The table for the generated `types`, from the files `requirements` and `baseline`, and
    /// from the `registry` that names the type each folder type holds.
    pub fn of(
        requirements: Option<&TypeRequirements>,
        baseline: Option<&BaselineTypes>,
        registry: Option<&RegistryFile>,
        types: &[GenType],
    ) -> Self {
        let (Some(requirements), Some(baseline)) = (requirements, baseline) else {
            return Self::default();
        };
        let generated: BTreeSet<&str> = types
            .iter()
            .filter(|t| is_listed_component(t.kind))
            .filter_map(|t| t.salesforce_name.as_deref())
            .collect();
        let baselined: BTreeSet<&str> = baseline
            .types
            .iter()
            .chain(&baseline.settings)
            .map(String::as_str)
            .collect();
        let held = registry.map(folder_contents).unwrap_or_default();
        let is_stated =
            |name: &str| baselined.contains(name) || requirements.types.contains_key(name);
        // The name a generated type is looked up under in the two files.
        let mut baseline_listed = BTreeSet::new();
        let mut samples = BTreeMap::new();
        for &name in &generated {
            let source = match held.get(name) {
                Some(content) if !is_stated(name) => content.as_str(),
                _ => name,
            };
            if baselined.contains(source) {
                baseline_listed.insert(name.to_owned());
            } else if let Some(requirement) = requirements.types.get(source) {
                let sample = Sample {
                    features: requirement.features.clone(),
                    settings: requirement.settings.clone(),
                };
                samples.insert(name.to_owned(), sample);
            }
        }
        let named = baselined
            .iter()
            .copied()
            .chain(requirements.types.keys().map(String::as_str));
        let unlisted: BTreeSet<&str> = named.filter(|name| !generated.contains(name)).collect();
        Self {
            requirement_sources: requirements.sources.clone(),
            baseline_sources: baseline.sources.clone(),
            baseline: baseline_listed,
            samples,
            unlisted: unlisted.into_iter().map(str::to_owned).collect(),
        }
    }
}

/// The name of the type each folder type of `registry` holds, by the folder type's name.
///
/// A folder type is a registry type with a `folderContentType`. One whose id names no type of
/// the registry is left out.
fn folder_contents(registry: &RegistryFile) -> BTreeMap<String, String> {
    fn collect<'file>(
        types: &'file BTreeMap<String, RegistryType>,
        all: &mut Vec<&'file RegistryType>,
    ) {
        for registered in types.values() {
            all.push(registered);
            if let Some(children) = &registered.children {
                collect(&children.types, all);
            }
        }
    }
    let mut all = Vec::new();
    collect(&registry.types, &mut all);
    let names: BTreeMap<&str, &str> = all
        .iter()
        .map(|registered| (registered.id.as_str(), registered.name.as_str()))
        .collect();
    all.iter()
        .filter_map(|folder| {
            let content = names.get(folder.folder_content_type.as_deref()?)?;
            Some((folder.name.clone(), (*content).to_owned()))
        })
        .collect()
}
