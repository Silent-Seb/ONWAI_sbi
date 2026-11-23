//! Assigns every spec file to a generated crate such that the crate dependency graph is acyclic.
//!
//! Rules live in `codegen/crates.toml`. Algorithm:
//! 1. The largest strongly connected component of the file graph, plus everything it
//!    (transitively) references, is the *kernel*: it must live in the kernel crate, because a lower
//!    crate cannot depend on a higher one.
//! 2. Every other strongly connected component is placed, as a unit, into the first crate whose
//!    `files` patterns match one of its members (else the `default` crate).
//! 3. The resulting crate graph is checked for cycles.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::graph::FileGraph;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(rename = "crate")]
    pub crates: Vec<CrateRule>,
}

#[derive(Debug, Deserialize)]
pub struct CrateRule {
    pub name: String,
    /// Holds the largest strongly connected component and everything it references.
    #[serde(default)]
    pub kernel: bool,
    /// Receives every component that matches no other rule.
    #[serde(default)]
    pub default: bool,
    /// File-name patterns; a trailing `*` means "starts with", otherwise exact match.
    #[serde(default)]
    pub files: Vec<String>,
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let cfg: Config = toml::from_str(text).context("parsing crates.toml")?;
        let kernels = cfg.crates.iter().filter(|c| c.kernel).count();
        let defaults = cfg.crates.iter().filter(|c| c.default).count();
        if kernels != 1 || defaults != 1 {
            bail!(
                "crates.toml needs exactly one `kernel` and one `default` crate (found {kernels}/{defaults})"
            );
        }
        Ok(cfg)
    }

    fn rule_for(&self, file: &str) -> Option<&CrateRule> {
        self.crates
            .iter()
            .filter(|c| !c.kernel && !c.default)
            .find(|c| {
                c.files.iter().any(|p| match p.strip_suffix('*') {
                    Some(prefix) => file.starts_with(prefix),
                    None => file == p,
                })
            })
    }
}

#[derive(Debug, Default)]
pub struct Plan {
    /// Name of the kernel crate (the one every other generated crate may depend on).
    pub kernel_crate: String,
    /// crate → files (sorted)
    pub crates: BTreeMap<String, Vec<String>>,
    /// crate → crates it depends on
    pub deps: BTreeMap<String, BTreeSet<String>>,
    /// Human-readable problems; the plan is only usable when this is empty.
    pub problems: Vec<String>,
}

impl Plan {
    pub fn crate_of(&self, file: &str) -> Option<&str> {
        self.crates
            .iter()
            .find(|(_, f)| f.iter().any(|x| x == file))
            .map(|(c, _)| c.as_str())
    }
}

pub fn plan(names: &[String], edges: &BTreeMap<(String, String), usize>, cfg: &Config) -> Plan {
    let graph = FileGraph::new(names, edges);
    let comps = graph.components();
    let kernel_crate = cfg
        .crates
        .iter()
        .find(|c| c.kernel)
        .expect("validated")
        .name
        .clone();
    let default_crate = cfg
        .crates
        .iter()
        .find(|c| c.default)
        .expect("validated")
        .name
        .clone();

    let mut assign: BTreeMap<String, String> = BTreeMap::new();
    let mut p = Plan {
        kernel_crate: kernel_crate.clone(),
        ..Plan::default()
    };

    if let Some(kernel_scc) = comps.first() {
        for f in graph.reachable_from(kernel_scc) {
            assign.insert(f, kernel_crate.clone());
        }
    }
    for comp in &comps {
        if assign.contains_key(&comp[0]) {
            continue;
        }
        let mut wanted: BTreeSet<&str> = BTreeSet::new();
        for f in comp {
            wanted.insert(
                cfg.rule_for(f)
                    .map_or(default_crate.as_str(), |r| r.name.as_str()),
            );
        }
        let target = wanted
            .iter()
            .next()
            .copied()
            .unwrap_or(&default_crate)
            .to_string();
        if wanted.len() > 1 {
            p.problems.push(format!(
                "cyclic group {comp:?} matches several crates {wanted:?}; placed in `{target}`"
            ));
        }
        for f in comp {
            assign.insert(f.clone(), target.clone());
        }
    }

    for (f, c) in &assign {
        p.crates.entry(c.clone()).or_default().push(f.clone());
    }
    for c in cfg.crates.iter().map(|c| &c.name) {
        p.crates.entry(c.clone()).or_default();
    }

    let mut witness: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    for (a, b) in edges.keys() {
        let (ca, cb) = (&assign[a], &assign[b]);
        if ca != cb {
            p.deps.entry(ca.clone()).or_default().insert(cb.clone());
            witness
                .entry((ca.clone(), cb.clone()))
                .or_insert((a.clone(), b.clone()));
        }
    }
    if let Some(cycle) = find_cycle(&p.deps) {
        let steps: Vec<String> = cycle
            .windows(2)
            .map(|w| {
                let (a, b) = &witness[&(w[0].clone(), w[1].clone())];
                format!("{} -> {}  (e.g. {a} -> {b})", w[0], w[1])
            })
            .collect();
        p.problems.push(format!(
            "crate dependency cycle:\n      {}",
            steps.join("\n      ")
        ));
    }
    p
}

