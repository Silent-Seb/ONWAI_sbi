//! Npkmf_PKMFKeyRequest (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29559_Npkmf_PKMFKeyRequest.yaml`.
//!
//! Specification: 3GPP TS 29.559 V20.0.0; 5G System; 5G ProSe Key Management Services; Stage 3.
//!
//! PKMF KeyRequest Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npkmf-keyrequest/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npkmf-keyrequest";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
