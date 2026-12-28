//! The generated `settings_table.rs`: every generated settings type with its module and the
//! Cargo feature that compiles the module.
//!
//! The generated crate lists the settings types whatever Cargo features are enabled, and
//! derives the name of a type's one component from the type's name: the name without
//! `Settings`. [`SettingsTable::of`] checks that for every settings type, and that the Rust
//! type has the Salesforce name and the module has one feature, so the generation fails when
//! one stops holding.

use super::features::Features;
use super::model::Model;
use super::TypeKind;
use std::collections::{BTreeMap, BTreeSet};

/// The file of the settings table, which the generated `lib.rs` declares as the private
/// module `settings_table` and the hand-written `descriptor` module reads.
pub(super) const SETTINGS_TABLE: &str = "settings_table.rs";

/// What the names of the settings types end in.
const SUFFIX: &str = "Settings";

/// Why the settings types of a generation cannot be listed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SettingsListingError {
    /// A settings type has no Salesforce name to be listed under.
    #[error("the settings type `{rust_name}` has no Salesforce name")]
    NoSalesforceName {
        /// The Rust name of the type.
        rust_name: String,
    },
    /// The Rust name of a settings type is not its Salesforce name.
    #[error("the settings type `{name}` is generated as `{rust_name}`, not under its own name")]
    RustName {
        /// The Salesforce name of the type.
        name: String,
        /// The Rust name of the type.
        rust_name: String,
    },
    /// The name of the one component of a settings type is not the type's name without
    /// `Settings`.
    #[error(
        "the one component of the settings type `{name}` is {member:?}, not the name without `Settings`"
    )]
    Member {
        /// The Salesforce name of the type.
        name: String,
        /// The name of the component, when the type has one.
        member: Option<String>,
    },
    /// Two settings types have one Salesforce name.
    #[error("two settings types are named `{name}`, in `{first}` and in `{second}`")]
    SharedName {
        /// The Salesforce name.
        name: String,
        /// The module of one of the types.
        first: String,
        /// The module of the other.
        second: String,
    },
    /// The types of the module of a settings type are not all compiled by one Cargo feature.
    #[error(
        "the module `{module}` of the settings type `{name}` is compiled by more than one feature: {}",
        .features.join(", ")
    )]
    ModuleFeatures {
        /// The Salesforce name of the type.
        name: String,
        /// The module.
        module: String,
        /// The features of the module's types, in ascending order.
        features: Vec<String>,
    },
}

/// One generated type as the listing is checked against it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Candidate<'m> {
    rust_name: &'m str,
    salesforce_name: Option<&'m str>,
    /// The name of the type's one component, as the model derives it.
    member: Option<&'m str>,
    module: &'m str,
}

/// Where a settings type is generated: the path of its module, and the one Cargo feature that
/// compiles the module.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Placement {
    module: String,
    feature: String,
}

/// Every generated settings type, by Salesforce name, with where it is generated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SettingsTable {
    placements: BTreeMap<String, Placement>,
}

