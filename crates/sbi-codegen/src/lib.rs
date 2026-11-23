//! Generator library: 3GPP OpenAPI YAML → Rust.
//!
//! Pipeline: [`loader`] → [`refs`] (global `$ref` resolution) → [`graph`] (file dependency graph)
//! → IR → emit. Only loading, resolution, graph analysis, [`partition`] and [`stats`] exist so far.

pub mod graph;
pub mod loader;
pub mod partition;
pub mod refs;
pub mod stats;
