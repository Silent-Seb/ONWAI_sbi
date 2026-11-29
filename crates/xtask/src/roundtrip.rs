//! `cargo xtask verify-roundtrip`: every `components/schemas` item of every spec file must survive
//! "instance built from the schema → generated type → JSON" unchanged.
//!
//! The synthesiser and the check are the ones of `crates/sbi-base/tests/spec_instances.rs` (its text up to the
//! first `#[test]` is reused); this module only writes the list of types to check.

/// One schema to check.
pub struct Case {
    /// `module::Type`, as printed and as listed in the known-failures file.
    pub label: String,
    /// Rust path of the generated type inside the slice crate.
    pub rust_path: String,
    /// Spec file name and schema name inside it.
    pub file: String,
    pub schema: String,
}

/// The source of the throwaway test: the shared synthesiser plus one test running all `cases`.
pub fn test_source(synth_prefix: &str, cases: &[Case]) -> String {
    let mut out = String::from(synth_prefix);
    out.push_str(
        r#"
#[test]
fn every_schema_round_trips() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let Some(dir) = spec_dir() else { return };
    let known: std::collections::HashSet<String> = std::env::var("ROUNDTRIP_KNOWN")
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| {
            t.lines()
                .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();
    std::panic::set_hook(Box::new(|_| {}));
    let branch = std::env::var("SYNTH_BRANCH").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut synth = Synth { dir, docs: Docs::new(), branch };
    let cases: Vec<(&str, fn(&mut Synth))> = vec![
"#,
    );
    for c in cases {
        out.push_str(&format!(
            "        ({:?}, |s| check_with::<{}>(s, {:?}, {:?})),\n",
            c.label, c.rust_path, c.file, c.schema
        ));
    }
    out.push_str(
        r#"    ];
    let (mut known_failing, mut new_failures) = (0, Vec::new());
    // ROUNDTRIP_ONLY=module::Type checks one schema and prints the whole failure (instance included)
    let only = std::env::var("ROUNDTRIP_ONLY").ok();
    for (label, run) in &cases {
        if only.as_deref().is_some_and(|o| o != *label) {
            continue;
        }
        let result = catch_unwind(AssertUnwindSafe(|| run(&mut synth)));
        match result {
            Ok(()) if known.contains(*label) => println!("NOW-PASSES {label}"),
            Ok(()) => {}
            Err(_) if known.contains(*label) => known_failing += 1,
            Err(e) => {
                let why = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                let why: String = why.chars().take(if only.is_some() { 100_000 } else { 400 }).collect();
                println!("FAIL {label}: {why}");
                new_failures.push(*label);
            }
        }
    }
    println!(
        "ROUNDTRIP {} checked, {} known failures, {} new failures",
        cases.len(),
        known_failing,
        new_failures.len()
    );
    assert!(new_failures.is_empty(), "{} schemas do not round-trip", new_failures.len());
}
"#,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_lists_every_case() {
        let cases = vec![Case {
            label: "m::T".into(),
            rust_path: "slice::m::types::T".into(),
            file: "F.yaml".into(),
            schema: "T".into(),
        }];
        let src = test_source("// prefix\n", &cases);
        assert!(src.starts_with("// prefix\n"));
        assert!(
            src.contains(r#"("m::T", |s| check_with::<slice::m::types::T>(s, "F.yaml", "T")),"#)
        );
    }
}
