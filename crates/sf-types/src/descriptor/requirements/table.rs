//! The macro that defines the statics of the generated `requirement_table` module.

/// Defines the statics of the generated `requirement_table` module: `REQUIREMENT_SOURCES` and
/// `BASELINE_SOURCES`, the sources of the two files; `BASELINE`, the names of the types an org
/// with no added feature supports; and `SAMPLES`, each other type with its sample definition.
/// `BASELINE` and `SAMPLES` are sorted by name, as the lookup by binary search needs.
macro_rules! requirement_statics {
    (
        requirement_sources {
            $($requirement_version:literal $requirement_label:literal,)*
        }
        baseline_sources {
            $($baseline_version:literal $baseline_label:literal,)*
        }
        baseline { $($baselined:literal,)* }
        samples {
            $($name:literal [$($feature:literal),*] [$($setting:literal),*],)*
        }
    ) => {
        use $crate::descriptor::{RequirementSource, SampleDefinition};
        pub(crate) static REQUIREMENT_SOURCES: &[RequirementSource] = &[$(
            RequirementSource::new($requirement_version, $requirement_label)
        ),*];
        pub(crate) static BASELINE_SOURCES: &[RequirementSource] = &[$(
            RequirementSource::new($baseline_version, $baseline_label)
        ),*];
        pub(crate) static BASELINE: &[&str] = &[$($baselined),*];
        pub(crate) static SAMPLES: &[(&str, SampleDefinition)] = &[$(
            ($name, SampleDefinition::new(&[$($feature),*], &[$($setting),*]))
        ),*];
    };
}
pub(crate) use requirement_statics;
