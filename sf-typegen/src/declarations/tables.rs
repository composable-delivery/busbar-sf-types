//! The checks of [`DeclarationSources::with_checked_categories`](super::DeclarationSources::with_checked_categories)
//! and [`DeclarationSources::with_checked_overlays`](super::DeclarationSources::with_checked_overlays):
//! each entry of a hand-kept table matches something the generation holds.

use super::generation::{GenerationError, UNCATEGORIZED};
use super::model::{Body, Model};
use super::overlays::Overlays;
use super::TypeKind;
use crate::categories::{unmatched_explicit_types, CATEGORIES};
use std::collections::{BTreeMap, BTreeSet};

/// Checks the categories against the `model`, whose types the generation would write: every
/// component is claimed by a category, and every type name a category lists is declared.
pub(super) fn check_categories(model: &Model) -> Result<(), GenerationError> {
    let mut declared: BTreeSet<&str> = BTreeSet::new();
    let mut uncategorized: BTreeSet<&str> = BTreeSet::new();
    for t in &model.types {
        let Some(name) = t.salesforce_name.as_deref() else {
            continue;
        };
        declared.insert(name);
        if t.module == UNCATEGORIZED
            && matches!(t.kind, TypeKind::MetadataComponent | TypeKind::Settings)
        {
            uncategorized.insert(name);
        }
    }
    if !uncategorized.is_empty() {
        return Err(GenerationError::UncategorizedComponents {
            names: uncategorized.into_iter().map(str::to_owned).collect(),
        });
    }
    let unmatched = unmatched_explicit_types(CATEGORIES, &declared);
    if !unmatched.is_empty() {
        return Err(GenerationError::UnmatchedCategoryEntries { entries: unmatched });
    }
    Ok(())
}

/// Checks the `overlays` against the `model`: every overlay names a generated type, and every
/// member it describes is a field of that type.
pub(super) fn check_overlays(model: &Model, overlays: &Overlays) -> Result<(), GenerationError> {
    let mut fields_of: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for t in &model.types {
        let Some(name) = t.salesforce_name.as_deref() else {
            continue;
        };
        let fields = fields_of.entry(name).or_default();
        if let Body::Struct(own) = &t.body {
            fields.extend(own.iter().map(|f| f.wire_name.as_str()));
        }
    }
    let mut unmatched: Vec<String> = Vec::new();
    for (name, overlay) in overlays {
        let Some(fields) = fields_of.get(name.as_str()) else {
            unmatched.push(name.clone());
            continue;
        };
        unmatched.extend(
            overlay
                .fields
                .keys()
                .filter(|field| !fields.contains(field.as_str()))
                .map(|field| format!("{name}.{field}")),
        );
    }
    if !unmatched.is_empty() {
        unmatched.sort();
        return Err(GenerationError::UnmatchedOverlays { entries: unmatched });
    }
    Ok(())
}
