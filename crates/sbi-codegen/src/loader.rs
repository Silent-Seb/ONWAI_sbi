//! Loads every `*.yaml` OpenAPI file of a spec checkout into memory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rayon::prelude::*;
pub use serde_yaml_ng::Value;

/// One parsed OpenAPI document.
#[derive(Debug)]
pub struct SpecFile {
    /// File name, e.g. `TS29518_Namf_Communication.yaml` (the key used by cross-file `$ref`s).
    pub name: String,
    pub path: PathBuf,
    pub bytes: usize,
    pub doc: Value,
}

/// A file that could not be read or parsed.
#[derive(Debug)]
pub struct LoadError {
    pub name: String,
    pub error: String,
}

/// All documents of a spec checkout, keyed (and therefore iterated) by file name.
#[derive(Debug, Default)]
pub struct Corpus {
    pub files: BTreeMap<String, SpecFile>,
    pub errors: Vec<LoadError>,
}

impl Corpus {
    /// Builds a corpus from in-memory `(file name, YAML text)` pairs (fixtures and tests).
    pub fn from_strs(files: &[(&str, &str)]) -> Result<Corpus> {
        let mut corpus = Corpus::default();
        for (name, text) in files {
            let doc: Value =
                serde_yaml_ng::from_str(text).with_context(|| format!("parsing {name}"))?;
            corpus.files.insert(
                (*name).to_string(),
                SpecFile {
                    name: (*name).to_string(),
                    path: PathBuf::from(name),
                    bytes: text.len(),
                    doc,
                },
            );
        }
        Ok(corpus)
    }
}

/// Name of the environment variable that points at the spec checkout.
pub const SPECS_ENV: &str = "SBI_SPECS";

/// Where the 3GPP YAML checkout lives, in order of precedence: `explicit` (the `--specs` flag), the
/// value of `env` (`$SBI_SPECS`; empty counts as unset), else `<workspace_root>/specs/5G_APIs`.
pub fn spec_dir_from(
    explicit: Option<PathBuf>,
    env: Option<std::ffi::OsString>,
    workspace_root: &Path,
) -> PathBuf {
    explicit
        .or_else(|| env.filter(|v| !v.is_empty()).map(PathBuf::from))
        .unwrap_or_else(|| workspace_root.join("specs/5G_APIs"))
}

/// [`spec_dir_from`] reading `$SBI_SPECS` from the process environment.
pub fn spec_dir(explicit: Option<PathBuf>, workspace_root: &Path) -> PathBuf {
    spec_dir_from(explicit, std::env::var_os(SPECS_ENV), workspace_root)
}

/// Parses every `*.yaml` file directly inside `dir` (the 3GPP repo is flat). Per-file failures are
/// collected in [`Corpus::errors`] instead of aborting the run.
pub fn load_dir(dir: &Path) -> Result<Corpus> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading spec directory {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    paths.sort();

    let results: Vec<Result<SpecFile, LoadError>> =
        paths.par_iter().map(|p| load_file(p)).collect();

    let mut corpus = Corpus::default();
    for r in results {
        match r {
            Ok(f) => {
                corpus.files.insert(f.name.clone(), f);
            }
            Err(e) => corpus.errors.push(e),
        }
    }
    Ok(corpus)
}

fn load_file(path: &Path) -> Result<SpecFile, LoadError> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let fail = |error: String| LoadError {
        name: name.clone(),
        error,
    };
    let text = std::fs::read_to_string(path).map_err(|e| fail(e.to_string()))?;
    let doc: Value = serde_yaml_ng::from_str(&text).map_err(|e| fail(e.to_string()))?;
    Ok(SpecFile {
        name: name.clone(),
        path: path.to_path_buf(),
        bytes: text.len(),
        doc,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(explicit: Option<&str>, env: Option<&str>) -> PathBuf {
        spec_dir_from(
            explicit.map(PathBuf::from),
            env.map(Into::into),
            Path::new("/repo"),
        )
    }

    #[test]
    fn default_is_the_ignored_checkout_in_the_workspace() {
        assert_eq!(dir(None, None), PathBuf::from("/repo/specs/5G_APIs"));
    }

    #[test]
    fn env_overrides_the_default() {
        assert_eq!(dir(None, Some("/data/specs")), PathBuf::from("/data/specs"));
    }

    #[test]
    fn flag_overrides_env() {
        assert_eq!(
            dir(Some("/flag"), Some("/data/specs")),
            PathBuf::from("/flag")
        );
    }

    #[test]
    fn empty_env_counts_as_unset() {
        assert_eq!(dir(None, Some("")), PathBuf::from("/repo/specs/5G_APIs"));
    }
}
