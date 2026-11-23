//! NSSF NSSAI Availability (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29531_Nnssf_NSSAIAvailability.yaml`.
//!
//! Specification: 3GPP TS 29.531 V20.0.0; 5G System; Network Slice Selection Services; Stage 3
//!
//! NSSF NSSAI Availability Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnssf-nssaiavailability/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnssf-nssaiavailability";

#[cfg(feature = "nnssf-nssai-availability")]
pub mod client;
#[cfg(feature = "nnssf-nssai-availability")]
pub mod ops;
#[cfg(all(feature = "nnssf-nssai-availability", feature = "server"))]
pub mod server;
