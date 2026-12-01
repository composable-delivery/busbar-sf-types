//! [`Versions`]: the API versions the generated descriptors state for each type, field and
//! enum value.

use super::model::{Field, GenType};
use crate::api_versions::{ApiVersion, ApiVersionHistory, ParseApiVersionError, VersionRange};

/// The API versions of everything the generator describes, from the
/// [`ApiVersionHistory`] of the sources.
///
/// | Sources | Supported versions | A type, field or value |
/// |---|---|---|
/// | with a history | the history's covered versions | what the history's table gives for the type's Salesforce name |
/// | without one | the generated version alone | the generated version alone |
///
/// A type that Salesforce does not name is looked up by no name, so it has the last supported
/// version alone.
#[derive(Debug, Clone)]
pub(super) struct Versions<'s> {
    history: Option<&'s ApiVersionHistory>,
    supported: VersionRange,
}

impl<'s> Versions<'s> {
    /// The versions for types generated for `api_version`, such as `68.0`, with `history`.
    pub fn new(
        history: Option<&'s ApiVersionHistory>,
        api_version: &str,
    ) -> Result<Self, SupportedVersionsError> {
        let generated: ApiVersion =
            api_version
                .parse()
                .map_err(|source| SupportedVersionsError::Generated {
                    text: api_version.to_owned(),
                    source,
                })?;
        let supported = match history {
            Some(history) => history.covered(),
            None => VersionRange::only(generated),
        };
        if supported.until != generated {
            return Err(SupportedVersionsError::Latest {
                history: supported.until,
                generated,
            });
        }
        Ok(Self { history, supported })
    }

    /// The versions the generated crate supports.
    pub fn supported(&self) -> VersionRange {
        self.supported
    }

    /// The versions of the type or enum `t`.
    pub fn of_type(&self, t: &GenType) -> VersionRange {
        self.of(t, |history, name| history.type_versions(name))
    }

    /// The versions of `field`, a field of `owner`.
    pub fn of_field(&self, owner: &GenType, field: &Field) -> VersionRange {
        self.of(owner, |history, name| {
            history.field_versions(name, &field.wire_name)
        })
    }

    /// The versions of the value whose wire text is `value`, a value of the enum `owner`.
    pub fn of_value(&self, owner: &GenType, value: &str) -> VersionRange {
        self.of(owner, |history, name| history.value_versions(name, value))
    }

    fn of(
        &self,
        owner: &GenType,
        lookup: impl FnOnce(&ApiVersionHistory, &str) -> VersionRange,
    ) -> VersionRange {
        match (self.history, &owner.salesforce_name) {
            (Some(history), Some(name)) => lookup(history, name),
            _ => VersionRange::only(self.supported.until),
        }
    }
}

/// Why the API version history does not apply to the generation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SupportedVersionsError {
    /// The API version the types are generated for is not written as a version.
    #[error("the API version the types are generated for, `{text}`, is not a version")]
    Generated {
        /// The text of the version.
        text: String,
        /// Why it is not a version.
        #[source]
        source: ParseApiVersionError,
    },
    /// The last version the history covers is not the version the types are generated for.
    #[error(
        "the API version history ends at {history}, and the types are generated for {generated}"
    )]
    Latest {
        /// The last version the history covers.
        history: ApiVersion,
        /// The version the types are generated for.
        generated: ApiVersion,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api_versions::DescribedVersion;

    fn history(versions: &[u16]) -> ApiVersionHistory {
        let described: Vec<DescribedVersion> = versions
            .iter()
            .map(|major| {
                DescribedVersion::new(ApiVersion::new(*major), "<result/>").expect("a reply")
            })
            .collect();
        ApiVersionHistory::distill("An org", &described).expect("distills")
    }

    #[test]
    fn the_supported_versions_are_those_the_history_covers() {
        let history = history(&[66, 67, 68]);
        let versions = Versions::new(Some(&history), "68.0").expect("the same latest version");
        assert_eq!(versions.supported(), history.covered());
    }

    #[test]
    fn without_a_history_the_generated_version_alone_is_supported() {
        let versions = Versions::new(None, "68.0").expect("a version");
        assert_eq!(
            versions.supported(),
            VersionRange::only(ApiVersion::new(68))
        );
    }

    #[test]
    fn a_history_that_ends_at_another_version_is_refused() {
        let history = history(&[66, 67]);
        assert_eq!(
            Versions::new(Some(&history), "68.0").map(|versions| versions.supported()),
            Err(SupportedVersionsError::Latest {
                history: ApiVersion::new(67),
                generated: ApiVersion::new(68),
            })
        );
    }

    #[test]
    fn a_generated_version_that_is_not_a_version_is_refused() {
        assert!(matches!(
            Versions::new(None, "68"),
            Err(SupportedVersionsError::Generated { text, .. }) if text == "68"
        ));
    }
}
