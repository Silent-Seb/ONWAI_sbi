//! Npcf_PolicyAuthorization Service API (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29514_Npcf_PolicyAuthorization.yaml`.
//!
//! Specification: 3GPP TS 29.514 V20.0.0; 5G System; Policy Authorization Service; Stage 3.
//!
//! PCF Policy Authorization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-policyauthorization/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-policyauthorization";

#[cfg(feature = "npcf-policy-authorization")]
pub mod client;
#[cfg(feature = "npcf-policy-authorization")]
pub mod ops;
#[cfg(all(feature = "npcf-policy-authorization", feature = "server"))]
pub mod server;
