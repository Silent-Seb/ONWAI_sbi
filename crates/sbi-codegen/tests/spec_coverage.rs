//! Every spec file of the pinned checkout is generated exactly once, into the crate the partition plan
//! names, and the committed generated files exist.
//!
//! Needs a checkout in `specs/5G_APIs` (not vendored); skipped (with a message) when it is not checked out.

use std::collections::BTreeMap;
use std::path::PathBuf;

use sbi_codegen::graph::file_edges;
use sbi_codegen::loader::load_dir;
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
    let specs = root.join("specs/5G_APIs");
    if !specs.join("TS29571_CommonData.yaml").exists() {
        eprintln!("skipped: no spec checkout in specs/5G_APIs");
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
