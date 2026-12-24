//! [`Categorizer`]: the category of each type name, from the requirements of the type and the
//! name patterns of [`CATEGORIES`].
//!
//! A category is assigned in this order:
//!
//! 1. The requirement category. [`TypeRequirements`] gives each metadata type the scratch org
//!    features that its sample definition names. The features in [`IgnoredFeatures`] are
//!    removed from the list first. A type that [`BaselineTypes`] lists needs no feature and has
//!    no requirement category; without a baseline no type has one. When the list that is left
//!    has one feature, the type belongs to the category of that feature; when it has several,
//!    to the category of the feature named by the fewest types of the requirements file, and,
//!    among features named by as many types, of the one that sorts first. The category of a
//!    feature `FIELDSERVICE` has the Cargo feature `fieldservice` and the module
//!    `metadata::fieldservice`. A generation does not keep an assignment that would make two
//!    Cargo features depend on each other; see
//!    [`RequirementsReport::cycle_exclusions`](crate::declarations::RequirementsReport::cycle_exclusions).
//! 2. The name patterns of [`CATEGORIES`], in order, by [`find_category`].
//!
//! A requirement category whose Cargo feature is the feature of a category in [`CATEGORIES`]
//! is that category: the two share one module and one Cargo feature, and
//! [`Categorizer::merges`] lists each such pair.

use crate::categories::{find_category, TypeCategory, CATEGORIES};
use crate::type_requirements::{BaselineTypes, TypeRequirements};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The Cargo features that no requirement category may have, because the generator or the
/// crate's manifest gives them another meaning.
const RESERVED_FEATURES: &[&str] = &[
    "all-sobjects",
    "all-types",
    "canonical",
    "common",
    "cross_category",
    "default",
    "full",
    "origin",
    "registry",
    "schemars",
    "uncategorized",
];

/// The directory of the modules of the requirement categories, under the crate's `src`.
const REQUIREMENT_MODULE_PARENT: &str = "metadata";

/// The scratch org features that do not assign a type to a category, each with the reason.
///
/// The file is TOML with one `[[ignored]]` table per feature:
///
/// ```toml
/// [[ignored]]
/// feature = "AGENTFORCEFORPARTNERS"
/// reason = "Named by Salesforce's sample definitions of unrelated types."
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IgnoredFeatures {
    /// The ignored features, in file order.
    #[serde(default)]
    pub ignored: Vec<IgnoredFeature>,
}

/// One entry of [`IgnoredFeatures`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IgnoredFeature {
    /// The scratch org feature, as [`TypeRequirement::features`] spells it.
    ///
    /// [`TypeRequirement::features`]: crate::type_requirements::TypeRequirement::features
    pub feature: String,
    /// Why the feature does not say what a type is for.
    pub reason: String,
}

impl IgnoredFeatures {
    /// Reads the file from TOML text.
    ///
    /// # Errors
    ///
    /// Returns [`CategorizerError::IgnoredFile`] for text that is not TOML of the form above,
    /// has a key that is not a field of the file, or lacks a required key.
    pub fn from_toml(text: &str) -> Result<Self, CategorizerError> {
        toml_edit::de::from_str(text).map_err(CategorizerError::IgnoredFile)
    }
}

/// The category of a type: where its module is and which Cargo feature enables it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    /// The category name.
    pub name: String,
    /// The Cargo feature that enables the module, before merging.
    pub feature: String,
    /// The module path, such as `metadata::apex`.
    pub module: String,
    /// The description, used as the module's documentation.
    pub description: String,
}

impl Category {
    /// The category of the pattern category `category`.
    pub(crate) fn of_patterns(category: &TypeCategory) -> Self {
        Self {
            name: category.name.to_owned(),
            feature: category.feature.to_owned(),
            module: category
                .module_path
                .trim_end_matches(".rs")
                .replace('/', "::"),
            description: category.description.to_owned(),
        }
    }

    /// The category of the scratch org feature `feature`, whose lower-case name `name` is a
    /// valid Cargo feature and module name.
    fn of_feature(feature: &str, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            feature: name.to_owned(),
            module: format!("{REQUIREMENT_MODULE_PARENT}::{name}"),
            description: format!("Components that need the {feature} scratch org feature"),
        }
    }
}

/// A requirement category that is a category of [`CATEGORIES`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CategoryMerge {
    /// The scratch org feature, as the requirements file spells it.
    pub scratch_feature: String,
    /// The name of the category of [`CATEGORIES`] whose Cargo feature is the lower-case name of
    /// the scratch org feature.
    pub category: String,
    /// The number of types of the requirements file assigned to it by their requirements.
    pub types: usize,
}

