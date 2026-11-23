//! 3gpp-akma (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29535_Naanf_AKMA.yaml`.
//!
//! Specification: 3GPP TS 29.535 V20.0.0; 5G System; AKMA Anchor Services.
//!
//! API for Naanf_AKMA.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naanf-akma/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "naanf-akma";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
