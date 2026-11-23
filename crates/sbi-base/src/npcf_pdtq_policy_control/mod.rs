//! Npcf_PDTQPolicyControl API (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29543_Npcf_PDTQPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.543 V20.0.0; 5G System; Data Transfer Policy Control Services; Stage 3.
//!
//! PCF PDTQ Policy Control service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-pdtq-policy-control/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-pdtq-policy-control";

#[cfg(feature = "npcf-pdtq-policy-control")]
pub mod client;
#[cfg(feature = "npcf-pdtq-policy-control")]
pub mod ops;
#[cfg(all(feature = "npcf-pdtq-policy-control", feature = "server"))]
pub mod server;
