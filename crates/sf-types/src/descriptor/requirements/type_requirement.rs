//! The scratch org requirement a [`TypeDescriptor`] states, found in the generated table.

use super::ScratchOrgRequirement;
use crate::descriptor::TypeDescriptor;
use crate::requirement_table;

/// The scratch org requirement of a type. Only the `scratch-org-requirements` feature has this
/// method.
///
/// A requirement applies to a Metadata API component only. A component is found by its
/// Salesforce name in one table that the generator writes from two files: the sample scratch
/// org definitions of Salesforce's Metadata Coverage Report, and the types an org with no added
/// feature supports. The table lists only what is
/// [`Baseline`](ScratchOrgRequirement::Baseline) or
/// [`Sample`](ScratchOrgRequirement::Sample).
///
/// | Descriptor | Found |
/// |---|---|
/// | of a generated component or settings type | the entry under its Salesforce name, or [`NotStated`](ScratchOrgRequirement::NotStated) when the table has none |
/// | of a generated folder type, such as `ReportFolder` | the entry of the type whose components it holds, as the registry of the generator's sources states it, unless the files state the folder type's own name |
/// | built with [`new`](Self::new) as a component or settings type under the Salesforce name of a generated one | that same entry |
/// | of any other kind, such as a nested value type, an enum, an abstract base, a [`TypeKind::ToolingRecord`](crate::descriptor::TypeKind::ToolingRecord) or a [`TypeKind::Index`](crate::descriptor::TypeKind::Index), or with no Salesforce name | [`NotAComponent`](ScratchOrgRequirement::NotAComponent) |
impl TypeDescriptor {
    /// Returns what the scratch org requirement table states for the type.
    ///
    /// A type that is not a component or settings type, or that has no Salesforce name, is
    /// [`NotAComponent`](ScratchOrgRequirement::NotAComponent). For a component, the baseline
    /// takes precedence: a component the baseline lists is
    /// [`Baseline`](ScratchOrgRequirement::Baseline), whatever sample definition the report
    /// shows for it. A sample definition is a set of features and settings with which the
    /// report shows the component; it is sufficient by the report, and it is not shown to be
    /// minimal. A component with no entry is [`NotStated`](ScratchOrgRequirement::NotStated),
    /// which does not say that it needs nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::descriptor::{ScratchOrgRequirement, TypeDescriptor, TypeKind};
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
    /// static EXTRACTOR: TypeDescriptor = TypeDescriptor::new(
    ///     "AIFeatureExtractor",
    ///     Some("AIFeatureExtractor"),
    ///     TypeKind::NestedValue,
    ///     "example",
    ///     "example",
    /// );
    ///
    /// assert_eq!(
    ///     APEX_CLASS.scratch_org_requirement(),
    ///     ScratchOrgRequirement::Baseline
    /// );
    /// assert_eq!(
    ///     EXTRACTOR.scratch_org_requirement(),
    ///     ScratchOrgRequirement::NotAComponent
    /// );
    /// match FORECAST_SETTINGS.scratch_org_requirement() {
    ///     ScratchOrgRequirement::Sample(sample) => {
    ///         assert_eq!(sample.features(), ["EMBEDDEDAIFORMFG"]);
    ///         assert_eq!(sample.settings(), ["industriesManufacturingSettings"]);
    ///     }
    ///     other => panic!("a sample definition was expected, got {other:?}"),
    /// }
    /// ```
    #[must_use]
    pub fn scratch_org_requirement(&self) -> ScratchOrgRequirement {
        let name = match self.salesforce_name() {
            Some(name) if self.kind().is_metadata_component() => name,
            _ => return ScratchOrgRequirement::NotAComponent,
        };
        if requirement_table::BASELINE.binary_search(&name).is_ok() {
            return ScratchOrgRequirement::Baseline;
        }
        match requirement_table::SAMPLES.binary_search_by_key(&name, |(sampled, _)| sampled) {
            Ok(found) => ScratchOrgRequirement::Sample(requirement_table::SAMPLES[found].1),
            Err(_) => ScratchOrgRequirement::NotStated,
        }
    }
}
