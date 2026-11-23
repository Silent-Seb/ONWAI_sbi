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