/// Returns one cycle (first node repeated at the end) if the graph has any.
fn find_cycle(deps: &BTreeMap<String, BTreeSet<String>>) -> Option<Vec<String>> {
    fn dfs(
        n: &str,
        deps: &BTreeMap<String, BTreeSet<String>>,
        stack: &mut Vec<String>,
        done: &mut BTreeSet<String>,
    ) -> Option<Vec<String>> {
        if let Some(pos) = stack.iter().position(|s| s == n) {
            let mut c = stack[pos..].to_vec();
            c.push(n.to_string());
            return Some(c);
        }
        if done.contains(n) {
            return None;
        }
        stack.push(n.to_string());
        for m in deps.get(n).into_iter().flatten() {
            if let Some(c) = dfs(m, deps, stack, done) {
                return Some(c);
            }
        }
        stack.pop();
        done.insert(n.to_string());
        None
    }
    let mut done = BTreeSet::new();
    for n in deps.keys() {
        if let Some(c) = dfs(n, deps, &mut Vec::new(), &mut done) {
            return Some(c);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: &str = r#"
        [[crate]]
        name = "base"
        kernel = true
        [[crate]]
        name = "edge"
        files = ["E*"]
        [[crate]]
        name = "misc"
        default = true
    "#;

    fn edges(list: &[(&str, &str)]) -> BTreeMap<(String, String), usize> {
        list.iter()
            .map(|(a, b)| ((a.to_string(), b.to_string()), 1))
            .collect()
    }

    #[test]
    fn kernel_closure_and_rules() {
        // K1<->K2 is the kernel; K2 -> L (below the kernel); E1 -> K1; M -> E1
        let names: Vec<String> = ["K1", "K2", "L", "E1", "M"].map(String::from).to_vec();
        let e = edges(&[
            ("K1", "K2"),
            ("K2", "K1"),
            ("K2", "L"),
            ("E1", "K1"),
            ("M", "E1"),
        ]);
        let p = plan(&names, &e, &Config::parse(CFG).unwrap());
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        assert_eq!(p.crates["base"], ["K1", "K2", "L"]);
        assert_eq!(p.crates["edge"], ["E1"]);
        assert_eq!(p.crates["misc"], ["M"]);
        assert_eq!(p.crate_of("M"), Some("misc"));
    }

    #[test]
    fn detects_crate_cycles() {
        // E1 -> M and M -> E2 with E1,E2 in `edge`, M in `misc` => edge <-> misc
        let names: Vec<String> = ["K1", "K2", "E1", "E2", "M"].map(String::from).to_vec();
        let e = edges(&[("K1", "K2"), ("K2", "K1"), ("E1", "M"), ("M", "E2")]);
        let p = plan(&names, &e, &Config::parse(CFG).unwrap());
        assert!(
            p.problems
                .iter()
                .any(|m| m.contains("crate dependency cycle")),
            "{:?}",
            p.problems
        );
    }

    #[test]
    fn config_needs_one_kernel_and_default() {
        assert!(Config::parse("[[crate]]\nname='a'\n").is_err());
    }
}
