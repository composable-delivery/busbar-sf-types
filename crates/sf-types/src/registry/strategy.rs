//! [`Adapter`], [`Transformer`], [`Decomposition`], [`Recomposition`] and [`Transport`]: the
//! strategy names of a registered type.

/// How the files of a component are found, the `adapter` of a type's `strategies`.
///
/// A type without `strategies` has [`Adapter::Default`]. The enum names the strategy; it does
/// not implement it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Adapter {
    /// The registry's `default`, and the adapter of a type that names none.
    #[default]
    Default,
    /// The registry's `mixedContent`.
    MixedContent,
    /// The registry's `matchingContentFile`.
    MatchingContentFile,
    /// The registry's `decomposed`.
    Decomposed,
    /// The registry's `digitalExperience`.
    DigitalExperience,
    /// The registry's `bundle`.
    Bundle,
    /// The registry's `partiallyDecomposed`.
    PartiallyDecomposed,
    /// The registry's `uiBundles`.
    UiBundles,
    /// The registry's `computeApp`.
    ComputeApp,
    /// The registry's `d360`.
    D360,
    /// The registry's `enrichment`.
    Enrichment,
}

/// How a component is converted between the source and the metadata formats, the `transformer`
/// of a type's `strategies`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Transformer {
    /// The registry's `standard`.
    Standard,
    /// The registry's `decomposed`.
    Decomposed,
    /// The registry's `staticResource`.
    StaticResource,
    /// The registry's `nonDecomposed`.
    NonDecomposed,
    /// The registry's `decomposedLabels`.
    DecomposedLabels,
    /// The registry's `decomposedPermissionSet`.
    DecomposedPermissionSet,
    /// The registry's `decomposeExternalServiceRegistration`.
    DecomposeExternalServiceRegistration,
    /// The registry's `uiBundle`.
    UiBundle,
    /// The registry's `profile`.
    Profile,
    /// The registry's `computeApp`.
    ComputeApp,
    /// The registry's `d360`.
    D360,
    /// The registry's `enrichment`.
    Enrichment,
}

/// Where the elements of child types are written when a component is decomposed, the
/// `decomposition` of a type's `strategies`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Decomposition {
    /// In the folder of the parent.
    TopLevel,
    /// In a folder for each child type.
    FolderPerType,
}

/// How a decomposed component is put back together, the `recomposition` of a type's
/// `strategies`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Recomposition {
    /// The parent starts as an empty object when the child types are added to it.
    StartEmpty,
}

/// How a component is deployed and retrieved when not through the Metadata API, the
/// `transport` of a type's `strategies`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Transport {
    /// The registry's `computeApp`.
    ComputeApp,
}
