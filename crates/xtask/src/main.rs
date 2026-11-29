//! `cargo xtask <command>` — developer tasks for this workspace.

mod roundtrip;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "ONWAI_sbi developer tasks")]
struct Cli {
    /// Directory holding the 3GPP OpenAPI YAML files (default: `$SBI_SPECS`, else the `specs/5G_APIs` submodule, see `codegen/spec-source.toml`).
    #[arg(long, global = true)]
    specs: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Analyse the spec corpus: constructs, `$ref` graph, collisions, cycles.
    Stats {
        /// Emit machine-readable JSON instead of text.
        #[arg(long)]
        json: bool,
    },
    /// List the YAML files found in the spec directory.
    List,
    /// Generate the Rust crates from the specs (writes `crates/sbi-base`, `sbi-ext`, `sbi-mgmt`).
    Gen {
        /// Write even if the spec directory is not a git checkout (the source commit is then recorded as
        /// `unknown` in 1,800 files) or if more than a quarter of the existing generated files would be
        /// removed (a spec directory with only some of the files).
        #[arg(long)]
        force: bool,
    },
    /// Compile-check the generated types in memory-sized slices (for hosts that cannot compile a whole
    /// crate at once). Each slice = some items + everything they reference; slices cover all items.
    Verify {
        /// Only print the slice plan (sizes), do not compile.
        #[arg(long)]
        plan: bool,
        /// Check only slice number N (0-based).
        #[arg(long)]
        only: Option<usize>,
        /// Upper bound of items per slice when packing small slices together.
        #[arg(long, default_value_t = 700)]
        max_items: usize,
    },
    /// Run the generated crates' integration tests (`crates/*/tests/*.rs`) against a slice holding just
    /// the types they name (`//! slice-roots: module::Type, …` lines; `module::@client` = the module's client).
    VerifyTests {
        /// Only the tests of this generated crate (e.g. `sbi-ext`).
        #[arg(long)]
        only: Option<String>,
    },
    /// Build an instance from every `components/schemas` entry, push it through the generated type and
    /// compare the JSON (in memory-sized slices; heavy: minutes per slice). Known, explained failures are
    /// listed in `codegen/roundtrip-known.txt`; anything else fails the run.
    VerifyRoundtrip {
        /// Only print the plan (slices and number of schemas), do not compile.
        #[arg(long)]
        plan: bool,
        /// Run only slice number N (0-based).
        #[arg(long)]
        slice: Option<usize>,
        /// Upper bound of items per slice when packing small slices together.
        #[arg(long, default_value_t = 700)]
        max_items: usize,
        /// Known failures (default: `codegen/roundtrip-known.txt`).
        #[arg(long)]
        known: Option<PathBuf>,
    },
    /// Regenerate in memory and fail if the committed generated code differs (CI gate).
    Check,
    /// Assign every spec file to a crate (rules in `codegen/crates.toml`) and validate the result.
    Crates {
        /// Rules file (default: `codegen/crates.toml`).
        #[arg(long)]
        config: Option<PathBuf>,
        /// Also list every file per crate.
        #[arg(long)]
        files: bool,
    },
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Commit of the spec checkout (`git rev-parse HEAD` inside it), or `unknown`.
fn spec_commit(specs: &std::path::Path) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(specs)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

/// Writes (or, with `check`, compares) generated files; removes stale files of generated crates.
fn sync_files(
    root: &std::path::Path,
    plan: &sbi_codegen::partition::Plan,
    files: &std::collections::BTreeMap<String, String>,
    check: bool,
    force: bool,
) -> Result<()> {
    let mut stale = Vec::new();
    let mut existing_total = 0usize;
    for (c, fs) in &plan.crates {
        if fs.is_empty() {
            continue;
        }
        let dir = root.join("crates").join(c);
        let mut existing = Vec::new();
        collect(&dir.join("src"), &mut existing);
        if dir.join("Cargo.toml").exists() {
            existing.push(dir.join("Cargo.toml"));
        }
        existing_total += existing.len();
        for p in existing {
            let rel = p.strip_prefix(root)?.to_string_lossy().replace('\\', "/");
            if !files.contains_key(&rel) {
                stale.push(rel);
            }
        }
    }
    // a spec directory that holds only some of the files would turn the generated code of the others into
    // "stale" files and delete it
    if !check && !force && stale.len() * 4 > existing_total {
        anyhow::bail!(
            "{} of {} generated files would be removed as stale: is the spec directory complete? \
             (`--force` to remove them)",
            stale.len(),
            existing_total
        );
    }
    let mut changed = Vec::new();
    for (rel, text) in files {
        let path = root.join(rel);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text) {
            changed.push(rel.clone());
            if !check {
                std::fs::create_dir_all(path.parent().expect("parent"))?;
                std::fs::write(&path, text)?;
            }
        }
    }
    if check {
        if changed.is_empty() && stale.is_empty() {
            println!("generated code is up to date");
            return Ok(());
        }
        for c in changed.iter().take(20) {
            eprintln!("out of date: {c}");
        }
        for s in stale.iter().take(20) {
            eprintln!("stale: {s}");
        }
        eprintln!(
            "{} file(s) differ, {} stale — run `cargo xtask gen`",
            changed.len(),
            stale.len()
        );
        std::process::exit(1);
    }
    for s in &stale {
        std::fs::remove_file(root.join(s))?;
    }
    println!(
        "wrote {} changed file(s), removed {} stale",
        changed.len(),
        stale.len()
    );
    Ok(())
}

