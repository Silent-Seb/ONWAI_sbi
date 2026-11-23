//! Nudm_UEIdentifier (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29503_Nudm_UEID.yaml`.
//!
//! Specification: 3GPP TS 29.503 Unified Data Management Services, version 20.0.0
//!
//! UDM UE Identifier Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudm-ueid/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudm-ueid";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
