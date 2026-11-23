//! Nudm_UECM (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29503_Nudm_UECM.yaml`.
//!
//! Specification: 3GPP TS 29.503 Unified Data Management Services, version 20.1.0
//!
//! Nudm Context Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudm-uecm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudm-uecm";

#[cfg(feature = "nudm-uecm")]
pub mod client;
#[cfg(feature = "nudm-uecm")]
pub mod ops;
#[cfg(all(feature = "nudm-uecm", feature = "server"))]
pub mod server;