/// Why a [`Categorizer`] could not be built.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CategorizerError {
    /// The ignore file is not TOML of the form [`IgnoredFeatures`] describes.
    #[error("not a requirement categories file")]
    IgnoredFile(#[source] toml_edit::de::Error),
    /// An ignored feature has an empty reason.
    #[error("the ignored feature `{feature}` has no reason")]
    NoReason {
        /// The feature.
        feature: String,
    },
    /// A feature is ignored twice.
    #[error("the feature `{feature}` is ignored more than once")]
    IgnoredTwice {
        /// The feature.
        feature: String,
    },
    /// An ignored feature is not named by any type of the requirements file.
    #[error("the ignored feature `{feature}` is not named by any type of the requirements file")]
    UnknownIgnoredFeature {
        /// The feature.
        feature: String,
    },
    /// A scratch org feature does not give a valid Cargo feature and module name.
    #[error("the scratch org feature `{feature}` gives the name `{name}`, which is not a Cargo feature and a Rust module name: it must be ASCII letters, digits and `_`, start with a letter, and not be a keyword")]
    InvalidName {
        /// The scratch org feature.
        feature: String,
        /// Its lower-case name.
        name: String,
    },
    /// Two scratch org features give one lower-case name, so one Cargo feature and one module.
    #[error("the scratch org features `{first}` and `{second}` give the same name `{name}`")]
    NameTaken {
        /// The scratch org feature that sorts first.
        first: String,
        /// The scratch org feature that sorts second.
        second: String,
        /// The lower-case name they share.
        name: String,
    },
    /// A scratch org feature gives a Cargo feature that the generator or the manifest uses
    /// for something else.
    #[error("the scratch org feature `{feature}` gives the name `{name}`, which is a reserved Cargo feature")]
    ReservedName {
        /// The scratch org feature.
        feature: String,
        /// Its lower-case name.
        name: String,
    },
    /// A scratch org feature gives the module of a category of [`CATEGORIES`] whose Cargo
    /// feature is another name.
    #[error("the scratch org feature `{feature}` gives the module `{module}`, which is the module of the category `{category}` with the Cargo feature `{category_feature}`")]
    ModuleTaken {
        /// The scratch org feature.
        feature: String,
        /// The module.
        module: String,
        /// The category that has the module.
        category: String,
        /// That category's Cargo feature.
        category_feature: String,
    },
}

/// The category of each type name.
///
/// [`Categorizer::default`] assigns by the patterns of [`CATEGORIES`] only, as
/// [`find_category`] does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Categorizer {
    assigned: BTreeMap<String, Assigned>,
    baseline_listed: Vec<String>,
    baseline_given: bool,
}

/// The requirement category of one type.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Assigned {
    category: Category,
    /// The scratch org feature, as the requirements file spells it.
    scratch_feature: String,
    /// The name of the category of [`CATEGORIES`] that has the Cargo feature of `category`.
    merged_with: Option<&'static str>,
}

