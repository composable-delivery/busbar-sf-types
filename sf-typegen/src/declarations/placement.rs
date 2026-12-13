//! Placement by use: the module and feature of every type that is not a home, by the rule
//! under "Placement" on [`DeclarationSources::generate`](super::DeclarationSources::generate).

use super::features::COMMON;
use super::model::{category_feature, category_module, Body, GenType, Target, TypeId};
use super::naming::{field_ident_name, snake_case};
use super::TypeKind;
use crate::categorizer::Categorizer;
use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::{BTreeMap, BTreeSet};

/// The parent of every module that holds an index, or one type whose contents span
/// categories.
pub(super) const CROSS_CATEGORY: &str = "cross_category";

/// Whether a type of `kind` is a home by its kind: placed by its category, never by use.
pub(super) fn is_home(kind: TypeKind) -> bool {
    matches!(
        kind,
        TypeKind::MetadataComponent | TypeKind::Settings | TypeKind::ToolingRecord
    )
}

/// A module path and the feature that gates it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    module: String,
    feature: String,
}

/// The types each type refers to: its field targets and its bases, each once.
fn successors(t: &GenType) -> BTreeSet<TypeId> {
    let mut out: BTreeSet<TypeId> = t.bases.iter().copied().collect();
    if let Body::Struct(fields) = &t.body {
        out.extend(fields.iter().filter_map(|f| match f.target {
            Target::Type(id) => Some(id),
            _ => None,
        }));
    }
    out
}

/// The name a cycle is known by: its member's Salesforce name, else its Rust name.
fn name_of(t: &GenType) -> &str {
    t.salesforce_name.as_deref().unwrap_or(&t.rust_name)
}

/// The module and feature of the category that `name` matches; `common` for a common
/// category, `uncategorized` for none.
fn category_place(name: &str, categorizer: &Categorizer) -> Place {
    let category = categorizer.find(name);
    let feature = category_feature(category.as_ref());
    let module = if feature == COMMON {
        COMMON.to_owned()
    } else {
        category_module(category.as_ref())
    };
    Place { module, feature }
}

/// The `cross_category::` module, and feature, named for the type `t`.
fn cross_category(t: &GenType) -> Place {
    let leaf = field_ident_name(&snake_case(name_of(t)))
        .trim_start_matches("r#")
        .to_owned();
    Place {
        module: format!("{CROSS_CATEGORY}::{leaf}"),
        feature: leaf,
    }
}

/// The references between the types that placement reads: indexes have none.
struct Graph {
    succ: Vec<BTreeSet<TypeId>>,
    pred: Vec<BTreeSet<TypeId>>,
}

impl Graph {
    fn of(types: &[GenType], index: &[bool]) -> Self {
        let n = types.len();
        let succ: Vec<BTreeSet<TypeId>> = types
            .iter()
            .enumerate()
            .map(|(id, t)| {
                if index[id] {
                    BTreeSet::new()
                } else {
                    successors(t)
                        .into_iter()
                        .filter(|to| !index.get(*to).copied().unwrap_or(true))
                        .collect()
                }
            })
            .collect();
        let mut pred: Vec<BTreeSet<TypeId>> = vec![BTreeSet::new(); n];
        for (from, targets) in succ.iter().enumerate() {
            for to in targets {
                pred[*to].insert(from);
            }
        }
        Self { succ, pred }
    }

    /// The cycles of the types that are not homes, sinks first, and each type's cycle.
    fn units(&self, home: &[bool]) -> (Vec<Vec<TypeId>>, Vec<usize>) {
        let n = self.succ.len();
        let mut graph: DiGraph<TypeId, ()> = DiGraph::new();
        let nodes: Vec<NodeIndex> = (0..n).map(|id| graph.add_node(id)).collect();
        for (from, targets) in self.succ.iter().enumerate() {
            if home[from] {
                continue;
            }
            for to in targets {
                if !home[*to] {
                    graph.add_edge(nodes[from], nodes[*to], ());
                }
            }
        }
        let units: Vec<Vec<TypeId>> = tarjan_scc(&graph)
            .into_iter()
            .map(|unit| {
                let mut members: Vec<TypeId> = unit.iter().map(|node| graph[*node]).collect();
                members.sort_unstable();
                members
            })
            .collect();
        let mut unit_of = vec![0usize; n];
        for (i, unit) in units.iter().enumerate() {
            for id in unit {
                unit_of[*id] = i;
            }
        }
        (units, unit_of)
    }

    /// For each type, the categories of the homes whose walk passes through it.
    fn above(&self, home: &[bool], category: &[String]) -> Vec<BTreeSet<String>> {
        let n = self.succ.len();
        let mut above: Vec<BTreeSet<String>> = vec![BTreeSet::new(); n];
        for h in (0..n).filter(|id| home[*id]) {
            let mut seen = BTreeSet::new();
            let mut pending: Vec<TypeId> = self.succ[h]
                .iter()
                .copied()
                .filter(|to| !home[*to])
                .collect();
            while let Some(id) = pending.pop() {
                if seen.insert(id) {
                    above[id].insert(category[h].clone());
                    pending.extend(self.succ[id].iter().copied().filter(|to| !home[*to]));
                }
            }
        }
        above
    }
}