impl SettingsTable {
    /// The settings types of `model`, whose module features are those of `features`.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsListingError`] for a settings type that cannot be listed: one with no
    /// Salesforce name, with another Rust name, of which the generated crate would derive a
    /// wrong component name, or whose module no one Cargo feature compiles.
    pub(super) fn of(model: &Model, features: &Features) -> Result<Self, SettingsListingError> {
        let mut module_features: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for t in &model.types {
            module_features
                .entry(t.module.as_str())
                .or_default()
                .insert(features.of_category(&t.feature));
        }
        let candidates = model
            .types
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == TypeKind::Settings)
            .map(|(id, t)| Candidate {
                rust_name: &t.rust_name,
                salesforce_name: t.salesforce_name.as_deref(),
                member: model.settings_member(id),
                module: &t.module,
            });
        Self::checked(candidates, &module_features)
    }

    /// The listing of `candidates`, each checked; `module_features` holds the Cargo features
    /// of the types of each module.
    fn checked<'m>(
        candidates: impl Iterator<Item = Candidate<'m>>,
        module_features: &BTreeMap<&str, BTreeSet<&str>>,
    ) -> Result<Self, SettingsListingError> {
        let mut placements: BTreeMap<String, Placement> = BTreeMap::new();
        for candidate in candidates {
            let name = candidate.salesforce_name.ok_or_else(|| {
                SettingsListingError::NoSalesforceName {
                    rust_name: candidate.rust_name.to_owned(),
                }
            })?;
            if candidate.rust_name != name {
                return Err(SettingsListingError::RustName {
                    name: name.to_owned(),
                    rust_name: candidate.rust_name.to_owned(),
                });
            }
            let derived = name
                .strip_suffix(SUFFIX)
                .filter(|member| !member.is_empty());
            if derived.is_none() || candidate.member != derived {
                return Err(SettingsListingError::Member {
                    name: name.to_owned(),
                    member: candidate.member.map(str::to_owned),
                });
            }
            let compiled_by = module_features.get(candidate.module);
            let mut features = compiled_by.into_iter().flatten();
            let (Some(feature), None) = (features.next(), features.next()) else {
                return Err(SettingsListingError::ModuleFeatures {
                    name: name.to_owned(),
                    module: candidate.module.to_owned(),
                    features: compiled_by
                        .into_iter()
                        .flatten()
                        .map(|feature| (*feature).to_owned())
                        .collect(),
                });
            };
            let placement = Placement {
                module: candidate.module.to_owned(),
                feature: (*feature).to_owned(),
            };
            if let Some(first) = placements.insert(name.to_owned(), placement) {
                return Err(SettingsListingError::SharedName {
                    name: name.to_owned(),
                    first: first.module,
                    second: candidate.module.to_owned(),
                });
            }
        }
        Ok(Self { placements })
    }

    /// The placement of the most settings types, that of the first module in ascending order
    /// among equals; the table writes no placement for a type of it. `None` without a settings
    /// type.
    fn default_placement(&self) -> Option<&Placement> {
        let mut counts: BTreeMap<&Placement, usize> = BTreeMap::new();
        for placement in self.placements.values() {
            *counts.entry(placement).or_default() += 1;
        }
        let most = counts.values().copied().max()?;
        counts
            .into_iter()
            .find(|(_, count)| *count == most)
            .map(|(placement, _)| placement)
    }

    /// The text of `settings_table.rs`: one invocation of the generated crate's
    /// `settings_statics` macro, with the default module and its feature, and a line for each
    /// settings type in ascending order of name: its name, followed by its module and the
    /// module's feature when the module is not the default. A table of no settings type
    /// states no default.
    pub(super) fn text(&self, header: &str) -> String {
        let mut text = format!(
            "//{header}\n//! Every generated settings type, with the module that defines it and \
             the Cargo feature\n//! that compiles the module.\n\
             crate::descriptor::settings_statics! {{\n"
        );
        match self.default_placement() {
            None => text.push_str("    types {}\n"),
            Some(default) => {
                text.push_str(&format!(
                    "    default_module {:?}\n    default_feature {:?}\n    types {{\n",
                    default.module, default.feature
                ));
                for (name, placement) in &self.placements {
                    if placement == default {
                        text.push_str(&format!("        {name:?},\n"));
                    } else {
                        text.push_str(&format!(
                            "        {name:?} {:?} {:?},\n",
                            placement.module, placement.feature
                        ));
                    }
                }
                text.push_str("    }\n");
            }
        }
        text.push_str("}\n");
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORG_SETTINGS: &str = "settings::org_settings";

    fn candidate(name: &'static str, module: &'static str) -> Candidate<'static> {
        Candidate {
            rust_name: name,
            salesforce_name: Some(name),
            member: name.strip_suffix(SUFFIX),
            module,
        }
    }

    fn one_feature_each() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
        BTreeMap::from([
            (ORG_SETTINGS, BTreeSet::from(["settings"])),
            ("metadata::apex", BTreeSet::from(["apex"])),
        ])
    }

    fn checked(
        candidates: impl IntoIterator<Item = Candidate<'static>>,
    ) -> Result<SettingsTable, SettingsListingError> {
        SettingsTable::checked(candidates.into_iter(), &one_feature_each())
    }

    #[test]
    fn a_type_of_the_default_module_is_written_without_its_module_and_feature() {
        let table = checked([
            candidate("ZzSettings", ORG_SETTINGS),
            candidate("ApexSettings", "metadata::apex"),
            candidate("AccountSettings", ORG_SETTINGS),
        ])
        .expect("three settings types");
        assert_eq!(
            table
                .text(" Generated.")
                .lines()
                .skip(3)
                .collect::<Vec<_>>(),
            [
                "crate::descriptor::settings_statics! {",
                "    default_module \"settings::org_settings\"",
                "    default_feature \"settings\"",
                "    types {",
                "        \"AccountSettings\",",
                "        \"ApexSettings\" \"metadata::apex\" \"apex\",",
                "        \"ZzSettings\",",
                "    }",
                "}",
            ]
        );
    }

    #[test]
    fn among_modules_with_as_many_types_the_default_is_the_first() {
        let table = checked([
            candidate("ZzSettings", ORG_SETTINGS),
            candidate("ApexSettings", "metadata::apex"),
        ])
        .expect("two settings types");
        assert_eq!(
            table.default_placement(),
            Some(&Placement {
                module: "metadata::apex".to_owned(),
                feature: "apex".to_owned()
            })
        );
    }

    #[test]
    fn a_table_of_no_settings_type_states_no_default() {
        let table = SettingsTable::default();
        assert_eq!(table.default_placement(), None);
        assert_eq!(
            table
                .text(" Generated.")
                .lines()
                .skip(3)
                .collect::<Vec<_>>(),
            [
                "crate::descriptor::settings_statics! {",
                "    types {}",
                "}"
            ]
        );
    }

    #[test]
    fn a_type_of_which_a_fact_could_not_be_derived_is_refused() {
        let unnamed = Candidate {
            salesforce_name: None,
            ..candidate("ZzSettings", ORG_SETTINGS)
        };
        assert_eq!(
            checked([unnamed]),
            Err(SettingsListingError::NoSalesforceName {
                rust_name: "ZzSettings".to_owned()
            })
        );
        let renamed = Candidate {
            rust_name: "ZzSettings2",
            ..candidate("ZzSettings", ORG_SETTINGS)
        };
        assert_eq!(
            checked([renamed]),
            Err(SettingsListingError::RustName {
                name: "ZzSettings".to_owned(),
                rust_name: "ZzSettings2".to_owned()
            })
        );
        for (name, member) in [
            ("ZzSettings", Some("Other")),
            ("ZzSettings", None),
            ("ZzOptions", Some("Zz")),
            ("Settings", None),
        ] {
            let other = Candidate {
                member,
                ..candidate(name, ORG_SETTINGS)
            };
            assert_eq!(
                checked([other]),
                Err(SettingsListingError::Member {
                    name: name.to_owned(),
                    member: member.map(str::to_owned)
                })
            );
        }
        assert_eq!(
            checked([
                candidate("ZzSettings", ORG_SETTINGS),
                candidate("ZzSettings", "metadata::apex")
            ]),
            Err(SettingsListingError::SharedName {
                name: "ZzSettings".to_owned(),
                first: ORG_SETTINGS.to_owned(),
                second: "metadata::apex".to_owned()
            })
        );
    }

    #[test]
    fn a_module_that_is_not_compiled_by_one_feature_is_refused() {
        let two = BTreeMap::from([(ORG_SETTINGS, BTreeSet::from(["settings", "apex"]))]);
        let listed = |features: &BTreeMap<&str, BTreeSet<&str>>| {
            SettingsTable::checked(
                std::iter::once(candidate("ZzSettings", ORG_SETTINGS)),
                features,
            )
        };
        assert_eq!(
            listed(&two),
            Err(SettingsListingError::ModuleFeatures {
                name: "ZzSettings".to_owned(),
                module: ORG_SETTINGS.to_owned(),
                features: vec!["apex".to_owned(), "settings".to_owned()]
            })
        );
        assert_eq!(
            listed(&BTreeMap::new()),
            Err(SettingsListingError::ModuleFeatures {
                name: "ZzSettings".to_owned(),
                module: ORG_SETTINGS.to_owned(),
                features: Vec::new()
            })
        );
    }
}
