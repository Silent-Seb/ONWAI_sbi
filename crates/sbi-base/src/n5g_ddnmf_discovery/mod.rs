//! N5g-ddnmf_Discovery API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29555_N5g-ddnmf_Discovery.yaml`.
//!
//! Specification: 3GPP TS 29.555 V20.0.0; 5G System; 5G Direct Discovery Name Management Services; Stage 3.
//!
//! N5g-ddnmf_Discovery Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/n5g-ddnmf-disc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "n5g-ddnmf-disc";

#[cfg(feature = "n5g-ddnmf-discovery")]
pub mod client;
#[cfg(feature = "n5g-ddnmf-discovery")]
pub mod ops;
#[cfg(all(feature = "n5g-ddnmf-discovery", feature = "server"))]
pub mod server;
