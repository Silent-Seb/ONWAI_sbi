//! Nudm_SDM (API version 2.5.0-alpha.2)
//!
//! Generated from `TS29503_Nudm_SDM.yaml`.
//!
//! Specification: 3GPP TS 29.503 Unified Data Management Services, version 20.1.0
//!
//! Nudm Subscriber Data Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudm-sdm/v2";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudm-sdm";

#[cfg(feature = "nudm-sdm")]
pub mod client;
#[cfg(feature = "nudm-sdm")]
pub mod ops;
#[cfg(all(feature = "nudm-sdm", feature = "server"))]
pub mod server;
