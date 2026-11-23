//! Npcf_SMPolicyControl API (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29512_Npcf_SMPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.512 V20.1.0; 5G System; Session Management Policy Control Service.
//!
//! Session Management Policy Control Service
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-smpolicycontrol/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-smpolicycontrol";

#[cfg(feature = "npcf-sm-policy-control")]
pub mod client;
#[cfg(feature = "npcf-sm-policy-control")]
pub mod ops;
#[cfg(all(feature = "npcf-sm-policy-control", feature = "server"))]
pub mod server;
