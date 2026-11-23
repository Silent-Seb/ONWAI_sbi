//! Corpus analysis used to validate generator assumptions and to freeze the crate grouping.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Serialize;

use crate::graph::FileGraph;
use crate::loader::{Corpus, Value};
use crate::refs::{RefTarget, collect_refs, resolve_pointer};

const HTTP_METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "patch", "options", "head", "trace",
];
const TRACKED_KEYS: [&str; 12] = [
    "oneOf",
    "anyOf",
    "allOf",
    "not",
    "discriminator",
    "additionalProperties",
    "patternProperties",
    "nullable",
    "callbacks",
    "readOnly",
    "writeOnly",
    "externalDocs",
];

#[derive(Debug, Default, Serialize)]
pub struct Stats {
    pub files_total: usize,
    pub load_errors: Vec<(String, String)>,
    pub openapi_versions: BTreeMap<String, usize>,
    pub spec_series: BTreeMap<String, usize>,
    pub files_with_paths: usize,
    pub files_types_only: usize,
    pub operations_by_method: BTreeMap<String, usize>,
    pub operation_ids_total: usize,
    pub operation_ids_duplicated: usize,
    pub schemas_total: usize,
    pub schema_names_colliding: usize,
    pub refs_total: usize,
    pub refs_local: usize,
    pub refs_cross_file: usize,
    pub refs_with_directory: usize,
    pub refs_missing_file: Vec<String>,
    pub refs_unresolved: Vec<String>,
    pub key_occurrences: BTreeMap<String, usize>,
    pub media_types: BTreeMap<String, usize>,
    pub formats: BTreeMap<String, usize>,
    pub graph_edges: usize,
    pub cyclic_groups: Vec<Vec<String>>,
    pub most_depended_on: Vec<(String, usize)>,
}

pub fn compute(corpus: &Corpus) -> Stats {
    let mut s = Stats {
        files_total: corpus.files.len() + corpus.errors.len(),
        load_errors: corpus
            .errors
            .iter()
            .map(|e| (e.name.clone(), e.error.clone()))
            .collect(),
        ..Stats::default()
    };

    let mut op_ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut schema_names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut edges: BTreeMap<(String, String), usize> = BTreeMap::new();

    for (name, file) in &corpus.files {
        let doc = &file.doc;

        let ver = doc
            .get("openapi")
            .and_then(Value::as_str)
            .unwrap_or("<none>")
            .trim()
            .to_string();
        *s.openapi_versions.entry(ver).or_default() += 1;
        *s.spec_series
            .entry(name.split('_').next().unwrap_or(name).to_string())
            .or_default() += 1;

        // paths / operations
        let paths = doc
            .get("paths")
            .and_then(Value::as_mapping)
            .filter(|m| !m.is_empty());
        if let Some(paths) = paths {
            s.files_with_paths += 1;
            for item in paths.values().filter_map(Value::as_mapping) {
                for (k, op) in item {
                    let Some(m) = k.as_str().filter(|m| HTTP_METHODS.contains(m)) else {
                        continue;
                    };
                    *s.operations_by_method.entry(m.to_string()).or_default() += 1;
                    if let Some(id) = op.get("operationId").and_then(Value::as_str) {
                        s.operation_ids_total += 1;
                        *op_ids.entry(id.to_string()).or_default() += 1;
                    }
                }
            }
        } else {
            s.files_types_only += 1;
        }

        // schemas
        if let Some(m) = doc
            .get("components")
            .and_then(|c| c.get("schemas"))
            .and_then(Value::as_mapping)
        {
            for k in m.keys().filter_map(Value::as_str) {
                s.schemas_total += 1;
                schema_names
                    .entry(k.to_string())
                    .or_default()
                    .insert(name.clone());
            }
        }

        // refs
        let mut refs = Vec::new();
        collect_refs(doc, &mut refs);
        for raw in refs {
            s.refs_total += 1;
            let t = RefTarget::parse(&raw);
            if t.had_dir {
                s.refs_with_directory += 1;
            }
            let (target_doc, local) = match &t.file {
                None => (Some(doc), true),
                Some(f) if f == name => (Some(doc), true),
                Some(f) => (corpus.files.get(f).map(|x| &x.doc), false),
            };
            if local {
                s.refs_local += 1;
            } else {
                s.refs_cross_file += 1;
                if let Some(f) = &t.file {
                    *edges.entry((name.clone(), f.clone())).or_default() += 1;
                }
            }
            match target_doc {
                None => push_capped(&mut s.refs_missing_file, format!("{name}: {raw}")),
                Some(d) if resolve_pointer(d, &t.pointer).is_none() => {
                    push_capped(&mut s.refs_unresolved, format!("{name}: {raw}"))
                }
                Some(_) => {}
            }
        }

        walk(doc, &mut s);
    }

    s.operation_ids_duplicated = op_ids.values().filter(|&&c| c > 1).count();
    s.schema_names_colliding = schema_names.values().filter(|f| f.len() > 1).count();

    let graph = FileGraph::new(corpus.files.keys(), &edges);
    s.graph_edges = graph.edge_count();
    s.cyclic_groups = graph.cyclic_groups();
    s.most_depended_on = graph.most_depended_on(15);
    s
}

