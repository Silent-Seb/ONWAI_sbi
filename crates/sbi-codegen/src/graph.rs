//! File-level dependency graph (edge `A → B` = "A references B", weighted by `$ref` count).

use std::collections::{BTreeMap, BTreeSet};

use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};

use crate::loader::Corpus;
use crate::refs::{RefTarget, collect_refs};

/// Counts cross-file `$ref`s: `(referencing file, referenced file) → count`. Self-references and
/// references to files outside the corpus are omitted.
pub fn file_edges(corpus: &Corpus) -> BTreeMap<(String, String), usize> {
    let mut edges = BTreeMap::new();
    for (name, file) in &corpus.files {
        let mut raw = Vec::new();
        collect_refs(&file.doc, &mut raw);
        for r in raw {
            if let Some(f) = RefTarget::parse(&r).file
                && &f != name
                && corpus.files.contains_key(&f)
            {
                *edges.entry((name.clone(), f)).or_default() += 1;
            }
        }
    }
    edges
}

#[derive(Debug, Default)]
pub struct FileGraph {
    graph: DiGraph<String, usize>,
    index: BTreeMap<String, NodeIndex>,
}

impl FileGraph {
    /// Builds the graph from file names and `(from, to) → ref count` edges. Self-edges are ignored.
    pub fn new<'a>(
        names: impl IntoIterator<Item = &'a String>,
        edges: &BTreeMap<(String, String), usize>,
    ) -> Self {
        let mut g = FileGraph::default();
        for n in names {
            let idx = g.graph.add_node(n.clone());
            g.index.insert(n.clone(), idx);
        }
        for ((from, to), w) in edges {
            if from == to {
                continue;
            }
            if let (Some(&a), Some(&b)) = (g.index.get(from), g.index.get(to)) {
                g.graph.add_edge(a, b, *w);
            }
        }
        g
    }

    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// All strongly connected components (including single files), each sorted; the list is
    /// ordered largest component first, then alphabetically.
    pub fn components(&self) -> Vec<Vec<String>> {
        let mut comps: Vec<Vec<String>> = tarjan_scc(&self.graph)
            .into_iter()
            .map(|c| {
                let mut v: Vec<String> = c.into_iter().map(|i| self.graph[i].clone()).collect();
                v.sort();
                v
            })
            .collect();
        comps.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        comps
    }

    /// Every file reachable from `roots` by following references (roots included).
    pub fn reachable_from(&self, roots: &[String]) -> BTreeSet<String> {
        let mut seen: BTreeSet<NodeIndex> = BTreeSet::new();
        let mut stack: Vec<NodeIndex> = roots
            .iter()
            .filter_map(|r| self.index.get(r).copied())
            .collect();
        while let Some(n) = stack.pop() {
            if seen.insert(n) {
                stack.extend(self.graph.neighbors(n));
            }
        }
        seen.into_iter().map(|i| self.graph[i].clone()).collect()
    }

    /// Strongly connected components with more than one file (mutually-referencing files that
    /// must end up in the same crate). Each group and the list itself are sorted.
    pub fn cyclic_groups(&self) -> Vec<Vec<String>> {
        let mut groups: Vec<Vec<String>> = tarjan_scc(&self.graph)
            .into_iter()
            .filter(|c| c.len() > 1)
            .map(|c| {
                let mut v: Vec<String> = c.into_iter().map(|i| self.graph[i].clone()).collect();
                v.sort();
                v
            })
            .collect();
        groups.sort();
        groups
    }

    /// Files ranked by how many `$ref`s from *other* files point into them.
    pub fn most_depended_on(&self, n: usize) -> Vec<(String, usize)> {
        let mut v: Vec<(String, usize)> = self
            .graph
            .node_indices()
            .map(|i| {
                let w = self
                    .graph
                    .edges_directed(i, petgraph::Direction::Incoming)
                    .map(|e| *e.weight())
                    .sum();
                (self.graph[i].clone(), w)
            })
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_cycles_and_ranks() {
        let names: Vec<String> = ["A", "B", "C"].map(String::from).to_vec();
        let mut e = BTreeMap::new();
        e.insert(("A".to_string(), "B".to_string()), 2);
        e.insert(("B".to_string(), "A".to_string()), 1);
        e.insert(("A".to_string(), "C".to_string()), 5);
        e.insert(("C".to_string(), "C".to_string()), 9);
        let g = FileGraph::new(&names, &e);
        assert_eq!(g.edge_count(), 3);
        assert_eq!(
            g.cyclic_groups(),
            vec![vec!["A".to_string(), "B".to_string()]]
        );
        assert_eq!(g.most_depended_on(1), vec![("C".to_string(), 5)]);
    }
}
