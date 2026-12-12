//! [`ScratchOrgRequirement`].

use super::SampleDefinition;
use serde::Serialize;

/// What the scratch org requirement table states for one type.
///
/// [`TypeDescriptor::scratch_org_requirement`](crate::descriptor::TypeDescriptor::scratch_org_requirement)
/// returns it. A requirement applies to a Metadata API component only. The table is written
/// from two files, and the baseline takes precedence over a sample definition: a component the
/// baseline lists is [`Baseline`](Self::Baseline) whatever sample definition the report shows
/// for it.
///
/// | Variant | The type |
/// |---|---|
/// | [`NotAComponent`](Self::NotAComponent) | is not a component or settings type, so no requirement applies to it |
/// | [`Baseline`](Self::Baseline) | is a component that an org with no added feature supports |
/// | [`Sample`](Self::Sample) | is a component not in the baseline, and the report's sample definition for it names features and settings |
/// | [`NotStated`](Self::NotStated) | is a component or settings type that neither file states anything for |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum ScratchOrgRequirement {
    /// The type is not deployed on its own, so no requirement applies to it: a nested value
    /// type, an enum, an abstract base, a Tooling record, an index, or a type with no
    /// Salesforce name.
    NotAComponent,
    /// The baseline lists the component: an org with no added feature supports it.
    Baseline,
    /// The baseline does not list the component, and the sample definition of the Metadata
    /// Coverage Report for it names these features and settings.
    Sample(SampleDefinition),
    /// The component or settings type is in neither file, or the report states no sample
    /// definition for it.
    ///
    /// This is not a statement that it needs nothing.
    NotStated,
}
