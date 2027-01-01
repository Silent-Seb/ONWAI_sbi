//! Orchestration: corpus → names → IR → boxing → emitted files for every generated crate.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::Result;
use rayon::prelude::*;

use crate::boxing::box_cycles;
use crate::emit::{self, EmitCtx};
use crate::graph::{FileGraph, file_edges};
use crate::ir::{Kind, TypeId};
use crate::loader::Corpus;
use crate::lower::{build_names, lower_corpus};
use crate::partition::Plan;

#[derive(Debug, Default)]
pub struct Summary {
    pub modules: usize,
    pub items: usize,
    pub boxed_edges: usize,
    pub clients: usize,
    pub operations: usize,
    pub callbacks: usize,
}

#[derive(Debug, Default)]
pub struct Output {
    /// Workspace-relative path → file contents. Covers every generated file of every generated crate.
    pub files: BTreeMap<String, String>,
    pub warnings: Vec<String>,
    pub summary: Summary,
}

const LIB_ALLOWS: &str = "#![allow(\n    unused_mut,\n    unused_variables,\n    non_camel_case_types,\n    non_snake_case,\n    clippy::all,\n    clippy::pedantic,\n    clippy::large_enum_variant,\n    clippy::enum_variant_names\n)]";

fn kebab(ident: &str) -> String {
    let ident = ident.trim_start_matches('_');
    ident.replace('_', "-")
}

/// Emitted text of one module.
struct ModuleFiles {
    crate_name: String,
    ident: String,
    types: String,
    mod_rs: String,
    ops: Option<OpsFiles>,
}

/// Emitted text of a module's operation files.
struct OpsFiles {
    ops: String,
    client: String,
    server: String,
}

/// Everything after lowering: names, IR (boxed), and the alias index used when emitting.
#[derive(Debug)]
pub struct Built {
    pub names: crate::lower::Names,
    pub modules: Vec<crate::ir::Module>,
    pub aliases: HashMap<TypeId, crate::ir::Ty>,
    pub warnings: Vec<String>,
    pub boxed_edges: usize,
}

/// Names → IR → cycle boxing (no text is emitted yet).
pub fn build(corpus: &Corpus, plan: &Plan) -> Built {
    let names = build_names(corpus, plan);
    let lowered = lower_corpus(corpus, &names);
    let mut warnings = Vec::new();
    let mut modules = Vec::new();
    for l in lowered {
        warnings.extend(l.warnings);
        modules.push(l.module);
    }
    warnings.sort();
    warnings.dedup();
    let boxed_edges = box_cycles(&mut modules);
    let aliases = alias_index(&modules);
    Built {
        names,
        modules,
        aliases,
        warnings,
        boxed_edges,
    }
}

pub fn alias_index(modules: &[crate::ir::Module]) -> HashMap<TypeId, crate::ir::Ty> {
    modules
        .iter()
        .flat_map(|m| {
            m.items.iter().filter_map(|it| match &it.kind {
                Kind::Alias(t) => Some((
                    TypeId {
                        file: m.file.clone(),
                        name: it.name.clone(),
                    },
                    t.clone(),
                )),
                _ => None,
            })
        })
        .collect()
}

