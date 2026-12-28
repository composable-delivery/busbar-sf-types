//! The Cargo `[features]` table of the generated crate, by the rules on
//! [`Generation::features`](super::Generation::features).

use super::model::{Body, Model, Target, SCRATCH_DEF_MODULE};
use super::{GenerationError, MAX_MERGED_FEATURE_NAME_LEN};
use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::{BTreeMap, BTreeSet};

/// The feature of the category of the scratch-org settings types.
const SETTINGS: &str = "settings";
/// The feature every module feature enables.
pub(super) const COMMON: &str = "common";
/// The feature that enables every module feature, and nothing else: every generated type
/// category, without a capability feature. The crate's hand-written `full` enables it.
pub(super) const ALL_TYPES: &str = "all-types";
/// The feature of the generated crate that compiles the generated version table and the
/// hand-written code that reads it: the checks of a document as an API version. It has no
/// module and enables nothing; the crate's hand-written `full` enables it.
pub(super) const API_VERSIONS: &str = "api-versions";
/// The feature of the generated crate that compiles the generated requirement table and the
/// hand-written code that reads it: the scratch org features and settings a type needs. It has
/// no module and enables nothing; the crate's hand-written `full` enables it.
pub(super) const SCRATCH_ORG_REQUIREMENTS: &str = "scratch-org-requirements";
/// The feature of the generated crate that compiles the generated declaration table and the
/// hand-written code that reads it: the input that declared a type, a field or an enum value.
/// It has no module and enables nothing; the crate's hand-written `full` enables it.
pub(super) const DECLARATION_SOURCES: &str = "declaration-sources";
/// The feature of the generated crate that compiles the generated documentation table and the
/// hand-written code that reads it: the URL of the documentation page of a metadata type. It
/// has no module and enables nothing; the crate's hand-written `full` enables it.
pub(super) const DOCUMENTATION_LINKS: &str = "documentation-links";

/// The pairs of features `(a, b)` where a type of `a` has a base, or a field, whose type is in
/// `b`, and the container of the scratch-org settings, whose feature also needs `settings`.
fn feature_edges(model: &Model) -> BTreeSet<(String, String)> {
    let mut edges = BTreeSet::new();
    for t in &model.types {
        let mut targets: Vec<usize> = t.bases.clone();
        if let Body::Struct(fields) = &t.body {
            targets.extend(fields.iter().filter_map(|f| match f.target {
                Target::Type(id) => Some(id),
                _ => None,
            }));
        }
        for target in targets {
            if let Some(other) = model.types.get(target) {
                if other.feature != t.feature {
                    edges.insert((t.feature.clone(), other.feature.clone()));
                }
            }
        }
        if t.module == SCRATCH_DEF_MODULE && t.feature != SETTINGS {
            edges.insert((t.feature.clone(), SETTINGS.to_owned()));
        }
    }
    edges
}

/// The sets of two or more features that enable each other, in a generation of `model`.
pub(super) fn cyclic_features(model: &Model) -> Vec<BTreeSet<String>> {
    let mut graph: DiGraph<String, ()> = DiGraph::new();
    let mut nodes: BTreeMap<String, NodeIndex> = BTreeMap::new();
    for (from, to) in feature_edges(model) {
        let a = *nodes
            .entry(from.clone())
            .or_insert_with(|| graph.add_node(from));
        let b = *nodes
            .entry(to.clone())
            .or_insert_with(|| graph.add_node(to));
        graph.add_edge(a, b, ());
    }
    tarjan_scc(&graph)
        .into_iter()
        .filter(|component| component.len() > 1)
        .map(|component| component.iter().map(|n| graph[*n].clone()).collect())
        .collect()
}

/// The features of a generation.
#[derive(Debug)]
pub(super) struct Features {
    /// Each category feature's feature after merging.
    pub merged: BTreeMap<String, String>,
    /// The `[features]` entries the generator owns.
    pub table: BTreeMap<String, BTreeSet<String>>,
}

impl Features {
    /// Computes the table: a feature per module category, the features of a cycle merged
    /// into one named by its sorted members.
    pub fn of(model: &Model) -> Result<Self, GenerationError> {
        let mut graph: DiGraph<String, ()> = DiGraph::new();
        let mut nodes: BTreeMap<String, NodeIndex> = BTreeMap::new();
        let mut node = |graph: &mut DiGraph<String, ()>, name: &str| {
            *nodes
                .entry(name.to_owned())
                .or_insert_with(|| graph.add_node(name.to_owned()))
        };
        for t in &model.types {
            node(&mut graph, &t.feature);
        }
        let edges = feature_edges(model);
        for (from, to) in &edges {
            let a = node(&mut graph, from);
            let b = node(&mut graph, to);
            graph.add_edge(a, b, ());
        }
        let mut merged = BTreeMap::new();
        for component in tarjan_scc(&graph) {
            let mut members: Vec<String> = component.iter().map(|n| graph[*n].clone()).collect();
            members.sort();
            let name = members.join("+");
            if members.len() > 1 && name.len() > MAX_MERGED_FEATURE_NAME_LEN {
                return Err(GenerationError::MergedFeatureNameTooLong { name, members });
            }
            for member in members {
                merged.insert(member, name.clone());
            }
        }
        let mut table: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let finals: BTreeSet<String> = merged.values().cloned().collect();
        for name in &finals {
            let entry = table.entry(name.clone()).or_default();
            if name != COMMON {
                entry.insert(COMMON.to_owned());
            }
        }
        for (from, to) in &edges {
            let (Some(from), Some(to)) = (merged.get(from), merged.get(to)) else {
                continue;
            };
            if from != to {
                table.entry(from.clone()).or_default().insert(to.clone());
            }
        }
        for (member, name) in &merged {
            if member != name {
                table.insert(member.clone(), BTreeSet::from([name.clone()]));
            }
        }
        table.entry(COMMON.to_owned()).or_default();
        table.insert(API_VERSIONS.to_owned(), BTreeSet::new());
        table.insert(SCRATCH_ORG_REQUIREMENTS.to_owned(), BTreeSet::new());
        table.insert(DECLARATION_SOURCES.to_owned(), BTreeSet::new());
        table.insert(DOCUMENTATION_LINKS.to_owned(), BTreeSet::new());
        table.insert(ALL_TYPES.to_owned(), finals);
        Ok(Self { merged, table })
    }

    /// The feature after merging of the category feature `feature`.
    pub fn of_category<'f>(&'f self, feature: &'f str) -> &'f str {
        self.merged.get(feature).map_or(feature, String::as_str)
    }
}
