//! Nsmf_PDUSession (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29502_Nsmf_PDUSession.yaml`.
//!
//! Specification: 3GPP TS 29.502 V20.1.0; 5G System; Session Management Services; Stage 3
//!
//! SMF PDU Session Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsmf-pdusession/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nsmf-pdusession";

#[cfg(feature = "nsmf-pdu-session")]
pub mod client;
#[cfg(feature = "nsmf-pdu-session")]
pub mod ops;
#[cfg(all(feature = "nsmf-pdu-session", feature = "server"))]
pub mod server;
