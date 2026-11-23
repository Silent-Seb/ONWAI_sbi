//! Generator library: 3GPP OpenAPI YAML → Rust.
//!
//! Pipeline: [`loader`] → [`refs`] (global `$ref` resolution) → [`graph`] (file dependency graph)
//! → IR → emit. Only loading, resolution, graph analysis, [`partition`] and [`stats`] exist so far.

pub mod boxing;
pub mod emit;
pub mod emit_client;
pub mod emit_server;
pub mod generate;
pub mod graph;
pub mod ir;
pub mod loader;
pub mod lower;
pub mod lower_ops;
pub mod naming;
pub mod partition;
pub mod refs;
pub mod slice;
pub mod stats;
