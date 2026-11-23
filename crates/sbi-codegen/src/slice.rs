//! Type-level slices: a set of root items plus everything they transitively reference.
//!
//! The kernel crate is too large to compile on small machines (it is ~5 MB of serde-derived source).
//! Verification therefore compiles *slices*: each slice is emitted into a throwaway crate and checked
//! separately; together the slices cover every generated item.

use std::collections::{BTreeSet, HashMap};

use crate::ir::{Kind, Module, Ty, TypeId};

fn named<'a>(ty: &'a Ty, out: &mut Vec<&'a TypeId>) {
    match ty {
        Ty::Named(id) => out.push(id),
        Ty::Vec(t) | Ty::Map(t) | Ty::Nullable(t) | Ty::Ext(t) | Ty::Boxed(t) => named(t, out),
        Ty::Prim(_) => {}
    }
}

/// Pseudo-item standing for "the generated client of this module" in the reference graph.
pub fn client_node(file: &str) -> TypeId {
    TypeId {
        file: file.to_string(),
        name: "@client".to_string(),
    }
}

/// Direct references of every item (and of every module's client).
pub fn reference_graph(modules: &[Module]) -> HashMap<TypeId, Vec<TypeId>> {
    let mut g = HashMap::new();
    for m in modules {
        for it in &m.items {
            let mut refs = Vec::new();
            match &it.kind {
                Kind::Struct(fs) => fs.iter().for_each(|f| named(&f.ty, &mut refs)),
                Kind::Union(vs) => vs
                    .iter()
                    .filter_map(|v| v.ty.as_ref())
                    .for_each(|t| named(t, &mut refs)),
                Kind::Alias(t) => named(t, &mut refs),
                Kind::StringEnum(_) => {}
            }
            g.insert(
                TypeId {
                    file: m.file.clone(),
                    name: it.name.clone(),
                },
                refs.into_iter().cloned().collect(),
            );
        }
        if m.has_ops() {
            let mut refs = Vec::new();
            for op in m.all_ops() {
                op.params.iter().for_each(|p| named(&p.ty, &mut refs));
                let request = op.request.iter().flat_map(|r| &r.bodies);
                let responses = op.responses.iter().flat_map(|r| &r.bodies);
                for b in request.chain(responses) {
                    if let Some(t) = &b.ty {
                        named(t, &mut refs);
                    }
                }
                if let Some(t) = &op.problem_ty {
                    named(t, &mut refs);
                }
            }
            g.insert(client_node(&m.file), refs.into_iter().cloned().collect());
        }
    }
    g
}

/// `root` and everything reachable from it.
pub fn closure(graph: &HashMap<TypeId, Vec<TypeId>>, root: &TypeId) -> BTreeSet<TypeId> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![root.clone()];
    while let Some(n) = stack.pop() {
        if seen.insert(n.clone())
            && let Some(next) = graph.get(&n)
        {
            stack.extend(next.iter().cloned());
        }
    }
    seen
}

/// Greedy cover: repeatedly takes the item with the largest closure among those not yet covered.
/// Returns the slices (each a closed set of items), largest first.
pub fn cover(graph: &HashMap<TypeId, Vec<TypeId>>) -> Vec<BTreeSet<TypeId>> {
    let mut uncovered: BTreeSet<TypeId> = graph.keys().cloned().collect();
    let mut closures: Vec<(TypeId, BTreeSet<TypeId>)> = graph
        .keys()
        .map(|k| (k.clone(), closure(graph, k)))
        .collect();
    closures.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    let mut slices = Vec::new();
    for (root, c) in closures {
        if uncovered.contains(&root) {
            for id in &c {
                uncovered.remove(id);
            }
            slices.push(c);
        }
    }
    slices
}

/// First-fit-decreasing packing of slices into bins of at most `max_items` items (a slice larger than
/// that gets its own bin). The union of closed sets is closed, so bins are valid slices.
pub fn pack(slices: Vec<BTreeSet<TypeId>>, max_items: usize) -> Vec<BTreeSet<TypeId>> {
    let mut bins: Vec<BTreeSet<TypeId>> = Vec::new();
    for s in slices {
        let target = bins.iter_mut().find(|b| b.union(&s).count() <= max_items);
        match target {
            Some(b) => b.extend(s),
            None => bins.push(s),
        }
    }
    bins
}

/// Copies of `modules` holding only the items in `keep` (modules left empty are dropped).
pub fn restrict(modules: &[Module], keep: &BTreeSet<TypeId>) -> Vec<Module> {
    modules
        .iter()
        .filter_map(|m| {
            let items: Vec<_> = m
                .items
                .iter()
                .filter(|it| {
                    keep.contains(&TypeId {
                        file: m.file.clone(),
                        name: it.name.clone(),
                    })
                })
                .cloned()
                .collect();
            let with_client = keep.contains(&client_node(&m.file));
            let ops = if with_client {
                m.ops.clone()
            } else {
                Vec::new()
            };
            let callbacks = if with_client {
                m.callbacks.clone()
            } else {
                Vec::new()
            };
            (!items.is_empty() || with_client).then(|| Module {
                items,
                ops,
                callbacks,
                ..m.clone()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: &str) -> TypeId {
        TypeId {
            file: "f".into(),
            name: n.into(),
        }
    }

    #[test]
    fn closure_and_cover() {
        // A -> B -> C ; D -> C ; E (isolated) ; F <-> G
        let mut g: HashMap<TypeId, Vec<TypeId>> = HashMap::new();
        for (a, bs) in [
            ("A", vec!["B"]),
            ("B", vec!["C"]),
            ("C", vec![]),
            ("D", vec!["C"]),
            ("E", vec![]),
            ("F", vec!["G"]),
            ("G", vec!["F"]),
        ] {
            g.insert(id(a), bs.into_iter().map(id).collect());
        }
        assert_eq!(closure(&g, &id("A")).len(), 3);
        assert_eq!(closure(&g, &id("F")).len(), 2);
        let slices = cover(&g);
        let all: BTreeSet<TypeId> = slices.iter().flatten().cloned().collect();
        assert_eq!(all.len(), 7, "every item is covered");
        assert!(
            slices
                .iter()
                .all(|s| s.iter().all(|i| g[i].iter().all(|r| s.contains(r)))),
            "slices are closed"
        );
        assert_eq!(slices[0].len(), 3);
        let packed = pack(slices, 5);
        assert!(packed.iter().all(|b| b.len() <= 5));
        assert_eq!(packed.iter().flatten().collect::<BTreeSet<_>>().len(), 7);
    }
}
