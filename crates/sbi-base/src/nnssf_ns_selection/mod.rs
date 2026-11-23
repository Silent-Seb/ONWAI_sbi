//! NSSF NS Selection (API version 2.5.0-alpha.1)
//!
//! Generated from `TS29531_Nnssf_NSSelection.yaml`.
//!
//! Specification: 3GPP TS 29.531 V20.0.0; 5G System; Network Slice Selection Services; Stage 3
//!
//! NSSF Network Slice Selection Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnssf-nsselection/v2";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnssf-nsselection";

#[cfg(feature = "nnssf-ns-selection")]
pub mod client;
#[cfg(feature = "nnssf-ns-selection")]
pub mod ops;
#[cfg(all(feature = "nnssf-ns-selection", feature = "server"))]
pub mod server;