pub fn generate(
    corpus: &Corpus,
    plan: &Plan,
    commit: &str,
    workspace_root: &std::path::Path,
) -> Result<Output> {
    let Built {
        names,
        modules,
        aliases,
        warnings,
        boxed_edges,
    } = build(corpus, plan);
    let mut out = Output {
        warnings,
        ..Output::default()
    };
    out.summary.boxed_edges = boxed_edges;
    out.summary.modules = modules.len();
    out.summary.items = modules.iter().map(|m| m.items.len()).sum();
    out.summary.clients = modules.iter().filter(|m| m.has_ops()).count();
    out.summary.operations = modules.iter().map(|m| m.ops.len()).sum();
    out.summary.callbacks = modules.iter().map(|m| m.callbacks.len()).sum();

    // per-module files, in parallel
    let emitted: Vec<Result<ModuleFiles>> = modules
        .par_iter()
        .map(|m| {
            let ctx = EmitCtx {
                names: &names,
                aliases: &aliases,
                crate_name: &m.crate_name,
            };
            let types = emit::types_rs(m, &ctx, commit)?;
            let ops = if !m.has_ops() {
                None
            } else {
                Some(OpsFiles {
                    ops: crate::emit_client::ops_rs(m, &ctx, commit)?,
                    client: crate::emit_client::client_rs(m, &ctx, commit)?,
                    server: crate::emit_server::server_rs(m, &ctx, commit)?,
                })
            };
            let feature = kebab(&m.ident);
            let gate = if m.crate_name == plan.kernel_crate {
                ModGate::Kernel(&feature)
            } else {
                ModGate::Module
            };
            Ok(ModuleFiles {
                crate_name: m.crate_name.clone(),
                ident: m.ident.clone(),
                types,
                mod_rs: mod_rs(m, gate),
                ops,
            })
        })
        .collect();
    let mut crate_text: BTreeMap<String, String> = BTreeMap::new();
    for e in emitted {
        let ModuleFiles {
            crate_name: c,
            ident,
            types,
            mod_rs: modrs,
            ops,
        } = e?;
        crate_text.entry(c.clone()).or_default().push_str(&types);
        if let Some(o) = ops {
            let text = crate_text.entry(c.clone()).or_default();
            text.push_str(&o.ops);
            text.push_str(&o.client);
            text.push_str(&o.server);
            for (name, body) in [("ops", o.ops), ("client", o.client), ("server", o.server)] {
                out.files
                    .insert(format!("crates/{c}/src/{ident}/{name}.rs"), body);
            }
        }
        out.files
            .insert(format!("crates/{c}/src/{ident}/types.rs"), types);
        out.files
            .insert(format!("crates/{c}/src/{ident}/mod.rs"), modrs);
    }

    // crate-level files
    let edges = file_edges(corpus);
    for (c, files) in &plan.crates {
        if files.is_empty() {
            continue;
        }
        let mods: Vec<&crate::ir::Module> = modules.iter().filter(|m| &m.crate_name == c).collect();
        let (lib, features) = lib_rs_and_features(c, &mods, &edges, plan, commit);
        emit::validate(&lib)?;
        out.files.insert(format!("crates/{c}/src/lib.rs"), lib);
        let text = crate_text.get(c).map(String::as_str).unwrap_or("");
        let router_test = router_smoke_test(c, &mods);
        if let Some(t) = &router_test {
            out.files
                .insert(format!("crates/{c}/tests/all_routers.rs"), t.clone());
        }
        out.files.insert(
            format!("crates/{c}/Cargo.toml"),
            cargo_toml(c, plan, &features, text, mods.len(), router_test.is_some()),
        );
    }

    // format every .rs file with the pinned rustfmt, in parallel
    let to_format: Vec<(String, String)> = out
        .files
        .iter()
        .filter(|(k, _)| k.ends_with(".rs"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let formatted: Vec<Result<(String, String)>> = to_format
        .par_iter()
        .map(|(k, v)| Ok((k.clone(), emit::rustfmt(v, workspace_root)?)))
        .collect();
    for f in formatted {
        let (k, v) = f?;
        out.files.insert(k, v);
    }
    Ok(out)
}

/// How a module's operation submodules are feature-gated.
#[derive(Debug, Clone, Copy)]
pub enum ModGate<'a> {
    /// Verification slices: everything compiled.
    Slice,
    /// Kernel crate: `ops`/`client` behind the module's own feature, `server` additionally behind `server`.
    Kernel(&'a str),
    /// Other crates: the whole module is already feature-gated; only `server` is optional.
    Module,
}

pub fn mod_rs(m: &crate::ir::Module, gate: ModGate) -> String {
    fn one_line(t: &str) -> String {
        crate::emit::escape_doc(&t.split_whitespace().collect::<Vec<_>>().join(" "))
    }
    fn block(s: &mut String, text: &str) {
        for line in text.lines() {
            let line = line.trim();
            s.push_str(&if line.is_empty() {
                "//!\n".to_string()
            } else {
                format!("//! {}\n", crate::emit::escape_doc(line))
            });
        }
    }
    let mut s = format!("//! {}", one_line(m.title.as_deref().unwrap_or(&m.ident)));
    if let Some(v) = &m.version {
        s.push_str(&format!(" (API version {})", one_line(v)));
    }
    s.push_str(&format!("\n//!\n//! Generated from `{}`.\n", m.file));
    if let Some(d) = &m.external_docs {
        s.push_str(&format!("//!\n//! Specification: {}\n", one_line(d)));
    }
    if let Some(d) = &m.description {
        s.push_str("//!\n");
        block(&mut s, d);
    }
    s.push_str("\npub mod types;\n");
    if m.has_ops() {
        s.push_str(&format!(
            "\n/// Path prefix of the service after `apiRoot`.\npub const BASE_PATH: &str = {:?};\n",
            m.service.base_path
        ));
        s.push_str(&format!(
            "/// OAuth2 scope requested for this service (empty when the spec names none).\npub const SCOPE: &str = {:?};\n",
            m.service.scope.as_deref().unwrap_or("")
        ));
        let (ops_gate, server_gate) = match gate {
            ModGate::Slice => (String::new(), String::new()),
            ModGate::Kernel(g) => (
                format!("#[cfg(feature = {g:?})]\n"),
                format!("#[cfg(all(feature = {g:?}, feature = \"server\"))]\n"),
            ),
            ModGate::Module => (String::new(), "#[cfg(feature = \"server\")]\n".to_string()),
        };
        s.push_str(&format!(
            "\n{ops_gate}pub mod ops;\n{ops_gate}pub mod client;\n{server_gate}pub mod server;\n"
        ));
    }
    s
}

/// Features: one per strongly connected group of modules inside a crate (cyclic modules must be
/// enabled together, and Cargo forbids cyclic features). The kernel crate has none.
fn lib_rs_and_features(
    crate_name: &str,
    mods: &[&crate::ir::Module],
    edges: &BTreeMap<(String, String), usize>,
    plan: &Plan,
    commit: &str,
) -> (String, Vec<(String, Vec<String>)>) {
    let mut lib = format!(
        "//! Generated 3GPP 5G SBI types — crate `{crate_name}`.\n//!\n//! Source: <https://forge.3gpp.org/rep/all/5G_APIs> (commit `{commit}`).\n//! © 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). See `NOTICE.md`.\n//! @generated by sbi-codegen — DO NOT EDIT.\n\n{LIB_ALLOWS}\n\n"
    );
    let mut sorted: Vec<&&crate::ir::Module> = mods.iter().collect();
    sorted.sort_by(|a, b| a.ident.cmp(&b.ident));

    if crate_name == plan.kernel_crate {
        for m in &sorted {
            lib.push_str(&format!("pub mod {};\n", m.ident));
        }
        // the kernel's data types are always compiled (they reference each other cyclically);
        // each module's client is behind a feature of the same name
        let features = sorted
            .iter()
            .filter(|m| m.has_ops())
            .map(|m| (kebab(&m.ident), Vec::new()))
            .collect();
        return (lib, features);
    }

    // group modules of this crate into SCC units
    let ident_of: HashMap<&str, &str> = mods
        .iter()
        .map(|m| (m.file.as_str(), m.ident.as_str()))
        .collect();
    let files: Vec<String> = mods.iter().map(|m| m.file.clone()).collect();
    let inner: BTreeMap<(String, String), usize> = edges
        .iter()
        .filter(|((a, b), _)| {
            ident_of.contains_key(a.as_str()) && ident_of.contains_key(b.as_str())
        })
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let graph = FileGraph::new(&files, &inner);
    let mut feature_of: HashMap<String, String> = HashMap::new(); // file → feature name
    for comp in graph.components() {
        let rep = comp
            .iter()
            .map(|f| ident_of[f.as_str()])
            .min()
            .expect("non-empty component");
        for f in &comp {
            feature_of.insert(f.clone(), kebab(rep));
        }
    }
    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for f in feature_of.values() {
        deps.entry(f.clone()).or_default();
    }
    for (a, b) in inner.keys() {
        let (fa, fb) = (&feature_of[a], &feature_of[b]);
        if fa != fb {
            deps.get_mut(fa).expect("feature").insert(fb.clone());
        }
    }
    for m in &sorted {
        let feature = &feature_of[&m.file];
        if *feature != kebab(&m.ident) {
            // modules whose files reference each other in a cycle cannot be switched on one by one
            lib.push_str(&format!(
                "/// Has no feature of its own: it is in a dependency cycle with other modules and shares the feature `{feature}` with them.\n"
            ));
        }
        lib.push_str(&format!(
            "#[cfg(feature = \"{feature}\")]\npub mod {};\n",
            m.ident
        ));
    }
    let features = deps
        .into_iter()
        .map(|(f, d)| (f, d.into_iter().collect()))
        .collect();
    (lib, features)
}

fn cargo_toml(
    name: &str,
    plan: &Plan,
    features: &[(String, Vec<String>)],
    text: &str,
    n_mods: usize,
    router_test: bool,
) -> String {
    let mut s = format!(
        "# @generated by sbi-codegen — DO NOT EDIT\n[package]\nname = \"{name}\"\ndescription = \"Generated 3GPP 5G SBI data types ({n_mods} API modules)\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\nauthors.workspace = true\npublish.workspace = true\nrepository.workspace = true\nkeywords.workspace = true\ncategories.workspace = true\nreadme = \"../../README.md\"\n\n[lib]\n# 3GPP descriptions contain indented text that rustdoc would treat as code blocks\ndoctest = false\n\n"
    );
    let has_server = text.contains("::sbi_core::server::");
    if !features.is_empty() || has_server {
        s.push_str("[features]\ndefault = []\n");
        let mut all: Vec<String> = features.iter().map(|(f, _)| format!("\"{f}\"")).collect();
        if has_server {
            all.push("\"server\"".to_string());
        }
        s.push_str(&format!("all = [{}]\n", all.join(", ")));
        if has_server {
            s.push_str(
                "# provider side: server traits and axum routers\nserver = [\"sbi-core/axum\"]\n",
            );
        }
        for (f, d) in features {
            let d: Vec<String> = d.iter().map(|x| format!("\"{x}\"")).collect();
            s.push_str(&format!("{f} = [{}]\n", d.join(", ")));
        }
        s.push('\n');
    }
    s.push_str("[dependencies]\nserde.workspace = true\n");
    if text.contains("::serde_json::") {
        s.push_str("serde_json.workspace = true\n");
    }
    if text.contains("::sbi_core::") {
        s.push_str("sbi-core = { path = \"../sbi-core\" }\n");
    }
    for d in plan.deps.get(name).into_iter().flatten() {
        s.push_str(&format!("{d} = {{ path = \"../{d}\" }}\n"));
    }
    if has_server {
        // integration tests run generated clients against generated servers over loopback
        s.push_str("\n[dev-dependencies]\nsbi-core = { path = \"../sbi-core\", features = [\"reqwest\", \"axum\"] }\ntokio.workspace = true\naxum.workspace = true\nserde_yaml_ng.workspace = true\ntower.workspace = true\n");
    }
    if router_test {
        // builds every router: needs every module, i.e. every feature
        s.push_str("\n[[test]]\nname = \"all_routers\"\nrequired-features = [\"all\"]\n");
    }
    s.push_str("\n[lints]\nworkspace = true\n");
    s
}

/// Sent to every route by the generated `all_routers` test: whatever a peer puts in the body, the query or
/// `Content-Encoding`, the router answers (it must not panic, and a handler that is not implemented is a `501`):
/// nothing is a server error other than that, and every error is an `application/problem+json`.
const HOSTILE_HELPER: &str = r##"
/// `template` with every `{placeholder}` replaced by `value`.
fn fill(template: &str, value: &str) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        match rest[i..].find('}') {
            Some(j) => {
                out.push_str(value);
                rest = &rest[i + j + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// Path segment values a peer can send: bytes that are not UTF-8, a NUL, an encoded slash, dot segments, a
/// space, and a very long one.
fn odd_path_values() -> Vec<String> {
    let mut v: Vec<String> = ["%FF", "%00", "a%2Fb", "%2e%2e", "%20", "%25zz"]
        .into_iter()
        .map(String::from)
        .collect();
    v.push("a".repeat(8000));
    v
}

async fn check(
    app: &axum::Router,
    name: &str,
    method: &str,
    uri: &str,
    content_type: &str,
    encoding: Option<&str>,
    body: &[u8],
) {
    use tower::ServiceExt;
    let mut req = sbi_core::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", content_type);
    if let Some(e) = encoding {
        req = req.header("content-encoding", e);
    }
    let req = req.body(axum::body::Body::from(body.to_vec())).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status().as_u16();
    let shown = &uri[..uri.len().min(200)];
    assert!(
        status < 500 || status == 501,
        "{name}: {method} {shown} ({content_type}, {encoding:?}) -> {status}"
    );
    if status >= 400 {
        let ct = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(
            ct.starts_with("application/problem+json"),
            "{name}: {method} {shown} ({content_type}) -> {status} with `{ct}`"
        );
    }
}

async fn hostile(app: &axum::Router, name: &str, method: &str, uri: &str) {
    let bodies: [(&str, Option<&str>, &[u8]); 10] = [
        ("application/json", None, b"{"),
        ("application/json", None, b"null"),
        ("application/json", None, b"[1,2]"),
        ("application/json", None, b"\"x\""),
        ("application/json-patch+json", None, b"{}"),
        ("application/octet-stream", None, &[0xff, 0xfe, 0x00]),
        ("multipart/related; boundary=b", None, b"--b\r\n"),
        ("application/x-www-form-urlencoded", None, b"a=%ff&&=&b=1&b=2"),
        ("application/json", Some("gzip"), b"not gzip"),
        ("application/json", Some("br"), b"{}"),
    ];
    for (content_type, encoding, body) in bodies {
        for query in ["", "?a=%ff&a=1&&=&%00=%00", "?x=1,2,,3&y=[1&z=%7B"] {
            check(app, name, method, &format!("{uri}{query}"), content_type, encoding, body).await;
        }
    }
}

/// One operation route (`template` still has its `{placeholders}`): it is there, and it survives hostile
/// bodies, queries and path values.
async fn probe(app: &axum::Router, name: &str, method: &str, template: &str) {
    use tower::ServiceExt;
    let uri = fill(template, "x1");
    let req = sbi_core::http::Request::builder()
        .method(method)
        .uri(&uri)
        .body(axum::body::Body::empty())
        .unwrap();
    let status = app.clone().oneshot(req).await.unwrap().status();
    assert!(status != 404 && status != 405, "{name}: {method} {uri} -> {status}");
    hostile(app, name, method, &uri).await;
    hostile(app, name, method, &fill(template, "1")).await;
    for odd in odd_path_values() {
        hostile_path(app, name, method, &fill(template, &odd)).await;
    }
}

/// A route whose path parameters carry a hostile value (`uri`): an empty body and a JSON one.
async fn hostile_path(app: &axum::Router, name: &str, method: &str, uri: &str) {
    check(app, name, method, uri, "application/json", None, b"").await;
    check(app, name, method, uri, "application/json", None, b"{}").await;
}
"##;

/// Answers a peer might send to a client: every operation's response decoder gets all of them and must return a
/// value or an error, never panic.
const HOSTILE_ANSWERS: &str = r##"
fn hostile_answers() -> Vec<sbi_core::client::Response> {
    let mut out = Vec::new();
    for status in [200u16, 201, 204, 307, 308, 400, 404, 409, 500, 999] {
        for content_type in [None, Some("application/json"), Some("application/problem+json"), Some("multipart/related; boundary=b")] {
            for body in [&b""[..], b"{", b"null", b"[1]", b"\"x\"", b"{\"cause\":1}", b"\xff"] {
                let mut headers = sbi_core::http::HeaderMap::new();
                if let Some(c) = content_type {
                    headers.insert("content-type", c.parse().unwrap());
                }
                out.push(sbi_core::client::Response {
                    status: sbi_core::http::StatusCode::from_u16(status).unwrap(),
                    headers,
                    body: body.to_vec().into(),
                });
            }
        }
    }
    out
}
"##;

/// `tests/all_routers.rs` of a crate: every generated router and callback router can be built. axum panics
/// while a router is assembled when two routes clash, which a spec update could introduce; this finds it
/// without a request. `None` when the crate has no provider side.
fn router_smoke_test(crate_name: &str, mods: &[&crate::ir::Module]) -> Option<String> {
    use crate::emit_server::{notifications_ident, service_ident};
    let pkg = crate_name.replace('-', "_");
    let with_ops: Vec<_> = mods.iter().filter(|m| !m.ops.is_empty()).collect();
    if with_ops.is_empty() {
        return None;
    }
    let mut t = String::from(
        "// @generated by sbi-codegen — DO NOT EDIT\n//! Every generated router and callback router can be built (axum panics while assembling a router with clashing routes).\n\n",
    );
    t.push_str("#[test]\nfn every_router_builds() {\n    let mut built = 0;\n");
    for m in &with_ops {
        let svc = service_ident(&m.service.client_ident);
        t.push_str(&format!(
            "    {{\n        struct S;\n        impl {pkg}::{0}::server::{svc} for S {{}}\n        let _ = {pkg}::{0}::server::router(std::sync::Arc::new(S));\n        built += 1;\n    }}\n",
            m.ident
        ));
    }
    t.push_str(&format!("    assert_eq!(built, {});\n}}\n", with_ops.len()));
    let with_cb: Vec<_> = mods.iter().filter(|m| !m.callbacks.is_empty()).collect();
    if !with_cb.is_empty() {
        t.push_str("\n#[test]\nfn every_callback_router_builds() {\n    let mut built = 0;\n");
        for m in &with_cb {
            let recv = notifications_ident(&m.service.client_ident);
            t.push_str(&format!(
                "    {{\n        struct S;\n        impl {pkg}::{0}::server::{recv} for S {{}}\n        let _ = {pkg}::{0}::server::callback_router(std::sync::Arc::new(S));\n        built += 1;\n    }}\n",
                m.ident
            ));
        }
        t.push_str(&format!("    assert_eq!(built, {});\n}}\n", with_cb.len()));
    }

    // every operation answers at its spec path (a `404`/`405` would mean the route, the base path or the
    // segment binding is wrong); the service is the default one, so a request that gets through is a `501`
    t.push_str(HOSTILE_HELPER);
    // one function per module, awaited boxed: a single test function holding every module's locals overflows
    // the stack of a debug build
    let mut calls = String::new();
    let mut total = 0;
    for (i, m) in with_ops.iter().enumerate() {
        let svc = service_ident(&m.service.client_ident);
        let base = &m.service.base_path;
        let reqs: Vec<String> = m
            .ops
            .iter()
            .map(|o| format!("({:?}, {:?})", o.method, format!("{base}{}", o.path)))
            .collect();
        total += reqs.len();
        t.push_str(&format!(
            "\nasync fn ops_{2}() -> usize {{\n    struct S;\n    impl {pkg}::{0}::server::{svc} for S {{}}\n    let app = {pkg}::{0}::server::router(std::sync::Arc::new(S));\n    let mut sent = 0;\n    for (method, template) in [{1}] {{\n        Box::pin(probe(&app, \"{0}\", method, template)).await;\n        sent += 1;\n    }}\n    sent\n}}\n",
            m.ident,
            reqs.join(", "),
            i
        ));
        calls.push_str(&format!("    sent += Box::pin(ops_{i}()).await;\n"));
    }
    t.push_str(&format!(
        "\n#[tokio::test]\nasync fn every_operation_is_reachable_at_its_spec_path() {{\n    let mut sent = 0;\n{calls}    assert_eq!(sent, {total});\n}}\n"
    ));
    if !with_cb.is_empty() {
        let mut calls = String::new();
        let mut total = 0;
        for (i, m) in with_cb.iter().enumerate() {
            let recv = notifications_ident(&m.service.client_ident);
            let routes = crate::emit_server::callback_routes(&m.callbacks);
            let reqs: Vec<String> = m
                .callbacks
                .iter()
                .zip(&routes)
                .map(|(c, r)| format!("({:?}, {:?})", c.op.method, r))
                .collect();
            total += reqs.len();
            t.push_str(&format!(
                "\nasync fn callbacks_{2}() -> usize {{\n    use tower::ServiceExt;\n    struct S;\n    impl {pkg}::{0}::server::{recv} for S {{}}\n    let app = {pkg}::{0}::server::callback_router(std::sync::Arc::new(S));\n    let mut sent = 0;\n    for (method, uri) in [{1}] {{\n        let req = sbi_core::http::Request::builder().method(method).uri(uri).body(axum::body::Body::empty()).unwrap();\n        let status = app.clone().oneshot(req).await.unwrap().status();\n        assert!(status != 404 && status != 405, \"{0}: {{method}} {{uri}} -> {{status}}\");\n        Box::pin(hostile(&app, \"{0}\", method, uri)).await;\n        sent += 1;\n    }}\n    sent\n}}\n",
                m.ident,
                reqs.join(", "),
                i
            ));
            calls.push_str(&format!("    sent += Box::pin(callbacks_{i}()).await;\n"));
        }
        t.push_str(&format!(
            "\n#[tokio::test]\nasync fn every_callback_is_reachable_at_its_route() {{\n    let mut sent = 0;\n{calls}    assert_eq!(sent, {total});\n}}\n"
        ));
    }
    // the client side: every response decoder (operations and callbacks) against hostile answers
    t.push_str(HOSTILE_ANSWERS);
    let mut calls = String::new();
    let mut count = 0;
    for (i, m) in with_ops.iter().enumerate() {
        let idents: Vec<String> = m
            .ops
            .iter()
            .map(|o| o.response_ident.clone())
            .chain(m.callbacks.iter().map(|c| c.op.response_ident.clone()))
            .collect();
        count += idents.len();
        let decoders: Vec<String> = idents
            .iter()
            .map(|r| {
                format!(
                    "        let _ = {pkg}::{0}::ops::{r}::from_response(r.clone());\n",
                    m.ident
                )
            })
            .collect();
        t.push_str(&format!(
            "\nfn decoders_{i}(answers: &[sbi_core::client::Response]) {{\n    for r in answers {{\n{}    }}\n}}\n",
            decoders.concat()
        ));
        calls.push_str(&format!("    decoders_{i}(&answers);\n"));
    }
    t.push_str(&format!(
        "\n#[test]\nfn every_response_decoder_survives_hostile_answers() {{\n    let answers = hostile_answers();\n{calls}    assert!(answers.len() > 100);\n    let _ = {count};\n}}\n"
    ));
    Some(t)
}

/// Files of a throwaway crate named `package` holding only the items in `keep`; used by `xtask verify`.
/// All modules live in this one crate, so cross-crate paths become `crate::` paths.
pub fn emit_slice(
    built: &Built,
    keep: &std::collections::BTreeSet<TypeId>,
    commit: &str,
    sbi_core_path: &str,
    package: &str,
) -> Result<BTreeMap<String, String>> {
    let mut names = built.names.clone();
    for m in names.modules.values_mut() {
        m.crate_name = "slice".into();
    }
    let mut mods = crate::slice::restrict(&built.modules, keep);
    for m in &mut mods {
        m.crate_name = "slice".into();
    }
    let ctx = EmitCtx {
        names: &names,
        aliases: &built.aliases,
        crate_name: "slice",
    };
    let mut files = BTreeMap::new();
    let mut lib = format!("{LIB_ALLOWS}\n");
    mods.sort_by(|a, b| a.ident.cmp(&b.ident));
    for m in &mods {
        lib.push_str(&format!("pub mod {};\n", m.ident));
        files.insert(
            format!("src/{}/types.rs", m.ident),
            emit::types_rs(m, &ctx, commit)?,
        );
        files.insert(format!("src/{}/mod.rs", m.ident), mod_rs(m, ModGate::Slice));
        if m.has_ops() {
            files.insert(
                format!("src/{}/ops.rs", m.ident),
                crate::emit_client::ops_rs(m, &ctx, commit)?,
            );
            files.insert(
                format!("src/{}/client.rs", m.ident),
                crate::emit_client::client_rs(m, &ctx, commit)?,
            );
            files.insert(
                format!("src/{}/server.rs", m.ident),
                crate::emit_server::server_rs(m, &ctx, commit)?,
            );
        }
    }
    emit::validate(&lib)?;
    files.insert("src/lib.rs".into(), lib);
    files.insert(
        "Cargo.toml".into(),
        format!(
            "[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\ndoctest = false\n\n[dependencies]\nserde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\nsbi-core = {{ path = \"{sbi_core_path}\", features = [\"axum\"] }}\n\n[dev-dependencies]\nsbi-core = {{ path = \"{sbi_core_path}\", features = [\"reqwest\", \"axum\"] }}\ntokio = {{ version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"net\"] }}\naxum = {{ version = \"0.8\", default-features = false, features = [\"tokio\", \"http1\", \"http2\"] }}\nserde_yaml_ng = \"0.10\"\n\n[workspace]\n"
        ),
    );
    Ok(files)
}
