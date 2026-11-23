//! Ndcsf_EventExposure Service API (API version 0.1.0)
//!
//! Generated from `TS29177_Ndcsf_EventExposure.yaml`.
//!
//! Specification: TS 29.177 V20.0.0; IP Multimedia Subsystem; Data Channel Signalling Function (DCSF) Services; Stage 3
//!
//! DCSF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ndcsf-ee/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ndcsf-ee";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
