//! Every path template of every 3GPP spec file can be mounted as a route.
//!
//! axum panics when a router is built from an unusable route set: two parameters in one path segment
//! (TS 28.532 `/{className}={id}`), or two routes that differ only in a parameter name. The generated
//! `router()` of such a module would panic at start-up. This registers each (path, method) of each file
//! through [`sbi_core::server::add_route`], the function the generated routers use, without compiling the
//! generated crates.
//!
//! Needs the spec checkout: `$SBI_SPECS`, else `specs/5G_APIs` of the enclosing workspace. Without it the
//! test is skipped, except when the `CI` environment variable is set.
#![cfg(feature = "axum")]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;

use sbi_core::http::Method;
use sbi_core::serve::{Incoming, Outgoing, json_reply};
use sbi_core::server::{Router, add_route};

fn spec_dir() -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let from_env = std::env::var_os("SBI_SPECS").map(PathBuf::from);
    let from_workspace = manifest.ancestors().map(|a| a.join("specs/5G_APIs"));
    for dir in from_env.into_iter().chain(from_workspace) {
        if dir.join("TS29571_CommonData.yaml").exists() {
            return Some(dir);
        }
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "CI is set but there is no spec checkout (git submodule update --init specs/5G_APIs)"
    );
    eprintln!("skipped: no spec checkout");
    None
}

async fn ok(_: Arc<()>, _: Incoming) -> Outgoing {
    json_reply(
        200,
        sbi_core::http::HeaderMap::new(),
        "application/json",
        &(),
    )
}

#[test]
fn every_spec_path_is_routable() {
    let Some(dir) = spec_dir() else { return };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();

    let (mut routes, mut failures) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let doc: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
        let Some(paths) = doc.get("paths").and_then(|p| p.as_mapping()) else {
            continue;
        };
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let mut table = Vec::new();
        for (path, item) in paths {
            let Some(path) = path.as_str() else { continue };
            // a path item that is a `$ref` to another file has no operations here
            for m in [
                "get", "put", "post", "delete", "patch", "options", "head", "trace",
            ] {
                if item.get(m).is_some() {
                    table.push((path.to_string(), m.to_ascii_uppercase()));
                }
            }
        }
        routes += table.len();
        let built = catch_unwind(AssertUnwindSafe(|| {
            let mut router = Router::new();
            let svc = Arc::new(());
            for (path, method) in &table {
                let method = Method::from_bytes(method.as_bytes()).unwrap();
                router = add_route(router, path, method, svc.clone(), ok);
            }
            router
        }));
        if let Err(e) = built {
            let why = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            failures.push(format!("{name}: {why}"));
        }
    }
    assert!(
        routes > 2000,
        "only {routes} routes found; wrong directory?"
    );
    assert!(
        failures.is_empty(),
        "unroutable specs:\n{}",
        failures.join("\n")
    );
}
