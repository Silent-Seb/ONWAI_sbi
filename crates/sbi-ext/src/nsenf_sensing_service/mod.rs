//! Nsenf_SensingService (API version 1.0.0-alpha.1)
//!
//! Generated from `TS29545_Nsenf_SensingService.yaml`.
//!
//! Specification: 3GPP TS 29.545 V0.2.0; 5G System; Sensing Function Services; Stage 3
//!
//! Nsenf_SensingService Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsenf-sensing/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nsenf-sensing";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
