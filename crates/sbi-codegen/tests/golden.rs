//! Golden (snapshot) tests: the exact Rust text emitted for two small fixture specs.
//!
//! `tests/mapping.rs` and `tests/operations.rs` check the generator's *decisions*; these tests pin the *text*, so
//! any change to the emitted code shows up as a small, reviewable diff instead of only as drift over the
//! 2,300 committed files. After an intended generator change, refresh the snapshots and review the diff:
//!
//! ```text
//! UPDATE_GOLDEN=1 cargo test -p sbi-codegen --test golden
//! git diff crates/sbi-codegen/tests/golden/expected
//! ```
//!
//! Fixtures: `tests/golden/fixtures/<set>/*.yaml`. Snapshots: `tests/golden/expected/<set>/<file>.rs.snap`.

use std::path::{Path, PathBuf};

use sbi_codegen::emit::{self, EmitCtx};
use sbi_codegen::emit_client::{client_rs, ops_rs};
use sbi_codegen::emit_server::server_rs;
use sbi_codegen::generate::build;
use sbi_codegen::loader::Corpus;
use sbi_codegen::partition::{Config, plan};

const COMMIT: &str = "0000000000000000000000000000000000000000";

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Emits every generated file of the module built from `target` in fixture set `set`.
fn emitted(set: &str, target: &str) -> Vec<(&'static str, String)> {
    let fixtures = dir().join("fixtures").join(set);
    let mut texts = Vec::new();
    for entry in std::fs::read_dir(&fixtures).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        texts.push((name, std::fs::read_to_string(&path).unwrap()));
    }
    texts.sort();
    let files: Vec<(&str, &str)> = texts
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    let corpus = Corpus::from_strs(&files).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let edges = sbi_codegen::graph::file_edges(&corpus);
    let p = plan(&names, &edges, &cfg);
    assert!(p.problems.is_empty(), "{:?}", p.problems);
    let built = build(&corpus, &p);
    let module = built
        .modules
        .iter()
        .find(|m| m.file == target)
        .expect("target module");
    let ctx = EmitCtx {
        names: &built.names,
        aliases: &built.aliases,
        crate_name: "k",
    };
    let root = workspace_root();
    let fmt = |src: String| emit::rustfmt(&src, &root).unwrap();
    let mut out = vec![("types", fmt(emit::types_rs(module, &ctx, COMMIT).unwrap()))];
    if module.has_ops() {
        out.push(("ops", fmt(ops_rs(module, &ctx, COMMIT).unwrap())));
        out.push(("client", fmt(client_rs(module, &ctx, COMMIT).unwrap())));
        out.push(("server", fmt(server_rs(module, &ctx, COMMIT).unwrap())));
    }
    out
}

fn first_difference(expected: &str, actual: &str) -> String {
    for (i, (e, a)) in expected.lines().zip(actual.lines()).enumerate() {
        if e != a {
            return format!("line {}:\n  expected: {e}\n  actual:   {a}", i + 1);
        }
    }
    format!(
        "one text is a prefix of the other ({} vs {} lines)",
        expected.lines().count(),
        actual.lines().count()
    )
}

fn check(set: &str, target: &str) {
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut stale = Vec::new();
    for (kind, actual) in emitted(set, target) {
        let path: PathBuf = dir()
            .join("expected")
            .join(set)
            .join(format!("{kind}.rs.snap"));
        if update {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &actual).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
            panic!("missing snapshot {} (run with UPDATE_GOLDEN=1)", rel(&path))
        });
        if expected != actual {
            stale.push(format!(
                "{}: {}",
                rel(&path),
                first_difference(&expected, &actual)
            ));
        }
    }
    assert!(
        stale.is_empty(),
        "emitted code differs from the snapshots; if intended run `UPDATE_GOLDEN=1 cargo test -p sbi-codegen --test golden` and review the diff:\n{}",
        stale.join("\n")
    );
}

fn rel(p: &Path) -> String {
    p.strip_prefix(workspace_root().canonicalize().unwrap())
        .unwrap_or(p)
        .display()
        .to_string()
}

/// Enums (incl. `TRUE`/`FALSE` and digit-leading), extensible enums, removable aliases, `allOf`, unions,
/// keyword and `Option` names, maps, boxing.
#[test]
fn types_snapshot() {
    check("types", "TS99999_Fixture.yaml");
}

/// Path/query/header/content parameters, merge-patch and multipart bodies, redirect and problem responses,
/// callbacks, scope sets: `ops.rs`, `client.rs`, `server.rs` and `types.rs` of one service.
#[test]
fn service_snapshot() {
    check("service", "TS99998_Things.yaml");
}
