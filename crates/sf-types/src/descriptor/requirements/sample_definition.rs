//! [`SampleDefinition`].

use serde::Serialize;

/// The scratch org features and settings that the sample definition of a type names.
///
/// Salesforce's Metadata Coverage Report shows, for a type, a sample scratch org definition: a
/// set of features and a `settings` object with which an org holds the type. This is what
/// that definition names, and it states two limits.
///
/// - The features are sufficient by the report, and are not shown to be minimal: a definition
///   can name a feature that appears beside the type without the type needing it.
/// - Only the keys of the `settings` object are held, never their values. A key says which
///   settings the sample definition sets, not what they are set to.
///
/// The names are as the files hold them: features in upper case, and settings as the keys of
/// the `settings` object. Each list is sorted and has no repeat.
///
/// A [`TypeDescriptor`](crate::descriptor::TypeDescriptor) gives one through
/// [`ScratchOrgRequirement::Sample`](super::ScratchOrgRequirement::Sample).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SampleDefinition {
    features: &'static [&'static str],
    settings: &'static [&'static str],
}

impl SampleDefinition {
    /// The definition that names `features` and `settings`, each sorted.
    pub(crate) const fn new(
        features: &'static [&'static str],
        settings: &'static [&'static str],
    ) -> Self {
        Self { features, settings }
    }

    /// Returns the scratch org features the definition names, sorted.
    ///
    /// The list is empty when the definition names no feature.
    #[must_use]
    pub const fn features(&self) -> &'static [&'static str] {
        self.features
    }

    /// Returns the keys of the `settings` object of the definition, sorted.
    ///
    /// The list is empty when the definition has no setting.
    #[must_use]
    pub const fn settings(&self) -> &'static [&'static str] {
        self.settings
    }
}
