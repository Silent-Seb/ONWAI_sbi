//! Nudm_PP (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29503_Nudm_PP.yaml`.
//!
//! Specification: 3GPP TS 29.503 Unified Data Management Services, version 20.0.0
//!
//! Nudm Parameter Provision Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudm-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudm-pp";

#[cfg(feature = "nudm-pp")]
pub mod client;
#[cfg(feature = "nudm-pp")]
pub mod ops;
#[cfg(all(feature = "nudm-pp", feature = "server"))]
pub mod server;
