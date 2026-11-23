//! Nucmf_UECapabilityManagement (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29673_Nucmf_UERCM.yaml`.
//!
//! Specification: 3GPP TS 29.673 V20.0.0; 5G System; UE Radio Capability Management Services
//!
//! Nucmf_UECapabilityManagement Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nucmf-uecm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nucmf-uecm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
