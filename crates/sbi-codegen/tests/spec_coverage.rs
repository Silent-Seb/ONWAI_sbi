//! Every spec file of the pinned checkout is generated exactly once, into the crate the partition plan
//! names, and the committed generated files exist.
//!
//! Needs the 3GPP YAML checkout: `$SBI_SPECS` or the `specs/5G_APIs` submodule. Without it the test is
//! skipped with a message, **except when the `CI` environment variable is set**, where it fails: a CI run that
//! silently skipped the coverage check would look green while checking nothing.

use std::collections::BTreeMap;
use std::path::PathBuf;

use sbi_codegen::graph::file_edges;
use sbi_codegen::loader::{load_dir, spec_dir};
use sbi_codegen::lower::build_names;
use sbi_codegen::partition::{Config, plan};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn every_spec_file_is_generated_exactly_once() {
    let root = root();
    let specs = spec_dir(None, &root);
    if !specs.join("TS29571_CommonData.yaml").exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "CI is set but there is no spec checkout in {} (git submodule update --init specs/5G_APIs)",
            specs.display()
        );
        eprintln!("skipped: no spec checkout in {}", specs.display());
        return;
    }
    let corpus = load_dir(&specs).unwrap();
    assert!(
        corpus.errors.is_empty(),
        "files that do not parse: {:?}",
        corpus.errors
    );
    assert_eq!(
        corpus.files.len(),
        495,
        "the pinned Rel-20 commit has 495 OpenAPI files"
    );

    let cfg =
        Config::parse(&std::fs::read_to_string(root.join("codegen/crates.toml")).unwrap()).unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &file_edges(&corpus), &cfg);
    assert!(p.problems.is_empty(), "{:?}", p.problems);

    // exactly one crate per file
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    for (c, files) in &p.crates {
        for f in files {
            assert!(
                owner.insert(f, c).is_none(),
                "{f} is assigned to two crates"
            );
        }
    }
    assert_eq!(owner.len(), corpus.files.len(), "every file is assigned");

    // and its module exists on disk with the generated types
    let n = build_names(&corpus, &p);
    for (file, crate_name) in &owner {
        let m = &n.modules[*file];
        assert_eq!(&m.crate_name, crate_name);
        let types = root
            .join("crates")
            .join(crate_name)
            .join("src")
            .join(&m.ident)
            .join("types.rs");
        assert!(types.exists(), "{file}: expected {}", types.display());
    }

    // module identifiers are unique inside a crate
    let mut seen = BTreeMap::new();
    for (file, m) in &n.modules {
        if let Some(prev) = seen.insert((m.crate_name.clone(), m.ident.clone()), file) {
            panic!(
                "{file} and {prev} both map to module {}::{}",
                m.crate_name, m.ident
            );
        }
    }
}

/// A client builds its URL from the operation's path parameters and a router reads them back by name, so the
/// parameters of every operation must be exactly the placeholders of its path. (Eight operations of Rel-20
/// declared none, or a differently named one, and could not be called.)
#[test]
fn every_operation_has_exactly_the_path_parameters_its_path_names() {
    let root = root();
    let specs = spec_dir(None, &root);
    if !specs.join("TS29571_CommonData.yaml").exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "CI is set but there is no spec checkout in {}",
            specs.display()
        );
        eprintln!("skipped: no spec checkout in {}", specs.display());
        return;
    }
    let corpus = load_dir(&specs).unwrap();
    let cfg =
        Config::parse(&std::fs::read_to_string(root.join("codegen/crates.toml")).unwrap()).unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &file_edges(&corpus), &cfg);
    let built = sbi_codegen::generate::build(&corpus, &p);
    let mut checked = 0;
    for m in &built.modules {
        for op in &m.ops {
            let mut want: Vec<&str> = op
                .path
                .split('{')
                .skip(1)
                .filter_map(|r| r.split('}').next())
                .collect();
            let mut have: Vec<&str> = op
                .params
                .iter()
                .filter(|p| p.location == sbi_codegen::ir::ParamIn::Path)
                .map(|p| p.name.as_str())
                .collect();
            want.sort_unstable();
            have.sort_unstable();
            assert_eq!(have, want, "{}: {} {}", m.file, op.method, op.path);
            checked += 1;
        }
    }
    assert!(checked > 2000, "only {checked} operations were checked");
}

/// The pinned commit is written in several places; they must agree with each other and with the checkout.
#[test]
fn pinned_spec_commit_is_consistent() {
    let root = root();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let source = read("codegen/spec-source.toml");
    let commit = source
        .lines()
        .find_map(|l| l.strip_prefix("commit"))
        .and_then(|l| l.split('"').nth(1))
        .expect("codegen/spec-source.toml has a `commit = \"…\"` line")
        .to_string();
    assert_eq!(commit.len(), 40, "a full commit id: {commit}");
    for file in ["NOTICE.md", "crates/sbi-core/src/lib.rs"] {
        assert!(
            read(file).contains(&commit),
            "{file} does not name {commit}"
        );
    }
    assert!(
        read("README.md").contains(&commit[..8]),
        "README.md does not name {}",
        &commit[..8]
    );

    let specs = spec_dir(None, &root);
    if !specs.join("TS29571_CommonData.yaml").exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "CI is set but there is no spec checkout in {}",
            specs.display()
        );
        return;
    }
    let head = std::process::Command::new("git")
        .arg("-C")
        .arg(&specs)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("git is installed");
    assert_eq!(
        String::from_utf8_lossy(&head.stdout).trim(),
        commit,
        "the spec checkout is not at the commit pinned in codegen/spec-source.toml"
    );
}
