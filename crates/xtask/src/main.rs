//! `cargo xtask <command>` — developer tasks for this workspace.

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xtask", about = "ONWAI_sbi developer tasks")]
struct Cli {
    /// Directory holding the 3GPP OpenAPI YAML files (the `specs/5G_APIs` submodule).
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    let specs = cli
        .specs
        .unwrap_or_else(|| workspace_root().join("specs/5G_APIs"));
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
