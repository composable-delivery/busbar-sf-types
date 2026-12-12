//! [`RequirementTable`]: the scratch org requirements the generated `requirement_table.rs`
//! lists for the generated types.

use super::model::GenType;
use super::TypeKind;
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
    /// The table for the generated `types`, from the files `requirements` and `baseline`.
    pub fn of(
        requirements: Option<&TypeRequirements>,
        baseline: Option<&BaselineTypes>,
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
        let is_generated = |name: &&String| generated.contains(name.as_str());
        let baselined: BTreeSet<&String> =
            baseline.types.iter().chain(&baseline.settings).collect();
        let samples = requirements
            .types
            .iter()
            .filter(|(name, _)| is_generated(name) && !baselined.contains(name))
            .map(|(name, requirement)| {
                let sample = Sample {
                    features: requirement.features.clone(),
                    settings: requirement.settings.clone(),
                };
                (name.clone(), sample)
            })
            .collect();
        let named = baselined.iter().copied().chain(requirements.types.keys());
        let unlisted: BTreeSet<&String> = named.filter(|name| !is_generated(name)).collect();
        let baseline_listed = baselined.iter().copied().filter(is_generated);
        Self {
            requirement_sources: requirements.sources.clone(),
            baseline_sources: baseline.sources.clone(),
            baseline: baseline_listed.cloned().collect(),
            samples,
            unlisted: unlisted.into_iter().cloned().collect(),
        }
    }
}