impl Categorizer {
    /// Builds the categorizer of `requirements`, with the features of `ignored` removed from
    /// every type's list.
    ///
    /// A type has a requirement category only when its list has a feature left and `baseline`
    /// does not list it, as a type or as a settings type: a type that an org with no added
    /// feature supports needs no feature, whatever its sample definition names. Without a
    /// `baseline` no type has a requirement category.
    ///
    /// A type whose list has several features left belongs to the category of the feature that
    /// the fewest types of `requirements` name; among features named by as many types, to the
    /// one that sorts first. A type whose list is empty, or that `requirements` lacks, has no
    /// requirement category.
    ///
    /// # Errors
    ///
    /// Returns [`CategorizerError::UnknownIgnoredFeature`] for an ignored feature that no
    /// type of `requirements` names, [`CategorizerError::NoReason`] and
    /// [`CategorizerError::IgnoredTwice`] for a malformed entry,
    /// [`CategorizerError::InvalidName`] and [`CategorizerError::ReservedName`] for a feature
    /// that gives no usable Cargo feature name, and [`CategorizerError::ModuleTaken`] for one
    /// that gives the module of a category of [`CATEGORIES`] under another Cargo feature, and
    /// [`CategorizerError::NameTaken`] for two features that give one name. A feature name
    /// that is not ASCII is [`CategorizerError::InvalidName`]; names are lower-cased as ASCII.
    pub fn new(
        requirements: &TypeRequirements,
        ignored: &IgnoredFeatures,
        baseline: Option<&BaselineTypes>,
    ) -> Result<Self, CategorizerError> {
        let named: BTreeMap<&str, usize> = requirements.feature_counts().into_iter().collect();
        let mut ignore = BTreeSet::new();
        for entry in &ignored.ignored {
            if entry.reason.trim().is_empty() {
                return Err(CategorizerError::NoReason {
                    feature: entry.feature.clone(),
                });
            }
            if !named.contains_key(entry.feature.as_str()) {
                return Err(CategorizerError::UnknownIgnoredFeature {
                    feature: entry.feature.clone(),
                });
            }
            if !ignore.insert(entry.feature.as_str()) {
                return Err(CategorizerError::IgnoredTwice {
                    feature: entry.feature.clone(),
                });
            }
        }
        let Some(baseline) = baseline else {
            return Ok(Self::default());
        };
        let mut assigned = BTreeMap::new();
        let mut baseline_listed = Vec::new();
        let mut categories: BTreeMap<&str, (Category, Option<&'static TypeCategory>)> =
            BTreeMap::new();
        let mut names: BTreeMap<String, &str> = BTreeMap::new();
        for (type_name, requirement) in &requirements.types {
            let Some(feature) = requirement
                .features
                .iter()
                .map(String::as_str)
                .filter(|feature| !ignore.contains(feature))
                .min_by_key(|feature| (named.get(feature).copied().unwrap_or_default(), *feature))
            else {
                continue;
            };
            if baseline.lists(type_name) {
                baseline_listed.push(type_name.clone());
                continue;
            }
            if !categories.contains_key(feature) {
                let category = category_of_feature(feature, CATEGORIES)?;
                if let Some(other) = names.insert(category.feature.clone(), feature) {
                    let (first, second) = if other < feature {
                        (other, feature)
                    } else {
                        (feature, other)
                    };
                    return Err(CategorizerError::NameTaken {
                        first: first.to_owned(),
                        second: second.to_owned(),
                        name: category.feature,
                    });
                }
                let pattern = CATEGORIES.iter().find(|c| c.feature == category.feature);
                let category = pattern.map_or(category, Category::of_patterns);
                categories.insert(feature, (category, pattern));
            }
            let (category, pattern) = &categories[feature];
            assigned.insert(
                type_name.clone(),
                Assigned {
                    category: category.clone(),
                    scratch_feature: feature.to_owned(),
                    merged_with: pattern.map(|c| c.name),
                },
            );
        }
        Ok(Self {
            assigned,
            baseline_listed,
            baseline_given: true,
        })
    }

    /// Whether the categorizer was built with a baseline. Without one no type has a
    /// requirement category.
    #[must_use]
    pub fn baseline_given(&self) -> bool {
        self.baseline_given
    }

    /// The names of the types that name a feature to assign and that the baseline lists, so
    /// that their names alone categorize them, in ascending order.
    #[must_use]
    pub fn baseline_listed(&self) -> &[String] {
        &self.baseline_listed
    }

    /// Whether `type_name` has a requirement category.
    #[must_use]
    pub fn is_assigned(&self, type_name: &str) -> bool {
        self.assigned.contains_key(type_name)
    }

    /// The number of types that have a requirement category.
    #[must_use]
    pub fn assigned_count(&self) -> usize {
        self.assigned.len()
    }

    /// The same categorizer without the requirement categories of `names`: those types are
    /// categorized by their names.
    #[must_use]
    pub fn without(&self, names: &BTreeSet<String>) -> Self {
        let mut other = self.clone();
        other.assigned.retain(|name, _| !names.contains(name));
        other
    }

    /// The category of the type named `type_name`, or `None` when no requirement and no
    /// pattern gives it one.
    #[must_use]
    pub fn find(&self, type_name: &str) -> Option<Category> {
        self.assigned
            .get(type_name)
            .map(|assigned| assigned.category.clone())
            .or_else(|| find_category(type_name).map(Category::of_patterns))
    }

    /// The category whose module is `module`, as the documentation of the module names it.
    #[must_use]
    pub fn describe_module(&self, module: &str) -> Option<String> {
        CATEGORIES
            .iter()
            .map(Category::of_patterns)
            .chain(self.assigned.values().map(|a| a.category.clone()))
            .find(|category| category.module == module)
            .map(|category| category.description)
    }

    /// The requirement categories that are categories of [`CATEGORIES`], in ascending order of
    /// scratch org feature.
    #[must_use]
    pub fn merges(&self) -> Vec<CategoryMerge> {
        let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for assigned in self.assigned.values() {
            if let Some(category) = assigned.merged_with {
                *counts
                    .entry((assigned.scratch_feature.as_str(), category))
                    .or_default() += 1;
            }
        }
        counts
            .into_iter()
            .map(|((scratch_feature, category), types)| CategoryMerge {
                scratch_feature: scratch_feature.to_owned(),
                category: category.to_owned(),
                types,
            })
            .collect()
    }
}

/// The category of the scratch org feature `feature`, which must not take the module of
/// one of `patterns` under another Cargo feature.
fn category_of_feature(
    feature: &str,
    patterns: &[TypeCategory],
) -> Result<Category, CategorizerError> {
    let name = feature.to_ascii_lowercase();
    let valid = feature.is_ascii()
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && syn::parse_str::<syn::Ident>(&name).is_ok();
    if !valid {
        return Err(CategorizerError::InvalidName {
            feature: feature.to_owned(),
            name,
        });
    }
    if RESERVED_FEATURES.contains(&name.as_str()) {
        return Err(CategorizerError::ReservedName {
            feature: feature.to_owned(),
            name,
        });
    }
    let category = Category::of_feature(feature, &name);
    for pattern in patterns {
        let existing = Category::of_patterns(pattern);
        if existing.module == category.module && existing.feature != category.feature {
            return Err(CategorizerError::ModuleTaken {
                feature: feature.to_owned(),
                module: category.module,
                category: existing.name,
                category_feature: existing.feature,
            });
        }
    }
    Ok(category)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAKEN: &[TypeCategory] = &[TypeCategory {
        name: "zz_things",
        feature: "zzthings",
        module_path: "metadata/zzwidgets.rs",
        description: "Things",
        patterns: &[],
        explicit_types: &[],
    }];

    #[test]
    fn a_feature_that_takes_the_module_of_a_category_under_another_cargo_feature_is_refused() {
        let error = category_of_feature("ZZWIDGETS", TAKEN).expect_err("the module is taken");
        match error {
            CategorizerError::ModuleTaken {
                feature,
                module,
                category,
                category_feature,
            } => {
                assert_eq!(feature, "ZZWIDGETS");
                assert_eq!(module, "metadata::zzwidgets");
                assert_eq!(category, "zz_things");
                assert_eq!(category_feature, "zzthings");
            }
            other => panic!("unexpected error {other}"),
        }
    }

    fn requirements(features: &[(&str, &str)]) -> TypeRequirements {
        let mut requirements = TypeRequirements::default();
        for (type_name, feature) in features {
            requirements.types.insert(
                (*type_name).to_owned(),
                crate::type_requirements::TypeRequirement {
                    features: BTreeSet::from([(*feature).to_owned()]),
                    ..Default::default()
                },
            );
        }
        requirements
    }

    #[test]
    fn two_features_with_one_lower_case_name_are_refused_naming_both() {
        let requirements = requirements(&[("TypeA", "ZZFOO"), ("TypeB", "ZzFoo")]);
        let error = Categorizer::new(
            &requirements,
            &IgnoredFeatures::default(),
            Some(&BaselineTypes::default()),
        )
        .expect_err("one name for two features");
        match error {
            CategorizerError::NameTaken {
                first,
                second,
                name,
            } => {
                assert_eq!((first.as_str(), second.as_str()), ("ZZFOO", "ZzFoo"));
                assert_eq!(name, "zzfoo");
            }
            other => panic!("unexpected error {other}"),
        }
    }

    #[test]
    fn a_feature_name_that_is_not_ascii_is_refused_even_when_it_lower_cases_to_ascii() {
        // U+212A KELVIN SIGN lower-cases to the ASCII `k`.
        let error = category_of_feature("\u{212A}ELVIN", &[]).expect_err("not ASCII");
        assert!(
            matches!(error, CategorizerError::InvalidName { .. }),
            "{error}"
        );
    }

    #[test]
    fn without_a_baseline_no_feature_is_checked_and_no_type_is_assigned() {
        let requirements = requirements(&[("TypeA", "ZZFOO"), ("TypeB", "ZzFoo")]);
        let categorizer = Categorizer::new(&requirements, &IgnoredFeatures::default(), None)
            .expect("no category is built");
        assert_eq!(categorizer.assigned_count(), 0);
        assert!(!categorizer.baseline_given());
    }

    #[test]
    fn a_feature_that_is_the_cargo_feature_of_a_category_is_not_refused() {
        let category = category_of_feature("ZZTHINGS", TAKEN).expect("a valid name");
        assert_eq!(category.feature, "zzthings");
    }
}