fn push_capped(v: &mut Vec<String>, item: String) {
    if v.len() < 25 {
        v.push(item);
    }
}

fn walk(v: &Value, s: &mut Stats) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                if let Some(key) = k.as_str() {
                    if TRACKED_KEYS.contains(&key) {
                        *s.key_occurrences.entry(key.to_string()).or_default() += 1;
                    }
                    match (key, val) {
                        ("content", Value::Mapping(c)) => {
                            for mt in c
                                .keys()
                                .filter_map(Value::as_str)
                                .filter(|k| k.contains('/'))
                            {
                                *s.media_types.entry(mt.to_string()).or_default() += 1;
                            }
                        }
                        ("format", Value::String(f)) => {
                            *s.formats.entry(f.trim().to_string()).or_default() += 1;
                        }
                        _ => {}
                    }
                }
                walk(val, s);
            }
        }
        Value::Sequence(seq) => seq.iter().for_each(|x| walk(x, s)),
        _ => {}
    }
}

impl Stats {
    pub fn render_text(&self) -> String {
        let mut o = String::new();
        let _ = writeln!(
            o,
            "files: {} (load errors: {})",
            self.files_total,
            self.load_errors.len()
        );
        for (n, e) in &self.load_errors {
            let _ = writeln!(o, "  ERROR {n}: {e}");
        }
        let _ = writeln!(o, "openapi versions: {:?}", self.openapi_versions);
        let _ = writeln!(
            o,
            "files with paths: {}, types-only: {}",
            self.files_with_paths, self.files_types_only
        );
        let _ = writeln!(o, "operations by method: {:?}", self.operations_by_method);
        let _ = writeln!(
            o,
            "operationIds: {} ({} duplicated across files)",
            self.operation_ids_total, self.operation_ids_duplicated
        );
        let _ = writeln!(
            o,
            "schemas: {} ({} names defined in >1 file)",
            self.schemas_total, self.schema_names_colliding
        );
        let _ = writeln!(
            o,
            "refs: {} (local {}, cross-file {}, with directory part {})",
            self.refs_total, self.refs_local, self.refs_cross_file, self.refs_with_directory
        );
        let _ = writeln!(o, "  missing target file: {}", self.refs_missing_file.len());
        for r in &self.refs_missing_file {
            let _ = writeln!(o, "    {r}");
        }
        let _ = writeln!(o, "  unresolved pointer: {}", self.refs_unresolved.len());
        for r in &self.refs_unresolved {
            let _ = writeln!(o, "    {r}");
        }
        let _ = writeln!(o, "key occurrences: {:?}", self.key_occurrences);
        let _ = writeln!(o, "media types: {:?}", self.media_types);
        let _ = writeln!(o, "formats: {:?}", self.formats);
        let _ = writeln!(o, "spec series: {:?}", self.spec_series);
        let _ = writeln!(o, "file graph: {} edges", self.graph_edges);
        let _ = writeln!(o, "cyclic file groups: {}", self.cyclic_groups.len());
        for g in &self.cyclic_groups {
            let _ = writeln!(o, "  {g:?}");
        }
        let _ = writeln!(o, "most depended-on files:");
        for (f, n) in &self.most_depended_on {
            let _ = writeln!(o, "  {n:>6}  {f}");
        }
        o
    }
}
