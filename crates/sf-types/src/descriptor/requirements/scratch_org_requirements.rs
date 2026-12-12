//! [`ScratchOrgRequirements`].

use super::ScratchOrgRequirement;
use crate::descriptor::TypeDescriptor;
use serde::Serialize;
use std::collections::BTreeSet;

/// The scratch org features and settings that the sample definitions of a set of types name,
/// united.
///
/// [`of`](Self::of) reads the [`ScratchOrgRequirement`] of each type:
///
/// | Of a type | Adds |
/// |---|---|
/// | [`NotAComponent`](ScratchOrgRequirement::NotAComponent) | nothing: no requirement applies to it |
/// | [`Baseline`](ScratchOrgRequirement::Baseline) | nothing: an org with no added feature supports it |
/// | [`Sample`](ScratchOrgRequirement::Sample) | the features and the settings of the sample definition |
/// | [`NotStated`](ScratchOrgRequirement::NotStated) | its Salesforce name to [`not_stated`](Self::not_stated) |
///
/// The union is not a scratch org definition. Each type's sample definition is a set of
/// features with which Salesforce's report shows the type, sufficient by that report and not
/// shown to be minimal, so the union is sufficient by the report for the types whose
/// definitions it unites and is not shown to be the fewest features. Only the keys of the
/// settings are held, not their values, and two definitions may need one setting set
/// differently. A type in [`not_stated`](Self::not_stated) has no definition to unite, which
/// is not a statement that it needs nothing.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::descriptor::{ScratchOrgRequirements, TypeDescriptor, TypeKind};
///
/// // Built under the Salesforce names of generated types, so the table has their entries.
/// static APEX_CLASS: TypeDescriptor = TypeDescriptor::new(
///     "ApexClass",
///     Some("ApexClass"),
///     TypeKind::MetadataComponent,
///     "example",
///     "example",
/// );
/// static FORECAST_SETTINGS: TypeDescriptor = TypeDescriptor::new(
///     "AccountForecastSettings",
///     Some("AccountForecastSettings"),
///     TypeKind::Settings,
///     "example",
///     "example",
/// );
/// static AGENT_DEFINITION: TypeDescriptor = TypeDescriptor::new(
///     "AiAgentDefinition",
///     Some("AiAgentDefinition"),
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
/// let needs = ScratchOrgRequirements::of([
///     &APEX_CLASS,
///     &FORECAST_SETTINGS,
///     &AGENT_DEFINITION,
///     &EXTRACTOR,
/// ]);
/// assert_eq!(needs.features(), ["EMBEDDEDAIFORMFG"]);
/// assert_eq!(needs.settings(), ["industriesManufacturingSettings"]);
/// assert_eq!(needs.not_stated(), ["AiAgentDefinition"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ScratchOrgRequirements {
    features: Vec<&'static str>,
    settings: Vec<&'static str>,
    not_stated: Vec<&'static str>,
}

impl ScratchOrgRequirements {
    /// Returns the union of the requirements of `types`.
    ///
    /// Each list is sorted and has no repeat, however often a type or a name occurs. A type
    /// that is [`NotAComponent`](ScratchOrgRequirement::NotAComponent) adds nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::ScratchOrgRequirements;
    ///
    /// let none = ScratchOrgRequirements::of([]);
    /// assert!(none.features().is_empty());
    /// assert!(none.settings().is_empty());
    /// assert!(none.not_stated().is_empty());
    /// ```
    #[must_use]
    pub fn of(types: impl IntoIterator<Item = &'static TypeDescriptor>) -> Self {
        let mut features = BTreeSet::new();
        let mut settings = BTreeSet::new();
        let mut not_stated = BTreeSet::new();
        for descriptor in types {
            match descriptor.scratch_org_requirement() {
                ScratchOrgRequirement::NotAComponent | ScratchOrgRequirement::Baseline => {}
                ScratchOrgRequirement::Sample(sample) => {
                    features.extend(sample.features());
                    settings.extend(sample.settings());
                }
                ScratchOrgRequirement::NotStated => {
                    not_stated.extend(descriptor.salesforce_name());
                }
            }
        }
        Self {
            features: features.into_iter().collect(),
            settings: settings.into_iter().collect(),
            not_stated: not_stated.into_iter().collect(),
        }
    }

    /// Returns the scratch org features that the sample definitions name, sorted, with no
    /// repeat.
    #[must_use]
    pub fn features(&self) -> &[&'static str] {
        &self.features
    }

    /// Returns the keys of the `settings` objects of the sample definitions, sorted, with no
    /// repeat.
    #[must_use]
    pub fn settings(&self) -> &[&'static str] {
        &self.settings
    }

    /// Returns the Salesforce names of the types whose requirement is
    /// [`NotStated`](ScratchOrgRequirement::NotStated), sorted, with no repeat.
    #[must_use]
    pub fn not_stated(&self) -> &[&'static str] {
        &self.not_stated
    }
}
