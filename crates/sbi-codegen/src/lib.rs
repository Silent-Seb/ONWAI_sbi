//! Generator library: 3GPP OpenAPI YAML → Rust.
//!
//! Pipeline: [`loader`] → [`refs`] (global `$ref` resolution) → [`graph`] (file dependency graph)
//! → IR → emit. Only the first three stages and [`stats`] exist so far.

pub mod graph;
pub mod loader;
pub mod refs;
pub mod stats;
