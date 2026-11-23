//! Breaks infinite-size type cycles by boxing by-value edges that lie on a cycle.
//!
//! A type `A` *contains* `B` by value when a field/variant/alias holds a `B` directly (or inside
//! `Option`, `Nullable`, `ExtEnum`) — not behind `Vec`, `HashMap` or `Box`. The graph of such edges is
//! computed over **all modules at once**, because the cycles cross files (the cyclic kernel). Every
//! by-value edge inside a strongly connected component (or a self-loop) is wrapped in `Box`.

use std::collections::HashMap;

use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};

use crate::ir::{Kind, Module, Ty, TypeId};

/// Boxes cyclic by-value edges in place; returns how many edges were boxed.
pub fn box_cycles(modules: &mut [Module]) -> usize {
    let mut index: HashMap<TypeId, NodeIndex> = HashMap::new();
    let mut graph: DiGraph<(), ()> = DiGraph::new();
    for m in modules.iter() {
        for it in &m.items {
            index.insert(
                TypeId {
                    file: m.file.clone(),
                    name: it.name.clone(),
                },
                graph.add_node(()),
            );
        }
    }
    for m in modules.iter() {
        for it in &m.items {
            let from = index[&TypeId {
                file: m.file.clone(),
                name: it.name.clone(),
            }];
            let mut refs = Vec::new();
            for ty in tys(&it.kind) {
                ty.by_value_refs(&mut refs);
            }
            for r in refs {
                if let Some(&to) = index.get(r) {
                    graph.add_edge(from, to, ());
                }
            }
        }
    }

    let mut scc_of: HashMap<NodeIndex, usize> = HashMap::new();
    let mut size: Vec<usize> = Vec::new();
    for (i, comp) in tarjan_scc(&graph).into_iter().enumerate() {
        size.push(comp.len());
        for n in comp {
            scc_of.insert(n, i);
        }
    }

    let mut boxed = 0;
    for m in modules.iter_mut() {
        let file = m.file.clone();
        for it in &mut m.items {
            let me = TypeId {
                file: file.clone(),
                name: it.name.clone(),
            };
            let my_node = index[&me];
            let my_scc = scc_of[&my_node];
            let cyclic = |target: &TypeId| -> bool {
                let Some(&t) = index.get(target) else {
                    return false;
                };
                scc_of[&t] == my_scc
                    && (size[my_scc] > 1 || graph.contains_edge(my_node, my_node) && t == my_node)
            };
            for ty in tys_mut(&mut it.kind) {
                boxed += box_ty(ty, &cyclic);
            }
        }
    }
    boxed
}

fn tys(kind: &Kind) -> Vec<&Ty> {
    match kind {
        Kind::Struct(fields) => fields.iter().map(|f| &f.ty).collect(),
        Kind::Union(vs) => vs.iter().filter_map(|v| v.ty.as_ref()).collect(),
        Kind::Alias(t) => vec![t],
        Kind::StringEnum(_) => vec![],
    }
}

fn tys_mut(kind: &mut Kind) -> Vec<&mut Ty> {
    match kind {
        Kind::Struct(fields) => fields.iter_mut().map(|f| &mut f.ty).collect(),
        Kind::Union(vs) => vs.iter_mut().filter_map(|v| v.ty.as_mut()).collect(),
        Kind::Alias(t) => vec![t],
        Kind::StringEnum(_) => vec![],
    }
}

fn box_ty(ty: &mut Ty, cyclic: &impl Fn(&TypeId) -> bool) -> usize {
    match ty {
        Ty::Named(id) if cyclic(id) => {
            let inner = std::mem::replace(ty, Ty::Prim(crate::ir::Prim::Unit));
            *ty = Ty::Boxed(Box::new(inner));
            1
        }
        Ty::Nullable(t) | Ty::Ext(t) => box_ty(t, cyclic),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Field, Item};

    fn field(ty: Ty) -> Field {
        Field {
            json: "f".into(),
            ident: "f".into(),
            ty,
            required: true,
            nullable: false,
            flatten: false,
            doc: None,
        }
    }
    fn item(name: &str, ty: Ty) -> Item {
        Item {
            name: name.into(),
            schema: None,
            doc: None,
            kind: Kind::Struct(vec![field(ty)]),
        }
    }
    fn id(f: &str, n: &str) -> Ty {
        Ty::Named(TypeId {
            file: f.into(),
            name: n.into(),
        })
    }
    fn module(file: &str, items: Vec<Item>) -> Module {
        Module {
            file: file.into(),
            ident: file.into(),
            crate_name: "c".into(),
            title: None,
            version: None,
            description: None,
            external_docs: None,
            items,
            service: Default::default(),
            ops: Vec::new(),
            callbacks: Vec::new(),
        }
    }
    fn first_ty(m: &Module, i: usize) -> &Ty {
        match &m.items[i].kind {
            Kind::Struct(f) => &f[0].ty,
            _ => unreachable!(),
        }
    }

    #[test]
    fn boxes_self_and_cross_file_cycles_but_not_vec_or_dags() {
        let mut ms = vec![
            module(
                "a",
                vec![
                    item("SelfRef", id("a", "SelfRef")), // direct self loop
                    item("ViaVec", Ty::Vec(Box::new(id("a", "ViaVec")))), // fine: heap
                    item("ToB", id("b", "ToB")),         // a.ToB -> b.ToB -> a.ToB
                    item("Leaf", Ty::Prim(crate::ir::Prim::I64)),
                    item("UsesLeaf", id("a", "Leaf")), // DAG edge: untouched
                ],
            ),
            module(
                "b",
                vec![item("ToB", Ty::Nullable(Box::new(id("a", "ToB"))))],
            ),
        ];
        let n = box_cycles(&mut ms);
        assert!(matches!(first_ty(&ms[0], 0), Ty::Boxed(_)));
        assert!(matches!(first_ty(&ms[0], 1), Ty::Vec(_)));
        assert!(matches!(first_ty(&ms[0], 2), Ty::Boxed(_)));
        assert!(matches!(first_ty(&ms[0], 4), Ty::Named(_)));
        assert!(
            matches!(first_ty(&ms[1], 0), Ty::Nullable(inner) if matches!(**inner, Ty::Boxed(_)))
        );
        assert_eq!(n, 3, "SelfRef, a.ToB and b.ToB lie on cycles");
    }
}