fn collect(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let specs = sbi_codegen::loader::spec_dir(cli.specs, &workspace_root());
    let corpus = sbi_codegen::loader::load_dir(&specs)?;

    match cli.command {
        Command::Stats { json } => {
            let stats = sbi_codegen::stats::compute(&corpus);
            if json {
                println!("{}", serde_json::to_string_pretty(&stats)?);
            } else {
                print!("{}", stats.render_text());
            }
        }
        Command::Crates { config, files } => {
            let cfg_path = config.unwrap_or_else(|| workspace_root().join("codegen/crates.toml"));
            let cfg = sbi_codegen::partition::Config::parse(&std::fs::read_to_string(&cfg_path)?)?;
            let names: Vec<String> = corpus.files.keys().cloned().collect();
            let edges = sbi_codegen::graph::file_edges(&corpus);
            let plan = sbi_codegen::partition::plan(&names, &edges, &cfg);
            for (c, fs) in &plan.crates {
                let deps: Vec<&String> = plan.deps.get(c).into_iter().flatten().collect();
                println!("{c}: {} files, depends on {deps:?}", fs.len());
                if files {
                    fs.iter().for_each(|f| println!("    {f}"));
                }
            }
            if !plan.problems.is_empty() {
                for p in &plan.problems {
                    eprintln!("PROBLEM: {p}");
                }
                std::process::exit(1);
            }
        }
        Command::Verify {
            plan: plan_only,
            only,
            max_items,
        } => {
            let root = workspace_root();
            let cfg = sbi_codegen::partition::Config::parse(&std::fs::read_to_string(
                root.join("codegen/crates.toml"),
            )?)?;
            let names: Vec<String> = corpus.files.keys().cloned().collect();
            let plan = sbi_codegen::partition::plan(
                &names,
                &sbi_codegen::graph::file_edges(&corpus),
                &cfg,
            );
            let built = sbi_codegen::generate::build(&corpus, &plan);
            let graph = sbi_codegen::slice::reference_graph(&built.modules);
            let slices = sbi_codegen::slice::pack(sbi_codegen::slice::cover(&graph), max_items);
            let sizes: Vec<usize> = slices.iter().map(|s| s.len()).collect();
            println!(
                "{} items -> {} slices; sizes (largest first): {:?}",
                graph.len(),
                slices.len(),
                &sizes[..sizes.len().min(25)]
            );
            if plan_only {
                return Ok(());
            }
            let commit = spec_commit(&specs);
            let core = root.join("crates/sbi-core");
            let target = root.join("target/slices-target");
            let mut failed = 0;
            for (i, keep) in slices.iter().enumerate() {
                if only.is_some_and(|o| o != i) {
                    continue;
                }
                let dir = root.join("target/slices").join(i.to_string());
                let _ = std::fs::remove_dir_all(&dir);
                let files = sbi_codegen::generate::emit_slice(
                    &built,
                    keep,
                    &commit,
                    &core.to_string_lossy(),
                    "slice",
                )?;
                for (rel, text) in &files {
                    let p = dir.join(rel);
                    std::fs::create_dir_all(p.parent().expect("parent"))?;
                    std::fs::write(p, text)?;
                }
                std::fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock"))?;
                let started = std::time::Instant::now();
                let res = std::process::Command::new("cargo")
                    .args([
                        "check",
                        "--offline",
                        "--quiet",
                        "--message-format",
                        "short",
                        "-j",
                        "2",
                        "--manifest-path",
                    ])
                    .arg(dir.join("Cargo.toml"))
                    .env("CARGO_TARGET_DIR", &target)
                    .output()?;
                let log = String::from_utf8_lossy(&res.stderr).to_string();
                std::fs::write(dir.join("check.log"), &log)?;
                let errors: Vec<&str> = log.lines().filter(|l| l.contains("error")).collect();
                println!(
                    "slice {i}: {} items, {} modules: {} in {:.0}s",
                    keep.len(),
                    files.keys().filter(|f| f.ends_with("types.rs")).count(),
                    if res.status.success() {
                        "ok".to_string()
                    } else {
                        format!(
                            "FAILED ({} error lines, see {})",
                            errors.len(),
                            dir.join("check.log").display()
                        )
                    },
                    started.elapsed().as_secs_f32()
                );
                if !res.status.success() {
                    failed += 1;
                    errors.iter().take(8).for_each(|e| println!("    {e}"));
                }
            }
            if failed > 0 {
                std::process::exit(1);
            }
        }
        Command::VerifyTests { only } => {
            let root = workspace_root();
            let cfg = sbi_codegen::partition::Config::parse(&std::fs::read_to_string(
                root.join("codegen/crates.toml"),
            )?)?;
            let names: Vec<String> = corpus.files.keys().cloned().collect();
            let plan = sbi_codegen::partition::plan(
                &names,
                &sbi_codegen::graph::file_edges(&corpus),
                &cfg,
            );
            let built = sbi_codegen::generate::build(&corpus, &plan);
            let graph = sbi_codegen::slice::reference_graph(&built.modules);
            for crate_name in plan.crates.keys() {
                if only.as_ref().is_some_and(|o| o != crate_name) {
                    continue;
                }
                let tests_dir = root.join("crates").join(crate_name).join("tests");
                if !tests_dir.is_dir() {
                    continue;
                }
                println!("== tests of {crate_name}");
                let mut roots = Vec::new();
                let mut test_files = Vec::new();
                for e in std::fs::read_dir(&tests_dir)?.flatten() {
                    // builds every module's router: it needs the whole crate, not a slice of it
                    if e.file_name() == "all_routers.rs" {
                        continue;
                    }
                    let text = std::fs::read_to_string(e.path())?;
                    for line in text
                        .lines()
                        .filter_map(|l| l.trim().strip_prefix("//! slice-roots:"))
                    {
                        for r in line.split(',').map(str::trim).filter(|r| !r.is_empty()) {
                            let (module, ty) = r
                                .split_once("::")
                                .ok_or_else(|| anyhow::anyhow!("bad root `{r}`"))?;
                            let file = built
                                .names
                                .modules
                                .iter()
                                .find(|(_, m)| m.ident == module)
                                .map(|(f, _)| f.clone())
                                .ok_or_else(|| anyhow::anyhow!("no module `{module}`"))?;
                            roots.push(sbi_codegen::ir::TypeId {
                                file,
                                name: ty.to_string(),
                            });
                        }
                    }
                    test_files.push(e.path());
                }
                let mut keep = std::collections::BTreeSet::new();
                for r in &roots {
                    anyhow::ensure!(graph.contains_key(r), "unknown root {}::{}", r.file, r.name);
                    keep.extend(sbi_codegen::slice::closure(&graph, r));
                }
                println!("{} roots -> slice of {} items", roots.len(), keep.len());
                let dir = root.join("target/slice-tests").join(crate_name);
                let _ = std::fs::remove_dir_all(&dir);
                // the slice is published under the crate's own name so `use sbi_base::…` works
                let files = sbi_codegen::generate::emit_slice(
                    &built,
                    &keep,
                    &spec_commit(&specs),
                    &root.join("crates/sbi-core").to_string_lossy(),
                    crate_name,
                )?;
                for (rel, text) in &files {
                    let p = dir.join(rel);
                    std::fs::create_dir_all(p.parent().expect("parent"))?;
                    std::fs::write(p, text)?;
                }
                std::fs::create_dir_all(dir.join("tests"))?;
                for t in &test_files {
                    std::fs::copy(t, dir.join("tests").join(t.file_name().expect("name")))?;
                }
                std::fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock"))?;
                let status = std::process::Command::new("cargo")
                    .args(["test", "--offline", "-j", "2", "--manifest-path"])
                    .arg(dir.join("Cargo.toml"))
                    .env("CARGO_TARGET_DIR", root.join("target/slices-target"))
                    .status()?;
                if !status.success() {
                    std::process::exit(1);
                }
            }
        }
        Command::VerifyRoundtrip {
            plan: plan_only,
            slice,
            max_items,
            known,
        } => {
            let root = workspace_root();
            let cfg = sbi_codegen::partition::Config::parse(&std::fs::read_to_string(
                root.join("codegen/crates.toml"),
            )?)?;
            let names: Vec<String> = corpus.files.keys().cloned().collect();
            let plan = sbi_codegen::partition::plan(
                &names,
                &sbi_codegen::graph::file_edges(&corpus),
                &cfg,
            );
            let built = sbi_codegen::generate::build(&corpus, &plan);
            let mut graph = sbi_codegen::slice::reference_graph(&built.modules);
            graph.retain(|k, _| k.name != "@client");
            let bins = sbi_codegen::slice::pack(sbi_codegen::slice::cover(&graph), max_items);
            // each schema is checked in the first slice that holds it
            let mut claimed = std::collections::BTreeSet::new();
            let mut work: Vec<Vec<roundtrip::Case>> = Vec::new();
            for keep in &bins {
                let mut cases = Vec::new();
                for m in &built.modules {
                    for it in &m.items {
                        let id = sbi_codegen::ir::TypeId {
                            file: m.file.clone(),
                            name: it.name.clone(),
                        };
                        let Some(schema) = &it.schema else { continue };
                        if keep.contains(&id) && claimed.insert(id) {
                            cases.push(roundtrip::Case {
                                label: format!("{}::{}", m.ident, it.name),
                                rust_path: format!("slice::{}::types::{}", m.ident, it.name),
                                file: m.file.clone(),
                                schema: schema.clone(),
                            });
                        }
                    }
                }
                work.push(cases);
            }
            println!(
                "{} schemas in {} slices; items per slice: {:?}; schemas per slice: {:?}",
                work.iter().map(Vec::len).sum::<usize>(),
                bins.len(),
                bins.iter().map(|b| b.len()).collect::<Vec<_>>(),
                work.iter().map(Vec::len).collect::<Vec<_>>()
            );
            if plan_only {
                return Ok(());
            }
            // the slice test runs from another directory: hand it an absolute path (and fail early on a typo)
            let known = match known {
                Some(p) => std::path::absolute(&p)?,
                None => root.join("codegen/roundtrip-known.txt"),
            };
            anyhow::ensure!(
                known.is_file(),
                "no known-failures file {}",
                known.display()
            );
            let spec_instances = include_str!("../../sbi-base/tests/spec_instances.rs");
            let prefix = spec_instances
                .split("\n#[test]")
                .next()
                .expect("synthesiser prefix");
            let commit = spec_commit(&specs);
            let mut failed = 0;
            for (i, (keep, cases)) in bins.iter().zip(&work).enumerate() {
                if slice.is_some_and(|s| s != i) {
                    continue;
                }
                let dir = root.join("target/roundtrip").join(i.to_string());
                let _ = std::fs::remove_dir_all(&dir);
                let files = sbi_codegen::generate::emit_slice(
                    &built,
                    keep,
                    &commit,
                    &root.join("crates/sbi-core").to_string_lossy(),
                    "slice",
                )?;
                for (rel, text) in &files {
                    let p = dir.join(rel);
                    std::fs::create_dir_all(p.parent().expect("parent"))?;
                    std::fs::write(p, text)?;
                }
                std::fs::create_dir_all(dir.join("tests"))?;
                std::fs::write(
                    dir.join("tests/roundtrip.rs"),
                    roundtrip::test_source(prefix, cases),
                )?;
                std::fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock"))?;
                let started = std::time::Instant::now();
                let out = std::process::Command::new("cargo")
                    .args(["test", "--offline", "--manifest-path"])
                    .arg(dir.join("Cargo.toml"))
                    .args(["--", "--nocapture"])
                    .env("CARGO_TARGET_DIR", root.join("target/slices-target"))
                    .env("CARGO_INCREMENTAL", "0")
                    .env("CARGO_PROFILE_DEV_DEBUG", "0")
                    .env("ROUNDTRIP_KNOWN", &known)
                    .env("SBI_SPECS", &specs)
                    .output()?;
                let text = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                std::fs::write(dir.join("run.log"), &text)?;
                let interesting: Vec<&str> = text
                    .lines()
                    .filter(|l| {
                        l.starts_with("FAIL ")
                            || l.starts_with("NOW-PASSES ")
                            || l.starts_with("ROUNDTRIP ")
                            || l.starts_with("error")
                    })
                    .collect();
                println!(
                    "slice {i}: {} schemas, {:.0}s: {}",
                    cases.len(),
                    started.elapsed().as_secs_f32(),
                    if out.status.success() { "ok" } else { "FAILED" }
                );
                interesting.iter().for_each(|l| println!("    {l}"));
                if !out.status.success() {
                    failed += 1;
                }
            }
            if failed > 0 {
                println!("{failed} slice(s) failed (logs: target/roundtrip/<n>/run.log)");
                std::process::exit(1);
            }
        }
        Command::Gen { .. } | Command::Check => {
            let check = matches!(cli.command, Command::Check);
            let force = matches!(cli.command, Command::Gen { force: true });
            if corpus.files.is_empty() {
                anyhow::bail!(
                    "no *.yaml files in {}: wrong --specs / $SBI_SPECS?",
                    specs.display()
                );
            }
            let root = workspace_root();
            let cfg = sbi_codegen::partition::Config::parse(&std::fs::read_to_string(
                root.join("codegen/crates.toml"),
            )?)?;
            let names: Vec<String> = corpus.files.keys().cloned().collect();
            let plan = sbi_codegen::partition::plan(
                &names,
                &sbi_codegen::graph::file_edges(&corpus),
                &cfg,
            );
            if !plan.problems.is_empty() {
                plan.problems.iter().for_each(|p| eprintln!("PROBLEM: {p}"));
                std::process::exit(1);
            }
            let commit = spec_commit(&specs);
            if !check && !force && commit == "unknown" {
                anyhow::bail!(
                    "{} is not a git checkout, so the source commit cannot be recorded in the generated files \
                     (use `--force` to write `unknown`)",
                    specs.display()
                );
            }
            let out = sbi_codegen::generate::generate(&corpus, &plan, &commit, &root)?;
            for w in &out.warnings {
                eprintln!("warning: {w}");
            }
            println!(
                "{} modules, {} items, {} clients with {} operations and {} callbacks, {} by-value edges boxed, {} warnings, {} files",
                out.summary.modules,
                out.summary.items,
                out.summary.clients,
                out.summary.operations,
                out.summary.callbacks,
                out.summary.boxed_edges,
                out.warnings.len(),
                out.files.len()
            );
            sync_files(&root, &plan, &out.files, check, force)?;
        }
        Command::List => {
            for (name, f) in &corpus.files {
                println!("{name}\t{} bytes", f.bytes);
            }
            for e in &corpus.errors {
                eprintln!("ERROR {}: {}", e.name, e.error);
            }
        }
    }
    Ok(())
}
