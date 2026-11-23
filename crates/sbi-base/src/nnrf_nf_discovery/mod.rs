//! NRF NFDiscovery Service (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29510_Nnrf_NFDiscovery.yaml`.
//!
//! Specification: 3GPP TS 29.510 V20.1.0; 5G System; Network Function Repository Services; Stage 3
//!
//! NRF NFDiscovery Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnrf-disc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnrf-disc";

#[cfg(feature = "nnrf-nf-discovery")]
pub mod client;
#[cfg(feature = "nnrf-nf-discovery")]
pub mod ops;
#[cfg(all(feature = "nnrf-nf-discovery", feature = "server"))]
pub mod server;
