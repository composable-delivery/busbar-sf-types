//! The generated `settings_table.rs`: every generated settings type with its module.
//!
//! The generated crate lists the settings types whatever Cargo features are enabled, and
//! derives the rest of a listing from the two facts the table holds: the name of the type's
//! one component is the type's name without `Settings`, the Rust type has the Salesforce
//! name, and the Cargo feature is that of the module. [`SettingsTable::of`] checks each of the
//! three for every settings type, so the generation fails when one stops holding.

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

/// Every generated settings type, by Salesforce name, with the path of its module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SettingsTable {
    modules: BTreeMap<String, String>,
}

impl SettingsTable {
    /// The settings types of `model`, whose module features are those of `features`.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsListingError`] for a settings type that cannot be listed, or of which
    /// the generated crate would derive a wrong component name, Rust name or Cargo feature.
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
        let mut modules: BTreeMap<String, String> = BTreeMap::new();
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
            if compiled_by.is_none_or(|features| features.len() != 1) {
                return Err(SettingsListingError::ModuleFeatures {
                    name: name.to_owned(),
                    module: candidate.module.to_owned(),
                    features: compiled_by
                        .into_iter()
                        .flatten()
                        .map(|feature| (*feature).to_owned())
                        .collect(),
                });
            }
            if let Some(first) = modules.insert(name.to_owned(), candidate.module.to_owned()) {
                return Err(SettingsListingError::SharedName {
                    name: name.to_owned(),
                    first,
                    second: candidate.module.to_owned(),
                });
            }
        }
        Ok(Self { modules })
    }

    /// The module of the most settings types, the first in ascending order among equals; the
    /// table writes no module for a type of it. Empty without a settings type.
    fn default_module(&self) -> &str {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for module in self.modules.values() {
            *counts.entry(module).or_default() += 1;
        }
        let most = counts.values().copied().max().unwrap_or_default();
        counts
            .into_iter()
            .find(|(_, count)| *count == most)
            .map_or("", |(module, _)| module)
    }

    /// The text of `settings_table.rs`: one invocation of the generated crate's
    /// `settings_statics` macro, with the default module and a line for each settings type in
    /// ascending order of name: its name, followed by its module when that is not the default.
    pub(super) fn text(&self, header: &str) -> String {
        let default = self.default_module();
        let mut text = format!(
            "//{header}\n//! Every generated settings type, with the module that defines \
             it.\ncrate::descriptor::settings_statics! {{\n    default_module {default:?}\n"
        );
        if self.modules.is_empty() {
            text.push_str("    types {}\n");
        } else {
            text.push_str("    types {\n");
            for (name, module) in &self.modules {
                if module == default {
                    text.push_str(&format!("        {name:?},\n"));
                } else {
                    text.push_str(&format!("        {name:?} {module:?},\n"));
                }
            }
            text.push_str("    }\n");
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
    fn a_type_of_the_default_module_is_written_without_its_module() {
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
                .skip(2)
                .collect::<Vec<_>>(),
            [
                "crate::descriptor::settings_statics! {",
                "    default_module \"settings::org_settings\"",
                "    types {",
                "        \"AccountSettings\",",
                "        \"ApexSettings\" \"metadata::apex\",",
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
        assert_eq!(table.default_module(), "metadata::apex");
        assert_eq!(SettingsTable::default().default_module(), "");
        assert!(SettingsTable::default()
            .text("")
            .ends_with("    types {}\n}\n"));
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
