//! Nslpkmf_SLPKMFKeyRequest (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29586_Nslpkmf_SLPKMFKeyRequest.yaml`.
//!
//! Specification: 3GPP TS 29.586 V20.0.0; 5G System; SideLink Positioning Key Management Services; Stage 3.
//!
//! SLPKMF KeyRequest Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nslpkmf-keyrequest/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nslpkmf-keyrequest";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
