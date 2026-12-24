//! [`ApiVersionEvidence`]: what the retrieves of an org show declared at an API version.

use super::{ApiVersion, ApiVersionHistory, VersionRange};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The types and fields that a retrieve at some API version holds although the describe
/// replies of an [`ApiVersionHistory`] show them absent there.
///
/// It is the file `sf-typegen/schema/api-version-evidence.toml`, maintained by hand. Each
/// `[[declared]]` entry names a `type`, a `version` and, for a field of the type, a `field`.
/// [`ApiVersionHistory::with_evidence`] applies it to the history the declarations generator
/// reads.
///
/// # Examples
///
/// ```
/// use sf_typegen::api_versions::ApiVersionEvidence;
///
/// let evidence = ApiVersionEvidence::from_toml(
///     "[[declared]]\ntype = \"PrivacySettings\"\nversion = \"66.0\"\n",
/// )?;
/// assert_eq!(evidence.declared[0].type_name, "PrivacySettings");
/// # Ok::<(), sf_typegen::api_versions::EvidenceError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiVersionEvidence {
    /// The entries, in file order.
    #[serde(default)]
    pub declared: Vec<DeclaredAt>,
}

/// One type, or field of a type, that a retrieve at [`version`](Self::version) holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredAt {
    /// The Salesforce name of the type.
    #[serde(rename = "type")]
    pub type_name: String,
    /// The wire name of the field, when the entry is of a field.
    #[serde(default)]
    pub field: Option<String>,
    /// The API version of the retrieve.
    pub version: ApiVersion,
}

impl DeclaredAt {
    /// `Type`, or `Type: field`.
    fn name(&self) -> String {
        match &self.field {
            Some(field) => format!("{}: {field}", self.type_name),
            None => self.type_name.clone(),
        }
    }
}

impl ApiVersionEvidence {
    /// Reads the TOML of the evidence file.
    ///
    /// # Errors
    ///
    /// Returns [`EvidenceError::Toml`] for text that is not TOML, lacks a key or has a key
    /// that is not a field of the file.
    pub fn from_toml(text: &str) -> Result<Self, EvidenceError> {
        Ok(toml_edit::de::from_str(text)?)
    }
}

impl ApiVersionHistory {
    /// The history with the range of each entry of `evidence` widened to include the entry's
    /// version, and so every version between. A range that becomes all the covered versions
    /// is no entry of the history.
    ///
    /// # Errors
    ///
    /// Returns [`EvidenceError::NotCovered`] for an entry whose version the history does not
    /// cover, and [`EvidenceError::NotNeeded`] for one that the history, as it was before
    /// any entry, does not show absent at that version, so that a stale entry is removed.
    pub fn with_evidence(mut self, evidence: &ApiVersionEvidence) -> Result<Self, EvidenceError> {
        let covered = self.covered();
        let described = self.clone();
        for entry in &evidence.declared {
            let version = entry.version;
            if !covered.contains(version) {
                return Err(EvidenceError::NotCovered {
                    name: entry.name(),
                    version,
                });
            }
            let was = match &entry.field {
                Some(field) => described.field_versions(&entry.type_name, field),
                None => described.type_versions(&entry.type_name),
            };
            if was.is_none_or(|range| range.contains(version)) {
                return Err(EvidenceError::NotNeeded {
                    name: entry.name(),
                    version,
                });
            }
            match &entry.field {
                Some(field) => {
                    if let Some(fields) = self.fields.get_mut(&entry.type_name) {
                        widen(fields, field, version, covered);
                        if fields.is_empty() {
                            self.fields.remove(&entry.type_name);
                        }
                    }
                }
                None => widen(&mut self.types, &entry.type_name, version, covered),
            }
        }
        Ok(self)
    }
}