/// Places every type that is not a component, settings type or Tooling record; the types in
/// `fixed` keep their module and count as homes.
pub(super) fn place(types: &mut [GenType], fixed: &BTreeSet<TypeId>, categorizer: &Categorizer) {
    let n = types.len();
    let index: Vec<bool> = types.iter().map(|t| t.kind == TypeKind::Index).collect();
    let graph = Graph::of(types, &index);
    let representative = |unit: &[TypeId]| -> TypeId {
        unit.iter()
            .copied()
            .min_by(|a, b| name_of(&types[*a]).cmp(name_of(&types[*b])).then(a.cmp(b)))
            .unwrap_or_default()
    };

    let mut placed: Vec<Option<Place>> = vec![None; n];
    let mut home: Vec<bool> = vec![false; n];
    for id in 0..n {
        if index[id] {
            placed[id] = Some(cross_category(&types[id]));
        } else if is_home(types[id].kind) || fixed.contains(&id) {
            home[id] = true;
            placed[id] = Some(Place {
                module: types[id].module.clone(),
                feature: types[id].feature.clone(),
            });
        }
    }
    let category = |placed: &[Option<Place>]| -> Vec<String> {
        placed
            .iter()
            .map(|p| p.as_ref().map(|p| p.feature.clone()).unwrap_or_default())
            .collect()
    };

    // Roots: the types no home's walk passes and no other such type refers to.
    let above = graph.above(&home, &category(&placed));
    let (units, unit_of) = graph.units(&home);
    let unreached = |id: TypeId| !home[id] && !index[id] && above[id].is_empty();
    let mut roots = Vec::new();
    for (i, unit) in units.iter().enumerate() {
        if !unit.iter().all(|id| unreached(*id)) {
            continue;
        }
        let referred = unit.iter().any(|id| {
            graph.pred[*id]
                .iter()
                .any(|from| unit_of[*from] != i && unreached(*from))
        });
        if !referred {
            roots.push(representative(unit));
        }
    }
    for root in roots {
        home[root] = true;
        placed[root] = Some(category_place(name_of(&types[root]), categorizer));
    }

    let mut category_modules: BTreeMap<String, String> = BTreeMap::new();
    for place in placed
        .iter()
        .zip(&home)
        .filter_map(|(p, h)| p.as_ref().filter(|_| *h))
    {
        category_modules
            .entry(place.feature.clone())
            .or_insert_with(|| place.module.clone());
    }
    let categories = category(&placed);
    let above = graph.above(&home, &categories);
    let (units, unit_of) = graph.units(&home);

    // Below: the categories of the homes each type's walk stops at.
    let mut below: Vec<BTreeSet<String>> = vec![BTreeSet::new(); units.len()];
    for (i, unit) in units.iter().enumerate() {
        let mut set = BTreeSet::new();
        for id in unit {
            for to in &graph.succ[*id] {
                if home[*to] {
                    set.insert(categories[*to].clone());
                } else if unit_of[*to] != i {
                    set.extend(below[unit_of[*to]].iter().cloned());
                }
            }
        }
        below[i] = set;
    }

    let unit_place = |placed: &mut Vec<Option<Place>>, unit: &[TypeId], place: &Place| {
        for id in unit {
            placed[*id] = Some(place.clone());
        }
    };

    // Step 3: types with homes below.
    for (i, unit) in units.iter().enumerate() {
        if unit.iter().any(|id| placed[*id].is_some()) || below[i].is_empty() {
            continue;
        }
        let unit_above = &above[unit[0]];
        let shared = unit_above.intersection(&below[i]).next();
        let single = (below[i].len() == 1)
            .then(|| below[i].iter().next())
            .flatten();
        let place = match shared.or(single) {
            Some(c) => Place {
                module: category_modules
                    .get(c)
                    .cloned()
                    .unwrap_or_else(|| c.clone()),
                feature: c.clone(),
            },
            None => cross_category(&types[representative(unit)]),
        };
        unit_place(&mut placed, unit, &place);
    }

    // Step 4: the rest, after the types that refer to them.
    let common = Place {
        module: COMMON.to_owned(),
        feature: COMMON.to_owned(),
    };
    for (i, unit) in units.iter().enumerate().rev() {
        if unit.iter().any(|id| placed[*id].is_some()) {
            continue;
        }
        let referrers: BTreeSet<Place> = unit
            .iter()
            .flat_map(|id| graph.pred[*id].iter())
            .filter(|from| home[**from] || unit_of[**from] != i)
            .filter_map(|from| placed[*from].clone())
            .collect();
        let place = match referrers.len() {
            0 => category_place(name_of(&types[representative(unit)]), categorizer),
            1 => referrers
                .into_iter()
                .next()
                .unwrap_or_else(|| common.clone()),
            _ => common.clone(),
        };
        let place = if place.module == COMMON {
            common.clone()
        } else {
            place
        };
        unit_place(&mut placed, unit, &place);
    }

    for (id, place) in placed.into_iter().enumerate() {
        if let Some(Place { module, feature }) = place {
            types[id].module = module;
            types[id].feature = feature;
        }
    }
}
