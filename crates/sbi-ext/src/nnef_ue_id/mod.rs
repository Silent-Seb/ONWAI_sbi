//! Nnef_UEId (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29591_Nnef_UEId.yaml`.
//!
//! Specification: 3GPP TS 29.591 V20.0.0; 5G System; Network Exposure Function Southbound Services; Stage 3.
//!
//! NEF Traffic Correlation Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-ueid/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-ueid";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
