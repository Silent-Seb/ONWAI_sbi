//! Nudm_SSAU (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29503_Nudm_SSAU.yaml`.
//!
//! Specification: 3GPP TS 29.503 Unified Data Management Services, version 20.0.0
//!
//! Nudm Service Specific Authorization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudm-ssau/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudm-ssau";

#[cfg(feature = "nudm-ssau")]
pub mod client;
#[cfg(feature = "nudm-ssau")]
pub mod ops;
#[cfg(all(feature = "nudm-ssau", feature = "server"))]
pub mod server;
