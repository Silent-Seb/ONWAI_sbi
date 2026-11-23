//! Nucmf_Provisioning (API version 1.3.0)
//!
//! Generated from `TS29675_Nucmf_Provisioning.yaml`.
//!
//! Specification: 3GPP TS 29.675 V19.2.0; User Equipment (UE) radio capability provisioning service; Stage 3.
//!
//! UCMF_Provisioning Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nucmf-provisioning/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nucmf-provisioning";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