/// Widens the range of `name` to include `version`, and removes it when it is then `covered`.
fn widen(
    ranges: &mut BTreeMap<String, VersionRange>,
    name: &str,
    version: ApiVersion,
    covered: VersionRange,
) {
    let Some(range) = ranges.get_mut(name) else {
        return;
    };
    range.since = range.since.min(version);
    range.until = range.until.max(version);
    if *range == covered {
        ranges.remove(name);
    }
}

/// Why the evidence was not read or not applied.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EvidenceError {
    /// The text is not the TOML of the evidence file.
    #[error("the API version evidence is not valid: {0}")]
    Toml(#[from] toml_edit::de::Error),
    /// An entry's version is not one the history covers.
    #[error("{name}: the history does not cover API version {version}")]
    NotCovered {
        /// The `Type`, or `Type: field`.
        name: String,
        /// The version of the entry.
        version: ApiVersion,
    },
    /// The history does not show the entry's item absent at its version.
    #[error("{name} is not shown absent at API version {version}; remove the entry")]
    NotNeeded {
        /// The `Type`, or `Type: field`.
        name: String,
        /// The version of the entry.
        version: ApiVersion,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    const V66: ApiVersion = ApiVersion::new(66);
    const V67: ApiVersion = ApiVersion::new(67);
    const V68: ApiVersion = ApiVersion::new(68);

    /// `Late` and its field `Widget: size` from 68 only.
    fn history() -> ApiVersionHistory {
        let only = VersionRange::only(V68);
        ApiVersionHistory {
            format: ApiVersionHistory::FORMAT,
            source: "An org".to_owned(),
            versions: vec![V66, V67, V68],
            types: BTreeMap::from([("Late".to_owned(), only)]),
            fields: BTreeMap::from([(
                "Widget".to_owned(),
                BTreeMap::from([("size".to_owned(), only)]),
            )]),
            enum_values: BTreeMap::new(),
        }
    }

    fn evidence(entries: &[(&str, Option<&str>, ApiVersion)]) -> ApiVersionEvidence {
        ApiVersionEvidence {
            declared: entries
                .iter()
                .map(|&(type_name, field, version)| DeclaredAt {
                    type_name: type_name.to_owned(),
                    field: field.map(str::to_owned),
                    version,
                })
                .collect(),
        }
    }

    #[test]
    fn a_retrieve_at_a_version_widens_the_range_to_include_it() {
        let widened = history()
            .with_evidence(&evidence(&[
                ("Late", None, V67),
                ("Widget", Some("size"), V67),
            ]))
            .expect("applies");
        let range = VersionRange {
            since: V67,
            until: V68,
        };
        assert_eq!(widened.type_versions("Late"), Some(range));
        assert_eq!(widened.field_versions("Widget", "size"), Some(range));
    }

    #[test]
    fn a_range_that_becomes_every_covered_version_is_removed() {
        let widened = history()
            .with_evidence(&evidence(&[
                ("Late", None, V66),
                ("Late", None, V67),
                ("Widget", Some("size"), V66),
            ]))
            .expect("applies");
        assert!(widened.types.is_empty() && widened.fields.is_empty());
        let json = widened.to_json().expect("serializes");
        ApiVersionHistory::from_json(&json).expect("is still a history");
    }

    #[test]
    fn an_entry_that_changes_nothing_or_is_not_covered_is_refused() {
        for entry in [
            ("Late", None, V68),
            ("Widget", None, V66),
            ("Widget", Some("label"), V66),
        ] {
            assert!(
                matches!(
                    history().with_evidence(&evidence(&[entry])),
                    Err(EvidenceError::NotNeeded { .. })
                ),
                "{entry:?}"
            );
        }
        assert!(matches!(
            history().with_evidence(&evidence(&[("Late", None, ApiVersion::new(65))])),
            Err(EvidenceError::NotCovered { .. })
        ));
        assert!(matches!(
            ApiVersionEvidence::from_toml("[[declared]]\ntype = \"Late\"\nwhy = \"x\"\n"),
            Err(EvidenceError::Toml(_))
        ));
    }
}
