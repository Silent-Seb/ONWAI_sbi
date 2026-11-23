//! Nudr_GroupIDmap (API version 1.2.1)
//!
//! Generated from `TS29504_Nudr_GroupIDmap.yaml`.
//!
//! Specification: 3GPP TS 29.504 V18.12.0; 5G System; Unified Data Repository Services; Stage 3
//!
//! Unified Data Repository Service for NF-Group ID retrieval.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudr-group-id-map/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudr-group-id-map";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
